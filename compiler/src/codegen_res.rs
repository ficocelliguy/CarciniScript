//! Codegen for `Result`: `κσ.Ok(v)` / `κσ.Err(e)` (a `$tag` of 0 / 1 and the value at `[0]`),
//! `?`, patterns, the combinators, `str::parse` and `Option::ok_or`. A child module of `codegen`.

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};

use super::{Codegen, Frag, PatCode, debug_fn, default_value, js_string, strip_parens_expr};
use crate::ty::Ty;

/// A formatter function for `{:?}` of `ty`.
fn fmt_of(ty: &Ty) -> String {
    debug_fn(ty).unwrap_or_else(|| "String".into())
}

impl Codegen<'_> {
    /// `Ok(x)` / `Err(e)`.
    pub(super) fn emit_result_ctor(&mut self, c: &ast::CallExpr, variant: usize) -> (Frag, Ty) {
        let args = self.emit_args(c.arg_list(), &[]);
        let arg = args
            .into_iter()
            .next()
            .unwrap_or_else(|| Frag::text("undefined"));
        let name = if variant == 0 { "Ok" } else { "Err" };
        let mut f = Frag::mapped(self.off(c.syntax()), format!("κσ.{name}("));
        f.append(arg).push(")");
        let ty = self.ty_of(c.syntax()).unwrap_or(Ty::Unknown);
        (f, ty)
    }

    /// `Ok(p)` / `Err(p)`.
    pub(super) fn lower_result_pat(
        &mut self,
        tp: &ast::TupleStructPat,
        variant: usize,
        subject: &str,
        out: &mut PatCode,
    ) {
        out.conds
            .push(Frag::text(format!("{subject}.$tag === {variant}")));
        if let Some(f) = tp.fields().next() {
            self.lower_pat(&f, &format!("{subject}[0]"), out);
        }
    }

    /// Methods on `Result<T, E>`.
    pub(super) fn emit_result_method(
        &mut self,
        m: &ast::MethodCallExpr,
        rf: &Frag,
        t: &Ty,
        e: &Ty,
        method: &str,
    ) -> Option<(Frag, Ty)> {
        let name_off = m.name_ref().map(|n| self.off(n.syntax())).unwrap_or(0);
        // rustc's `#[track_caller]` location for a method call is the method name.
        let loc = js_string(&self.location_at(name_off));
        let result_ty = self.ty_of(m.syntax()).unwrap_or(Ty::Unknown);
        let args: Vec<ast::Expr> = m.arg_list().map(|a| a.args().collect()).unwrap_or_default();
        let arg = |cg: &mut Self, i: usize| -> Frag {
            match args.get(i) {
                Some(a) => {
                    let (f, ty) = cg.emit_expr(a, None);
                    cg.by_value(a, f, &ty)
                }
                None => Frag::text("undefined"),
            }
        };
        let helper = |name: &str, rest: Vec<Frag>| {
            let mut all = vec![rf.clone()];
            all.extend(rest);
            let mut f = Frag::mapped(name_off, format!("κσ.${name}("));
            f.append(Frag::join(all, ", ")).push(")");
            f
        };
        let f = match method {
            "is_ok" => rf.clone().wrap("(", ".$tag === 0)"),
            "is_err" => rf.clone().wrap("(", ".$tag === 1)"),
            "unwrap" => helper("resUnwrap", vec![Frag::text(fmt_of(e)), Frag::text(loc)]),
            "expect" => {
                let msg = arg(self, 0);
                helper(
                    "resExpect",
                    vec![msg, Frag::text(fmt_of(e)), Frag::text(loc)],
                )
            }
            "unwrap_err" => helper("resUnwrapErr", vec![Frag::text(fmt_of(t)), Frag::text(loc)]),
            "expect_err" => {
                let msg = arg(self, 0);
                helper(
                    "resExpectErr",
                    vec![msg, Frag::text(fmt_of(t)), Frag::text(loc)],
                )
            }
            "unwrap_or" => {
                let d = arg(self, 0);
                helper("resOr", vec![d])
            }
            "unwrap_or_default" => {
                let d = default_value(t).unwrap_or_else(|| "undefined".into());
                helper("resOr", vec![Frag::text(d)])
            }
            "unwrap_or_else" => {
                let f = arg(self, 0);
                helper("resOrElse", vec![f])
            }
            "ok" => helper("resOk", vec![]),
            "err" => helper("resErr", vec![]),
            "map" => {
                let f = arg(self, 0);
                helper("resMap", vec![f])
            }
            "map_err" => {
                let f = arg(self, 0);
                helper("resMapErr", vec![f])
            }
            "and_then" => {
                let f = arg(self, 0);
                helper("resAndThen", vec![f])
            }
            "or_else" => {
                let f = arg(self, 0);
                helper("resOrElseRes", vec![f])
            }
            "or" => {
                let o = arg(self, 0);
                helper("resOr2", vec![o])
            }
            "and" => {
                let o = arg(self, 0);
                helper("resAnd2", vec![o])
            }
            "is_ok_and" => {
                let f = arg(self, 0);
                helper("resIsOkAnd", vec![f])
            }
            "is_err_and" => {
                let f = arg(self, 0);
                helper("resIsErrAnd", vec![f])
            }
            "inspect" => {
                let f = arg(self, 0);
                helper("resInspect", vec![f])
            }
            "inspect_err" => {
                let f = arg(self, 0);
                helper("resInspectErr", vec![f])
            }
            "transpose" => helper("resTranspose", vec![]),
            "iter" | "into_iter" | "iter_mut" => helper("resIter", vec![]),
            "map_or" => {
                let d = arg(self, 0);
                let f = arg(self, 1);
                helper("resMapOr", vec![d, f])
            }
            "map_or_else" => {
                let d = arg(self, 0);
                let f = arg(self, 1);
                helper("resMapOrElse", vec![d, f])
            }
            // `*r.as_mut().unwrap() += 1` of a number: a slot over the payload.
            "as_mut" if self.types.slot_calls.contains(&self.range_of(m.syntax())) => {
                helper("resSlot", vec![])
            }
            "as_ref" | "as_mut" => rf.clone(),
            "clone" | "cloned" | "copied" => {
                let mut f = Frag::mapped(name_off, "κσ.$clone(");
                f.append(rf.clone()).push(")");
                f
            }
            _ => return None,
        };
        // `*r.as_mut().unwrap() += 1`: the slot's value, a place writes go to. (`let x = ..`, an
        // argument or a return keep the slot.)
        if matches!(method, "unwrap" | "expect")
            && let Some(ast::Expr::MethodCallExpr(am)) = m.receiver().map(|r| strip_parens_expr(&r))
            && am.name_ref().is_some_and(|n| n.text() == "as_mut")
            && self.types.slot_calls.contains(&self.range_of(am.syntax()))
            && !crate::typeck::slot_keep_position(m.syntax())
        {
            return Some((f.wrap("", "[1]"), result_ty));
        }
        Some((f, result_ty))
    }

    /// `opt.ok_or(e)` / `opt.ok_or_else(|| e)`.
    pub(super) fn emit_ok_or(
        &mut self,
        m: &ast::MethodCallExpr,
        rf: &Frag,
        method: &str,
    ) -> (Frag, Ty) {
        let name_off = m.name_ref().map(|n| self.off(n.syntax())).unwrap_or(0);
        let arg = m
            .arg_list()
            .and_then(|a| a.args().next())
            .map(|a| self.emit_expr(&a, None).0)
            .unwrap_or_else(|| Frag::text("undefined"));
        let name = if method == "ok_or" {
            "okOr"
        } else {
            "okOrElse"
        };
        let mut f = Frag::mapped(name_off, format!("κσ.${name}("));
        f.append(rf.clone()).push(", ").append(arg).push(")");
        (f, self.ty_of(m.syntax()).unwrap_or(Ty::Unknown))
    }

    /// `s.parse::<T>()`.
    pub(super) fn emit_parse(&mut self, m: &ast::MethodCallExpr, rf: &Frag) -> (Frag, Ty) {
        let name_off = m.name_ref().map(|n| self.off(n.syntax())).unwrap_or(0);
        let ty = self.ty_of(m.syntax()).unwrap_or(Ty::Unknown);
        let target = match &ty {
            Ty::Result(t, _) => (**t).clone(),
            _ => Ty::Unknown,
        };
        if matches!(&target, Ty::Adt(n, _) if n == "TokenStream")
            && self.types.adts.defs.contains_key("TokenStream")
        {
            let ts = self.construct("TokenStream", 0, vec![rf.clone()]);
            let mut f = Frag::mapped(name_off, "κσ.Ok(");
            f.append(ts).push(")");
            return (f, ty);
        }
        // `impl FromStr for T`: `T.from_str(s)`.
        if let Ty::Adt(n, targs) = &target
            && self.types.adts.method(n, "from_str").is_some()
        {
            let mut f = Frag::mapped(name_off, format!("{}.from_str(", self.class(n)));
            f.append(rf.clone());
            // (`impl<Tz: TimeZone> FromStr for DateTime<Tz>` that calls `Tz::f()`: `Tz`'s class.)
            let dicts = self
                .types
                .dict_params
                .get(&format!("{n}::from_str"))
                .cloned()
                .unwrap_or_default();
            let params = self.types.adts.defs.get(n).map(|d| d.type_params.clone());
            for d in dicts {
                let arg = params
                    .as_ref()
                    .and_then(|ps| ps.iter().position(|p| *p == d))
                    .and_then(|i| targs.get(i));
                let js = arg.map_or_else(|| "undefined".to_string(), |a| self.dict_of(a));
                f.push(format!(", {js}"));
            }
            f.push(")");
            return (f, ty);
        }
        // `s.parse::<T>()` with `T: FromStr`: `T`'s class parses it.
        if let Ty::Param(_) = &target {
            let dict = self.dict_of(&target);
            let mut f = Frag::mapped(name_off, format!("κσ.$tparse({dict}, "));
            f.append(rf.clone()).push(")");
            return (f, ty);
        }
        if target == Ty::Str {
            let mut f = Frag::mapped(name_off, "κσ.Ok(");
            f.append(rf.clone()).push(")");
            return (f, ty);
        }
        let (name, extra) = match &target {
            Ty::Float { .. } => ("parseFloat", String::new()),
            Ty::Bool => ("parseBool", String::new()),
            Ty::Char => ("parseChar", String::new()),
            Ty::Int(k) if k.is_big() => {
                ("parseInt128", format!(", {}, {}", k.is_signed(), k.bits()))
            }
            Ty::Int(k) => {
                let (min, max) = k.min_max();
                ("parseInt", format!(", {min}, {max}"))
            }
            _ => ("parseInt", ", -2147483648, 2147483647".to_string()),
        };
        let mut f = Frag::mapped(name_off, format!("κσ.${name}("));
        f.append(rf.clone()).push(format!("{extra})"));
        (f, ty)
    }
}
