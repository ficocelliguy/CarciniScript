//! Codegen for closures, iterators, `Ordering`, and std methods taking closures. A child module
//! of `codegen`, so it works directly on the code generator's state.

use std::collections::HashMap;

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasName},
};

use super::{
    Codegen, Dest, Frag, Local, Out, PatCode, is_pure, needs_hoist, simple_tail, strip_refs,
};
use crate::ty::{IntKind, Ty};
use crate::typeck::is_none_binding;

impl Codegen<'_> {
    /// Emit statements into a separate buffer, one indent deeper, and return them as a fragment
    /// (with their source mappings) for embedding in an expression: a closure's block body.
    pub(super) fn capture(&mut self, f: impl FnOnce(&mut Self)) -> Frag {
        let inner = Out {
            code: String::new(),
            line: 0,
            col: 0,
            indent: self.out.indent + 1,
            mappings: Vec::new(),
            marks: Vec::new(),
        };
        let saved = std::mem::replace(&mut self.out, inner);
        f(self);
        let inner = std::mem::replace(&mut self.out, saved);
        let mut frag = Frag::default();
        let mut pos = 0;
        for (at, src) in inner.marks {
            if at > pos {
                frag.parts.push((None, inner.code[pos..at].to_string()));
                pos = at;
            }
            frag.parts.push((Some(src), String::new()));
        }
        frag.parts.push((None, inner.code[pos..].to_string()));
        frag
    }

    // ------------------------------------------------------------ closures

    /// `|a, b| body` → `(a, b) => body`, or `(a, b) => { ... }` when the body needs statements.
    pub(super) fn emit_closure(&mut self, c: &ast::ClosureExpr) -> Frag {
        self.closure_with(c, |cg, params| {
            let mut js = Vec::new();
            let mut binds = Vec::new();
            for p in params {
                match p.pat() {
                    Some(ast::Pat::IdentPat(ip))
                        if ip.pat().is_none() && !is_none_binding(&ip) && ip.name().is_some() =>
                    {
                        let n = ip.name().unwrap();
                        let name = cg.fresh(n.text());
                        // (`scan`'s state over a number: the closure gets a cell.)
                        let access = if cg.is_boxed(n.syntax()) {
                            format!("{name}[0]")
                        } else {
                            name.clone()
                        };
                        cg.declare(
                            n.text(),
                            Some(n.syntax()),
                            Local {
                                js: access,
                                ty: Ty::Unknown,
                            },
                        );
                        js.push(name);
                    }
                    Some(ast::Pat::WildcardPat(_)) | None => js.push(cg.temp()),
                    Some(pat) => {
                        // Destructuring parameter: bind inside the body.
                        let t = cg.temp();
                        let mut pc = PatCode::default();
                        cg.lower_pat(&pat, &t, &mut pc);
                        binds.extend(pc.binds);
                        js.push(t);
                    }
                }
            }
            (js, binds)
        })
    }

    /// A closure whose Rust parameters alias JS places instead of being JS parameters: e.g.
    /// `|v| *v += 1` called with a map slot becomes `($s) => { $s[1] = $s[1] + 1 }`.
    /// `subjects[i]` lists the place for parameter `i`, or one place per field of a tuple pattern.
    pub(super) fn emit_closure_aliased(
        &mut self,
        c: &ast::ClosureExpr,
        js_params: Vec<String>,
        subjects: Vec<Vec<String>>,
    ) -> Frag {
        self.closure_with(c, move |cg, params| {
            for (p, places) in params.iter().zip(subjects) {
                let Some(pat) = p.pat() else { continue };
                let mut pc = PatCode::default();
                match (&pat, places.as_slice()) {
                    (_, [place]) => cg.lower_pat(&pat, place, &mut pc),
                    (ast::Pat::TuplePat(tp), places) => {
                        for (field, place) in tp.fields().zip(places) {
                            cg.lower_pat(&field, place, &mut pc);
                        }
                    }
                    _ => {}
                }
                cg.alias_binds(pc.binds);
            }
            (js_params, Vec::new())
        })
    }

    /// Shared closure lowering. `params` declares the Rust parameters (in the closure's scope) and
    /// returns the JS parameter names plus any `const` bindings to emit at the top of the body.
    fn closure_with(
        &mut self,
        c: &ast::ClosureExpr,
        params: impl FnOnce(&mut Self, &[ast::Param]) -> (Vec<String>, Vec<(ast::Name, bool, String)>),
    ) -> Frag {
        let start = self.off(c.syntax());
        let ret = match self.ty_of(c.syntax()) {
            Some(Ty::Closure { ret, .. }) => *ret,
            _ => Ty::Unknown,
        };
        // `async |x| ..`: an async arrow function; its body returns the future's output.
        let is_async = c.async_token().is_some();
        let ret = match ret {
            Ty::Future(out) if is_async => *out,
            other => other,
        };
        let rust_params: Vec<ast::Param> = c
            .param_list()
            .map(|l| l.params().collect())
            .unwrap_or_default();
        self.scopes.push(HashMap::new());
        let saved_ret = std::mem::replace(&mut self.ret_ty, ret.clone());
        let saved_async = std::mem::replace(&mut self.in_async, is_async);
        let saved_loops = std::mem::take(&mut self.loop_dests);
        let (js_params, binds) = params(self, &rust_params);
        let head = format!(
            "{}({}) => ",
            if is_async { "async " } else { "" },
            js_params.join(", ")
        );
        let body = c.body();
        let expression_body = binds.is_empty()
            && body.as_ref().is_some_and(|b| match b {
                ast::Expr::BlockExpr(blk) => simple_tail(blk).is_some(),
                other => !needs_hoist(other.syntax()),
            });
        // (An expression body that still wrote statements, `|m| *m.entry(k).or_insert(0) += 1`
        // hoisting the entry's slot, gets a block so they stay inside.)
        let expr_frag = match (&body, expression_body) {
            (Some(b), true) => {
                let b = match b {
                    ast::Expr::BlockExpr(blk) => simple_tail(blk).unwrap(),
                    other => other.clone(),
                };
                let mut f = None;
                let lines = self.capture(|cg| f = Some(cg.emit_expr(&b, Some(&ret)).0));
                if lines.plain().trim().is_empty() { f } else { None }
            }
            _ => None,
        };
        let frag = match expr_frag {
            Some(f) => Frag::mapped(start, head).append(f).clone(),
            None => {
                let inner = self.capture(|cg| {
                    cg.emit_binds(binds);
                    match &body {
                        Some(ast::Expr::BlockExpr(blk))
                            if blk.label().is_none() && blk.modifier().is_none() =>
                        {
                            cg.emit_block_body(blk, &Dest::Return, Some(&ret));
                        }
                        Some(other) => {
                            cg.emit_into(other, &Dest::Return, Some(&ret));
                        }
                        None => {}
                    }
                });
                let mut f = Frag::mapped(start, format!("{head}{{\n"));
                f.append(inner)
                    .push(format!("{}}}", "  ".repeat(self.out.indent)));
                f
            }
        };
        self.ret_ty = saved_ret;
        self.in_async = saved_async;
        self.loop_dests = saved_loops;
        self.scopes.pop();
        frag
    }

    /// An argument as a closure (default lowering) or other function value.
    pub(super) fn fn_arg(&mut self, arg: Option<ast::Expr>) -> Frag {
        match arg {
            Some(a) => self.emit_expr(&a, None).0,
            None => Frag::text("undefined"),
        }
    }

    /// `{:?}` of an argument, by its type (so `Some(..)` and whole floats print as in Rust).
    /// A builder's value as `(o) => text`: the builder calls it with its Formatter's spec, which
    /// Rust's builders format each value with (`{:>12?}` of `W { x: 1.0 }` pads the `1.0`).
    fn debug_text(&mut self, a: &ast::Expr) -> Frag {
        let (f, _) = self.emit_expr(a, None);
        let ty = self.ty_of(a.syntax()).unwrap_or(Ty::Unknown);
        let mut out = Frag::text("((o) => κσ.$dbgOpts(o, ");
        out.append(f).push(", ").append(Self::debug_base(&ty)).push("))");
        out
    }

    /// `(v) => v's {:?} text, "kind"`: how `κσ.$dbgOpts` formats a value of `ty` plainly, and
    /// which spec options reach it.
    fn debug_base(ty: &Ty) -> Frag {
        let ty = ty.view();
        let kind = match &ty {
            Ty::Float { .. } => "float",
            Ty::Int(_) | Ty::IntLit => "int",
            Ty::Str | Ty::Char => "str",
            Ty::Bool => "bool",
            // (Decided by the value at run time.)
            Ty::Param(_) | Ty::Unknown | Ty::Var(_) => "any",
            _ => "other",
        };
        let mut out = Frag::text("(v) => ");
        out.append(super::format_value(
            Frag::text("v"),
            &ty,
            &Self::debug_spec(),
            None,
            None,
        ))
        .push(format!(", \"{kind}\""));
        out
    }

    fn debug_spec() -> crate::fmt::Spec {
        crate::fmt::Spec {
            debug: true,
            ..Default::default()
        }
    }

    /// A builder's `.field(..)` / `.entry(..)` / `.entries(..)` / `.key(..)` / `.value(..)` /
    /// `.finish()`: the runtime's `κσ.DbgBuilder`, given each value's `{:?}` text.
    fn emit_fmt_builder(
        &mut self,
        rf: &Frag,
        kind: &str,
        method: &str,
        args: &[ast::Expr],
    ) -> Frag {
        let mut parts: Vec<Frag> = Vec::new();
        let js = match method {
            "finish" => "$finish",
            "finish_non_exhaustive" => {
                parts.push(Frag::text("true"));
                "$finish"
            }
            "field" if kind == "DebugStruct" => {
                if let [n, v] = args {
                    parts.push(self.emit_expr(n, None).0);
                    parts.push(self.debug_text(v));
                }
                "$field"
            }
            "field" => {
                parts.push(Frag::text("null"));
                if let [v] = args {
                    parts.push(self.debug_text(v));
                }
                "$field"
            }
            "entry" | "key" | "value" => {
                for a in args {
                    parts.push(self.debug_text(a));
                }
                match method {
                    "entry" => "$entry",
                    "key" => "$key",
                    _ => "$value",
                }
            }
            "entries" => {
                let arg = args.first().cloned();
                let ty = arg
                    .as_ref()
                    .and_then(|a| self.ty_of(a.syntax()))
                    .unwrap_or(Ty::Unknown);
                let elem = fn_elem(&ty);
                let spec = Self::debug_spec();
                let fmt = match (kind, &elem) {
                    ("DebugMap", Ty::Tuple(kv)) if kv.len() == 2 => {
                        let mut f = Frag::text("(($x) => ");
                        f.append(super::format_value(
                            Frag::text("$x[0]"),
                            &kv[0],
                            &spec,
                            None,
                            None,
                        ))
                        .push(" + \": \" + ")
                        .append(super::format_value(
                            Frag::text("$x[1]"),
                            &kv[1],
                            &spec,
                            None,
                            None,
                        ))
                        .push(")");
                        f
                    }
                    ("DebugMap", _) => {
                        Frag::text("(($x) => κσ.$dbg($x[0]) + \": \" + κσ.$dbg($x[1]))")
                    }
                    _ => {
                        let mut f = Frag::text("(($x, o) => κσ.$dbgOpts(o, $x, ");
                        f.append(Self::debug_base(&elem)).push("))");
                        f
                    }
                };
                parts.push(self.iterable_arg(arg));
                parts.push(fmt);
                "$entries"
            }
            _ => "$finish",
        };
        let mut f = rf.clone();
        f.push(format!(".{js}("))
            .append(Frag::join(parts, ", "))
            .push(")");
        f
    }

    /// An argument that's iterable in JS: maps iterate their entries, options yield 0 or 1 items.
    pub(super) fn iterable_arg(&mut self, arg: Option<ast::Expr>) -> Frag {
        let Some(a) = arg else {
            return Frag::text("[]");
        };
        let (f, t) = self.emit_expr(&a, None);
        match t {
            Ty::Map(..) => f.wrap("", ".$entries()"),
            Ty::Option(_) => f.wrap("κσ.$optIter(", ")"),
            Ty::Result(..) => f.wrap("κσ.$resIter(", ")"),
            // (An `I: IntoIterator` kept a parameter: whatever it is.)
            Ty::Param(_) => f.wrap("κσ.$intoIter(", ")"),
            _ => f,
        }
    }

    // ------------------------------------------------------------ ranges & Ordering

    /// A range as a value: an iterator. `κσ.$range(lo, hi, inclusive, chars)`.
    pub(super) fn emit_range_value(&mut self, r: &ast::RangeExpr) -> Frag {
        use ra_ap_syntax::ast::{RangeItem, RangeOp};
        let lo = r.start().map(|e| self.emit_expr(&e, None));
        let hi = r.end().map(|e| self.emit_expr(&e, None));
        let is_char = matches!(lo.as_ref().or(hi.as_ref()).map(|(_, t)| t), Some(Ty::Char));
        let inclusive = r.op_kind() == Some(RangeOp::Inclusive);
        let mut f = Frag::text("κσ.$range(");
        // (No start is `null`, which the runtime takes for 0 and marks: `..b`, `..`.)
        f.append(lo.map(|x| x.0).unwrap_or_else(|| Frag::text("null")))
            .push(", ")
            .append(hi.map(|x| x.0).unwrap_or_else(|| Frag::text("null")))
            .push(format!(", {inclusive}, {is_char})"));
        f
    }

    // ------------------------------------------------------------ methods

    /// `v.iter_mut().for_each(|x| ..)` and `v.iter_mut().enumerate().for_each(|(i, x)| ..)`:
    /// by index, with `x` aliasing `v[i]` so writes stick. Lowered before the receiver because
    /// `iter_mut()` has no value outside a loop.
    pub(super) fn iter_mut_for_each(&mut self, m: &ast::MethodCallExpr) -> Option<Frag> {
        if m.name_ref()?.text() != "for_each" {
            return None;
        }
        let mut recv = m.receiver()?;
        let mut enumerate = false;
        if let ast::Expr::MethodCallExpr(e) = &recv
            && e.name_ref()?.text() == "enumerate"
        {
            enumerate = true;
            recv = e.receiver()?;
        }
        let ast::Expr::MethodCallExpr(im) = &recv else {
            return None;
        };
        if im.name_ref()?.text() != "iter_mut" {
            return None;
        }
        let vec = im.receiver()?;
        // (A map's `iter_mut()` is its own iterator.)
        if matches!(self.ty_of(strip_refs(&vec).syntax()), Some(Ty::Map(..))) {
            return None;
        }
        let (vf, _) = self.emit_expr(&vec, None);
        let place = if is_pure(&strip_refs(&vec)) {
            vf.plain()
        } else {
            let t = self.temp();
            self.line(
                Frag::text(format!("const {t} = "))
                    .append(vf)
                    .push(";")
                    .clone(),
            );
            t
        };
        let i = self.temp();
        // (A `VecDeque`'s element `i` is at `d.b[d.$p(i)]`.)
        let element = self.index_place(&vec, &place, &i);
        let subjects = if enumerate {
            vec![vec![i.clone(), element.clone()]]
        } else {
            vec![vec![element.clone()]]
        };
        let closure = match m.arg_list()?.args().next()? {
            ast::Expr::ClosureExpr(c) => self.emit_closure_aliased(&c, vec![i], subjects),
            other => {
                // A function value taking `&mut i32` gets a cell over the element; another gets
                // the element (a struct, written through; a number it can't write back).
                let (f, _) = self.emit_expr(&other, None);
                let cell = matches!(crate::typeck::strip_parens(&other), ast::Expr::PathExpr(p)
                    if self.types.fn_cell_args.contains(&self.range_of(p.syntax())));
                let element = if cell {
                    format!("κσ.$cell(() => {element}, ($v) => {{ {element} = $v; }})")
                } else {
                    element
                };
                let call = if enumerate {
                    format!("[{i}, {element}]")
                } else {
                    element
                };
                Frag::text(format!("({i}) => "))
                    .append(f)
                    .push(format!("({call})"))
                    .clone()
            }
        };
        let mut f = Frag::mapped(self.off(m.syntax()), format!("κσ.$forEachIndex({place}, "));
        f.append(closure).push(")");
        Some(f)
    }

    /// Methods that take closures or produce iterators; `None` when `method` isn't one.
    pub(super) fn emit_method_ext(
        &mut self,
        m: &ast::MethodCallExpr,
        rf: &Frag,
        rt: &Ty,
        method: &str,
    ) -> Option<(Frag, Ty)> {
        let name_off = m.name_ref().map(|n| self.off(n.syntax())).unwrap_or(0);
        let args: Vec<ast::Expr> = m.arg_list().map(|a| a.args().collect()).unwrap_or_default();
        let a0 = args.first().cloned();
        let a1 = args.get(1).cloned();
        // Raw, so `collect` can build a `VecDeque` / `BTreeMap` / ..
        let result_ty = self.raw_ty_of(m.syntax()).unwrap_or(Ty::Unknown);
        // `κσ.$name(recv, rest...)`
        let helper = |name: &str, rest: Vec<Frag>| {
            let mut all = vec![rf.clone()];
            all.extend(rest);
            let mut f = Frag::mapped(name_off, format!("κσ.${name}("));
            f.append(Frag::join(all, ", ")).push(")");
            f
        };
        // `recv.$name(rest...)`
        let call = |name: &str, rest: Vec<Frag>| {
            let mut f = rf.clone();
            f.push(".")
                .append(Frag::mapped(name_off, format!("${name}(")));
            f.append(Frag::join(rest, ", ")).push(")");
            f
        };
        let out = |f: Frag| Some((f, result_ty.view()));
        if *rt == Ty::Str
            && let Some(f) = self.str_capacity(m, rf, method)
        {
            return out(f);
        }
        if let Some(r) = self.emit_std_method(m, rf, rt, method) {
            return Some(r);
        }
        if let Some(r) = self.emit_gaps_method(m, rf, rt, method) {
            return Some(r);
        }
        match (rt, method) {
            // (Already the runtime's iterator: see `enter_consts`.)
            (Ty::IntoIter(_), "into_iter") => return Some((rf.clone(), result_ty.clone())),
            (Ty::Result(t, e), m2) => return self.emit_result_method(m, rf, t, e, m2),
            (Ty::Option(_), "ok_or" | "ok_or_else") => return Some(self.emit_ok_or(m, rf, method)),
            (Ty::Str, "parse") => return Some(self.emit_parse(m, rf)),
            (Ty::Formatter, "write_str") => {
                let s = self.fn_arg(m.arg_list().and_then(|a| a.args().next()));
                let mut f = Frag::text("κσ.$write(");
                f.append(rf.clone()).push(", ").append(s).push(", false)");
                return Some((f, result_ty.clone()));
            }
            (Ty::Formatter, "write_char") => {
                let c = self.fn_arg(a0.clone());
                let mut f = Frag::text("κσ.$write(");
                f.append(rf.clone()).push(", ").append(c).push(", false)");
                return Some((f, result_ty.clone()));
            }
            // `f.debug_struct("P")` → `new κσ.DbgBuilder(f, "struct", "P")`.
            (
                Ty::Formatter,
                "debug_struct" | "debug_tuple" | "debug_list" | "debug_set" | "debug_map",
            ) => {
                let kind = &method["debug_".len()..];
                let name = match a0.clone() {
                    Some(_) => self.fn_arg(a0.clone()),
                    None => Frag::text("null"),
                };
                let mut f = Frag::mapped(name_off, "new κσ.DbgBuilder(");
                f.append(rf.clone())
                    .push(format!(", \"{kind}\", "))
                    .append(name)
                    .push(")");
                return Some((f, result_ty.clone()));
            }
            (Ty::FmtBuilder(kind), _) => {
                return Some((
                    self.emit_fmt_builder(rf, kind, method, &args),
                    result_ty.clone(),
                ));
            }
            (Ty::Formatter, "pad" | "__pad_whole") => {
                let s = self.fn_arg(m.arg_list().and_then(|a| a.args().next()));
                let mut f = Frag::text("κσ.$fmtPad(");
                f.append(rf.clone()).push(", ").append(s);
                f.push(if method == "pad" {
                    ", true)"
                } else {
                    ", false)"
                });
                return Some((f, result_ty.clone()));
            }
            // The spec (`f.o`, absent without one).
            (Ty::Formatter, spec) => {
                let (field, default) = match spec {
                    "width" => ("w", "null"),
                    "precision" => ("p", "null"),
                    "fill" => ("fill", "\" \""),
                    "sign_plus" => ("plus", "false"),
                    "alternate" => ("alt", "false"),
                    "sign_aware_zero_pad" => ("zero", "false"),
                    "sign_minus" => return Some((Frag::text("false"), Ty::Bool)),
                    // `{:<}` / `{:>}` / `{:^}` as a `fmt::Alignment`, `None` without one.
                    "align" => {
                        let mut f = Frag::text("({\"<\": FmtAlignment.Left, \">\": FmtAlignment.Right, \"^\": FmtAlignment.Center}[");
                        f.append(rf.clone()).push(".o?.align] ?? null)");
                        return Some((f, result_ty.clone()));
                    }
                    _ => return None,
                };
                let mut f = Frag::text("(");
                f.append(rf.clone())
                    .push(format!(".o?.{field} ?? {default})"));
                return Some((f, result_ty.clone()));
            }
            _ => {}
        }
        match (rt, method) {
            // ---- sources
            (Ty::Str, "chars") => out(helper("iter", vec![])),
            (Ty::Str, "split") => {
                let p = match a0 {
                    Some(a) => {
                        let f = self.emit_expr(&a, None).0;
                        self.char_set_pattern(&a, f)
                    }
                    None => Frag::text("undefined"),
                };
                out(helper("split", vec![p]))
            }
            (Ty::Str, "split_whitespace") => out(helper("splitWhitespace", vec![])),
            (Ty::Str, "lines") => out(helper("lines", vec![])),
            (Ty::Vec(_) | Ty::Set(_), "iter" | "into_iter") => out(helper("iter", vec![])),
            // Over JS objects, the items are the objects themselves, so writes reach the Vec.
            (Ty::Vec(e), "iter_mut") if !self.prim(e) && **e != Ty::Unknown => {
                out(helper("iter", vec![]))
            }
            (Ty::Str, "split_at") => {
                let n = self.fn_arg(a0);
                let loc = super::js_string(&self.location_at(name_off));
                out(helper("splitAt", vec![n, Frag::text(loc)]))
            }
            (Ty::Vec(_), "chunks_exact") => {
                let n = self.fn_arg(a0);
                out(helper("chunksExact", vec![n]))
            }
            (Ty::Vec(_), "windows" | "chunks") => {
                let n = self.fn_arg(a0);
                out(helper(method, vec![n]))
            }
            (Ty::Map(..), "iter" | "into_iter") => out(call("entries", vec![])),
            // (Empties the map or set at once, as dropping a `Drain` does.)
            (Ty::Map(..) | Ty::Set(_), "drain") => out(call("drain", vec![])),
            (Ty::Map(..), "keys" | "into_keys") => out(call("keys", vec![])),
            (Ty::Map(..), "values" | "into_values") => out(call("values", vec![])),
            // A map of slots (`HashMap<u8, &mut i32>`): the values are slots already.
            (Ty::Map(..), "values_mut" | "iter_mut")
                if self.types.slot_map_iters.contains(&self.range_of(m.syntax())) =>
            {
                out(call(if method == "iter_mut" { "entries" } else { "values" }, vec![]))
            }
            // Slots over numbers, strings and bools; over JS objects, the values themselves.
            (Ty::Map(..), "values_mut" | "iter_mut")
                if self.types.slot_calls.contains(&self.range_of(m.syntax())) =>
            {
                let pairs = Frag::text(if method == "iter_mut" {
                    "true"
                } else {
                    "false"
                });
                out(helper("mapMutSlots", vec![pairs]))
            }
            (Ty::Map(_, v), "values_mut") if !self.prim(v) && **v != Ty::Unknown => {
                out(call("values", vec![]))
            }
            (Ty::Map(_, v), "iter_mut") if !self.prim(v) && **v != Ty::Unknown => {
                out(call("entries", vec![]))
            }

            // ---- Vec
            (Ty::Vec(_), "sort_by" | "sort_unstable_by") => {
                let f = self.fn_arg(a0);
                let mut s = rf.clone();
                s.push(".")
                    .append(Frag::mapped(name_off, "sort("))
                    .append(f)
                    .push(")");
                out(s)
            }
            (Ty::Vec(_), "sort_by_key" | "sort_unstable_by_key" | "sort_by_cached_key") => {
                let f = self.fn_arg(a0);
                out(helper("sortByKey", vec![f]))
            }
            (Ty::Vec(_), "retain") => {
                let f = self.fn_arg(a0);
                out(helper("retain", vec![f]))
            }
            (Ty::Vec(_), "dedup") => out(helper("dedup", vec![])),
            (Ty::Vec(_), "dedup_by_key") => {
                let f = self.fn_arg(a0);
                out(helper("dedupByKey", vec![f]))
            }
            (Ty::Vec(_), "extend") => {
                let src = self.iterable_arg(a0);
                out(helper("extend", vec![src]))
            }

            // ---- HashSet / HashMap
            (Ty::Set(_), "retain") => {
                let f = self.fn_arg(a0);
                out(call("retain", vec![f]))
            }
            (Ty::Set(_), "extend") | (Ty::Map(..), "extend") => {
                let src = self.iterable_arg(a0);
                out(call("extend", vec![src]))
            }
            (Ty::Set(_), "union" | "intersection" | "difference" | "symmetric_difference") => {
                let other = self.fn_arg(a0);
                let js = match method {
                    "symmetric_difference" => "symmetricDifference",
                    m2 => m2,
                };
                out(call(js, vec![other]))
            }
            (Ty::Map(..), "retain") => {
                // The closure's `v` is `&mut V`: alias the slot so writes stick.
                let f = match a0 {
                    Some(ast::Expr::ClosureExpr(c)) => {
                        let s = self.temp();
                        let subjects = vec![vec![format!("{s}[0]")], vec![format!("{s}[1]")]];
                        self.emit_closure_aliased(&c, vec![s], subjects)
                    }
                    other => {
                        let f = self.fn_arg(other);
                        let s = self.temp();
                        Frag::text(format!("({s}) => "))
                            .append(f)
                            .push(format!("({s}[0], {s}[1])"))
                            .clone()
                    }
                };
                out(call("retain", vec![f]))
            }

            // ---- Option
            (Ty::Option(_), m2) if crate::typeck::is_option_closure_method(m2) => {
                let first = self.fn_arg(a0);
                let rest: Vec<Frag> = a1
                    .map(|a| vec![self.emit_expr(&a, None).0])
                    .unwrap_or_default();
                let js = match m2 {
                    // (`map` makes a `Some` of the result: a marker when it's an `Option` or `()`.)
                    "map" => "optMapSome",
                    "and_then" => "optMap",
                    "filter" => "optFilter",
                    "unwrap_or_else" | "or_else" => "optOrElse",
                    "map_or" => "optMapOr",
                    "map_or_else" => "optMapOrElse",
                    "is_some_and" => "optIsSomeAnd",
                    "is_none_or" => "optIsNoneOr",
                    "or" => "optOr",
                    "zip" => "optZip",
                    "inspect" => "optInspect",
                    _ => unreachable!(),
                };
                // `*m.get_mut(k).unwrap_or_else(|| &mut d) += 1`: the slot (or the default's)
                // read through, unless a `let` or a call keeps it.
                let slot = m2 == "unwrap_or_else"
                    && self.types.slot_calls.contains(&self.range_of(
                        super::strip_parens_expr(&m.receiver()?).syntax(),
                    ))
                    && !m
                        .syntax()
                        .parent()
                        .is_some_and(|p| ast::LetStmt::can_cast(p.kind()))
                    && !self.types.slot_keeps.contains(&self.range_of(m.syntax()));
                if slot {
                    return Some((
                        helper(js, [vec![first], rest].concat()).wrap("(", ")[1]"),
                        self.ty_of(m.syntax()).unwrap_or(Ty::Unknown),
                    ));
                }
                out(helper(js, [vec![first], rest].concat()))
            }

            // ---- bool: `b.then(|| x)` / `b.then_some(x)` (the value is only evaluated when true)
            (Ty::Bool, "then" | "then_some") => {
                let v = match (&a0, method) {
                    (Some(a), "then") => {
                        let f = self.fn_arg(Some(a.clone()));
                        f.wrap("(", ")()")
                    }
                    (Some(a), _) => {
                        let (f, ty) = self.emit_expr(a, None);
                        self.by_value(a, f, &ty)
                    }
                    _ => Frag::text("undefined"),
                };
                let mut f = rf.clone().wrap("(", " ? ");
                f.append(v).push(" : null)");
                out(f)
            }

            // ---- char
            (Ty::Char, m2) if crate::typeck::char_predicate(m2).is_some() => {
                let re = crate::typeck::char_predicate(m2).unwrap();
                let mut f = Frag::mapped(name_off, format!("{re}.test("));
                f.append(rf.clone()).push(")");
                out(f)
            }
            (Ty::Int(IntKind::U8), m2)
                if m2.starts_with("is_ascii") && crate::typeck::char_predicate(m2).is_some() =>
            {
                let re = crate::typeck::char_predicate(m2).unwrap();
                let mut f = Frag::mapped(name_off, format!("{re}.test(String.fromCharCode("));
                f.append(rf.clone()).push("))");
                out(f)
            }
            (Ty::Int(IntKind::U8), "to_ascii_lowercase" | "to_ascii_uppercase") => {
                let (lo, hi, d) = if method == "to_ascii_lowercase" {
                    (65, 90, "+ 32")
                } else {
                    (97, 122, "- 32")
                };
                let mut f = Frag::mapped(name_off, "((c) => (c >= ".to_string());
                f.push(format!("{lo} && c <= {hi} ? c {d} : c))("));
                f.append(rf.clone()).push(")");
                out(f)
            }
            (Ty::Char, "to_ascii_uppercase" | "to_ascii_lowercase") => {
                let upper = method == "to_ascii_uppercase";
                out(helper(
                    if upper { "asciiUpper" } else { "asciiLower" },
                    vec![],
                ))
            }
            (Ty::Char, "to_uppercase" | "to_lowercase") => {
                let js = if method == "to_uppercase" {
                    "toUpperCase"
                } else {
                    "toLowerCase"
                };
                let mut f = Frag::mapped(name_off, "κσ.$iter(");
                f.append(rf.clone()).push(format!(".{js}())"));
                out(f)
            }
            (Ty::Char, "to_digit" | "is_digit") => {
                let radix = self.fn_arg(a0);
                let f = helper("toDigit", vec![radix]);
                out(if method == "is_digit" {
                    f.wrap("(", " != null)")
                } else {
                    f
                })
            }

            // ---- comparisons
            (_, "cmp") => {
                let other = self.fn_arg(a0);
                out(helper("cmp", vec![other]))
            }
            (_, "partial_cmp") => {
                let other = self.fn_arg(a0);
                out(helper("partialCmp", vec![other]))
            }
            (t, "eq" | "ne") if !matches!(t, Ty::Iter { .. } | Ty::Closure { .. }) => {
                let other = self.fn_arg(a0);
                let f = helper("eq", vec![other]);
                out(if method == "ne" { f.wrap("!", "") } else { f })
            }
            (t, op @ ("lt" | "le" | "gt" | "ge"))
                if !matches!(t, Ty::Iter { .. } | Ty::Closure { .. }) =>
            {
                let other = self.fn_arg(a0);
                let op = match op {
                    "lt" => "<",
                    "le" => "<=",
                    "gt" => ">",
                    _ => ">=",
                };
                let f = helper("partialCmp", vec![other]);
                out(f.wrap("κσ.$pord(", &format!(", \"{op}\")")))
            }
            (Ty::Ordering, m2) => {
                let f = match m2 {
                    "reverse" => helper("ordReverse", vec![]),
                    "then" => {
                        let o = self.fn_arg(a0);
                        helper("ordThen", vec![o])
                    }
                    "then_with" => {
                        let o = self.fn_arg(a0);
                        helper("ordThenWith", vec![o])
                    }
                    "is_lt" => rf.clone().wrap("(", " < 0)"),
                    "is_le" => rf.clone().wrap("(", " <= 0)"),
                    "is_gt" => rf.clone().wrap("(", " > 0)"),
                    "is_ge" => rf.clone().wrap("(", " >= 0)"),
                    "is_eq" => rf.clone().wrap("(", " === 0)"),
                    "is_ne" => rf.clone().wrap("(", " !== 0)"),
                    _ => return None,
                };
                out(f)
            }

            // ---- iterators
            (Ty::Iter { elem, .. }, m2) => {
                let elem = (**elem).clone();
                self.emit_iter_method(m, m2, rf, &elem, a0, a1, &result_ty, &call)
            }
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_iter_method(
        &mut self,
        m: &ast::MethodCallExpr,
        method: &str,
        rf: &Frag,
        elem: &Ty,
        a0: Option<ast::Expr>,
        a1: Option<ast::Expr>,
        result_ty: &Ty,
        call: &dyn Fn(&str, Vec<Frag>) -> Frag,
    ) -> Option<(Frag, Ty)> {
        let simple = |js: &str| -> &'static str {
            match js {
                "map" => "map",
                "filter" => "filter",
                "filter_map" => "filterMap",
                "enumerate" => "enumerate",
                "rev" => "rev",
                "cycle" => "cycle",
                "take" => "take",
                "skip" => "skip",
                "step_by" => "stepBy",
                "take_while" => "takeWhile",
                "skip_while" => "skipWhile",
                "inspect" => "inspect",
                "count" => "count",
                "as_str" => "asStr",
                "to_string" => "toString",
                "last" => "last",
                "nth" => "nth",
                "next" => "next",
                "min" => "min",
                "max" => "max",
                "min_by_key" => "minByKey",
                "max_by_key" => "maxByKey",
                "min_by" => "minBy",
                "max_by" => "maxBy",
                "any" => "any",
                "all" => "all",
                "find" => "find",
                "position" => "position",
                "rposition" => "rposition",
                "partition" => "partition",
                "unzip" => "unzip",
                "map_while" => "mapWhile",
                "find_map" => "findMap",
                "reduce" => "reduce",
                "for_each" => "forEach",
                "peekable" => "peekable",
                "peek" => "peek",
                "next_if" => "nextIf",
                "next_back" => "nextBack",
                "nth_back" => "nthBack",
                "len" => "len",
                "size_hint" => "sizeHint",
                "as_slice" => "asSlice",
                "into_slice" => "intoSlice",
                "rfind" => "rfind",
                "is_sorted" => "isSorted",
                "is_sorted_by_key" => "isSortedByKey",
                "is_sorted_by" => "isSortedBy",
                "remainder" | "into_remainder" => "remainder",
                _ => "",
            }
        };
        let f = match method {
            // A slot over the buffered item (numbers, strings, bools), else the item itself.
            "peek_mut" => {
                if self.types.slot_calls.contains(&self.range_of(m.syntax())) {
                    call("peekMut", vec![])
                } else {
                    call("peek", vec![])
                }
            }
            "cloned" | "copied" => {
                if self.prim(elem) {
                    rf.clone()
                } else {
                    call("map", vec![Frag::text("κσ.$clone")])
                }
            }
            "flat_map" => {
                // A closure returning an Option keeps the `Some`s, like filter_map.
                let returns_option = matches!(
                    a0.as_ref().and_then(|a| self.ty_of(a.syntax())),
                    Some(Ty::Closure { ret, .. }) if matches!(*ret, Ty::Option(_))
                );
                // (One returning a `Result` keeps the `Ok` values.)
                let returns_result = matches!(
                    a0.as_ref().and_then(|a| self.ty_of(a.syntax())),
                    Some(Ty::Closure { ret, .. }) if matches!(*ret, Ty::Result(..))
                );
                let f = self.fn_arg(a0);
                if returns_result {
                    let mut g = Frag::text("((f) => (x) => κσ.$resIter(f(x)))(");
                    g.append(f).push(")");
                    call("flatMap", vec![g])
                } else if returns_option {
                    call("filterMap", vec![f])
                } else if let Some(n) = self.types.flat_sizes.get(&self.range_of(m.syntax())) {
                    // (Arrays of one length: Rust's `size_hint` counts by it.)
                    call("flatMap", vec![f, Frag::text(n.to_string())])
                } else {
                    call("flatMap", vec![f])
                }
            }
            "flatten" => {
                if matches!(elem, Ty::Option(_)) {
                    call("filterMap", vec![Frag::text("(x) => x")])
                } else if matches!(elem, Ty::Result(..)) {
                    call("flatMap", vec![Frag::text("(r) => (r.$tag ? [] : [r[0]])")])
                } else if let Some(n) = self.types.flat_sizes.get(&self.range_of(m.syntax())) {
                    call("flatten", vec![Frag::text(n.to_string())])
                } else {
                    call("flatten", vec![])
                }
            }
            "zip" | "chain" => {
                let other = self.iterable_arg(a0);
                call(method, vec![other])
            }
            "fold" | "rfold" => {
                let init = self.fn_arg(a0);
                let f = self.fn_arg(a1);
                call(method, vec![init, f])
            }
            // The same iterator: JS iterators stay done, and `by_ref()` adapters advance it.
            // (`into_iter()` of an iterator is itself.)
            "fuse" | "by_ref" | "into_iter" => rf.clone(),
            "next_if_eq" => {
                let x = self.fn_arg(a0);
                call(
                    "nextIf",
                    vec![Frag::text("(y) => κσ.$eq(y, ").append(x).push(")").clone()],
                )
            }
            "try_fold" | "try_rfold" | "try_for_each" => {
                let (init, f) = if method != "try_for_each" {
                    (self.fn_arg(a0), self.fn_arg(a1))
                } else {
                    (Frag::text("undefined"), self.fn_arg(a0))
                };
                let option = matches!(result_ty, Ty::Option(_));
                let fold = method != "try_for_each";
                call(
                    if method == "try_rfold" { "tryRfold" } else { "tryFold" },
                    vec![init, f, Frag::text(format!("{option}, {fold}"))],
                )
            }
            "eq" | "ne" | "lt" | "le" | "gt" | "ge" | "cmp" | "partial_cmp" => {
                let other = self.iterable_arg(a0);
                let op = match method {
                    "eq" => "=== 0",
                    "ne" => "!== 0",
                    "lt" => "< 0",
                    "le" => "<= 0",
                    "gt" => "> 0",
                    "ge" => ">= 0",
                    _ => "",
                };
                let c = call(
                    "cmpWith",
                    vec![
                        other,
                        Frag::text((method == "eq" || method == "ne").to_string()),
                    ],
                );
                if method == "partial_cmp" {
                    // `None` when a NaN makes them incomparable.
                    c.wrap("κσ.$ordOpt(", ")")
                } else if op.is_empty() {
                    // (`partial_cmp`'s `Some(ordering)` is the ordering itself.)
                    c
                } else {
                    c.wrap("(", &format!(" {op})"))
                }
            }
            "scan" => {
                let boxed = a0
                    .as_ref()
                    .and_then(|a| self.ty_of(a.syntax()))
                    .is_some_and(|t| crate::typeck::ptr_cellable(&t) || self.types.adts.atom_ty(&t));
                let init = self.fn_arg(a0);
                let f = self.fn_arg(a1);
                call("scan", vec![init, f, Frag::text(boxed.to_string())])
            }
            // `impl Sum for T`: `T.sum(iter)`.
            "sum" | "product" if matches!(result_ty, Ty::Adt(n, _) if self.types.adts.method(n, method).is_some()) =>
            {
                let Ty::Adt(n, _) = result_ty else {
                    unreachable!()
                };
                let mut f = Frag::text(format!("{}.{method}(", self.class(n)));
                f.append(rf.clone()).push(")");
                f
            }
            // `T: Sum`: by `T`'s class (a number kind, or the type's own `sum`).
            "sum" | "product" if matches!(result_ty, Ty::Param(_)) => {
                let dict = self.dict_of(result_ty);
                let mut f = Frag::text("κσ.$gsum(");
                f.append(rf.clone())
                    .push(format!(", {dict}, {})", method == "product"));
                f
            }
            "sum" | "product" => {
                let (mut op, start) = arith_fold(method, result_ty);
                // Debug builds: a sum or product past the type's range panics.
                if super::overflow_checks()
                    && let Ty::Int(k) = result_ty
                {
                    let (min, max) = super::int_bounds(*k);
                    let sign = if method == "sum" { "+" } else { "*" };
                    // (rustc reports it inside core's iterator code.)
                    let loc = super::js_string("<std>");
                    op = format!("(a, b) => κσ.$ckArith(a, b, \"{sign}\", {min}, {max}, {loc})");
                }
                call(method, vec![Frag::text(op), Frag::text(start)])
            }
            "collect" => {
                let into = |t: &Ty| match t {
                    Ty::Set(_) => "collectSet",
                    Ty::Map(..) => "collectMap",
                    Ty::Str => "collectString",
                    Ty::Coll(crate::ty::Coll::VecDeque, _) => "collectDeque",
                    Ty::Coll(crate::ty::Coll::BTreeSet, _) => "collectBTreeSet",
                    Ty::Coll(crate::ty::Coll::BTreeMap, _) => "collectBTreeMap",
                    Ty::Coll(crate::ty::Coll::IndexSet, _) => "collectIndexSet",
                    Ty::Coll(crate::ty::Coll::IndexMap, _) => "collectIndexMap",
                    Ty::Coll(crate::ty::Coll::BinaryHeap, _) => "collectHeap",
                    _ => "collectVec",
                };
                match result_ty {
                    // `trees.collect::<TokenStream>()` in a proc-macro crate.
                    Ty::Adt(n, _) if n == "TokenStream" => {
                        let text = rf.clone().wrap("κσ.$tokensJoin(", ")");
                        self.construct("TokenStream", 0, vec![text])
                    }
                    Ty::Result(c, _) => call(
                        "collectResult",
                        vec![Frag::text(format!("\"${}\"", into(c)))],
                    ),
                    Ty::Option(c) => call(
                        "collectOption",
                        vec![Frag::text(format!("\"${}\"", into(c)))],
                    ),
                    // `C: FromIterator<T>`: `$C.from_iter(it)`.
                    Ty::Param(_) => {
                        let mut f = Frag::text(format!("{}.from_iter(", self.dict_of(result_ty)));
                        f.append(rf.clone()).push(")");
                        f
                    }
                    // `impl FromIterator<T> for Bag`: `Bag.from_iter(it)`.
                    Ty::Adt(n, _) if self.types.adts.method(n, "from_iter").is_some() => {
                        // (One of several `impl FromIterator<X>`: its key.)
                        let key = self
                            .types
                            .method_keys
                            .get(&self.range_of(m.syntax()))
                            .cloned()
                            .unwrap_or_else(|| "from_iter".into());
                        let mut f = Frag::text(format!("{}.{key}(", self.class(n)));
                        f.append(rf.clone()).push(")");
                        f
                    }
                    t => call(into(t), vec![]),
                }
            }
            m2 if !simple(m2).is_empty() => {
                let args: Vec<Frag> = [a0, a1]
                    .into_iter()
                    .flatten()
                    .map(|a| self.emit_expr(&a, None).0)
                    .collect();
                call(simple(m2), args)
            }
            _ => return None,
        };
        Some((f, result_ty.clone()))
    }
}

/// The add/multiply function and starting value for `sum` / `product` of `ty`, wrapping like the
/// integer type does. Float sums start at -0.0, as in Rust.
fn arith_fold(method: &str, ty: &Ty) -> (String, &'static str) {
    let k = match ty {
        Ty::Int(k) => Some(*k),
        Ty::IntLit => Some(IntKind::I32),
        _ => None,
    };
    let wrap = |e: &str| match k.and_then(|k| k.wrap_parts()) {
        Some((pre, post)) => format!("{pre}{e}{post}"),
        None => e.to_string(),
    };
    match (method, ty) {
        ("sum", Ty::Int(k)) if k.is_big() => (
            format!(
                "(a, b) => {}",
                super::wrap_big(Frag::text("a + b"), *k).plain()
            ),
            "0n",
        ),
        ("product", Ty::Int(k)) if k.is_big() => (
            format!(
                "(a, b) => {}",
                super::wrap_big(Frag::text("a * b"), *k).plain()
            ),
            "1n",
        ),
        // (`f32`: each step rounded to f32, as the hardware does.)
        ("sum", Ty::Float { f32: true }) => ("(a, b) => Math.fround(a + b)".into(), "-0"),
        ("product", Ty::Float { f32: true }) => ("(a, b) => Math.fround(a * b)".into(), "1"),
        ("sum", Ty::Float { .. }) => ("(a, b) => a + b".into(), "-0"),
        ("sum", _) => (format!("(a, b) => {}", wrap("a + b")), "0"),
        ("product", Ty::Float { .. }) => ("(a, b) => a * b".into(), "1"),
        ("product", _) if k.is_some_and(|k| k.is_narrow()) => {
            (format!("(a, b) => {}", wrap("Math.imul(a, b)")), "1")
        }
        _ => ("(a, b) => a * b".into(), "1"),
    }
}

/// The items' type of something `.entries(..)` takes.
fn fn_elem(t: &Ty) -> Ty {
    match t {
        Ty::Vec(e) | Ty::Set(e) | Ty::Option(e) => (**e).clone(),
        Ty::Iter { elem, .. } => (**elem).clone(),
        Ty::Coll(_, v) => fn_elem(v),
        Ty::Map(k, v) => Ty::Tuple(vec![(**k).clone(), (**v).clone()]),
        _ => Ty::Unknown,
    }
}
