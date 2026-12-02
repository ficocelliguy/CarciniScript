//! Type checking for closures, iterators, `Ordering`, and the std methods that take closures.
//! A child module of `typeck`, so it works directly on the checker's state.

use std::collections::HashMap;

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};

use super::{Checker, Mutation, USIZE, VarKind};
use crate::ty::Ty;

impl Checker<'_> {
    // ------------------------------------------------------------ closures

    /// `|params| body`. Parameter and return types come from annotations, then from the expected
    /// closure type (so `v.iter().map(|x| x.len())` knows `x`), then from fresh variables.
    pub(super) fn closure(&mut self, c: &ast::ClosureExpr, expected: Option<&Ty>) -> Ty {
        // `async |x| ..`: calling it gives a future of the body's value.
        let is_async = c.async_token().is_some();
        let params: Vec<ast::Param> = c
            .param_list()
            .map(|l| l.params().collect())
            .unwrap_or_default();
        let hint = match expected.map(|e| self.shallow(e)) {
            Some(Ty::Closure { params: ps, ret }) if ps.len() == params.len() => Some((ps, *ret)),
            _ => None,
        };
        self.scopes.push(HashMap::new());
        // (Slot items for this closure's parameters; nested closures get none.)
        let slot_params = std::mem::take(&mut self.closure_slots);
        let mut ptys = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let annotated = p.ty().map(|t| self.closure_param_ty(&t));
            let t = match (annotated, &hint) {
                (Some(t), Some((ps, _))) => {
                    self.unify(&t, &ps[i]);
                    // (`|s: &String|` given to a `FnMut(&mut String)`: still a cell.)
                    match (&t, self.shallow(&ps[i])) {
                        (Ty::MutRef(_), _) => t,
                        (_, m @ Ty::MutRef(_)) => m,
                        _ => t,
                    }
                }
                (Some(t), None) => t,
                (None, Some((ps, _))) => self.shallow(&ps[i]),
                (None, None) => self.fresh(VarKind::General),
            };
            // `|s| write!(s, "-")` for a `FnMut(&mut String)`: `s` is a cell, which the caller
            // passes (`f(&mut out)`), so the writes reach the caller's string.
            let t = match t {
                Ty::MutRef(inner) => {
                    if let Some(ast::Pat::IdentPat(ip)) = p.pat()
                        && let Some(n) = ip.name()
                    {
                        let r = self.range(n.syntax());
                        self.boxed.insert(r);
                    }
                    ptys.push(Ty::MutRef(inner.clone()));
                    *inner
                }
                t => {
                    ptys.push(t.clone());
                    t
                }
            };
            if let Some(pat) = p.pat() {
                self.pat(&pat, &t);
                if p.ty().is_some_and(|t| crate::typeck::is_ptr_type(&t))
                    && let ast::Pat::IdentPat(ip) = &pat
                    && let Some(n) = ip.name()
                {
                    let r = self.range(n.syntax());
                    self.ptrs.typed_locals.insert(r);
                }
                if let Some((_, shape)) = slot_params.iter().find(|(j, _)| *j == i) {
                    self.bind_slot_shape(&pat, shape);
                }
            }
        }
        // Closure parameters are usually references (`&T`, `&mut T` from iter_mut/retain/
        // and_modify); writing through them with `*x = ..` is allowed.
        if let Some(scope) = self.scopes.last_mut() {
            for local in scope.values_mut() {
                local.reference.get_or_insert(true);
            }
        }
        let ret = match (c.ret_type().and_then(|r| r.ty()), &hint) {
            (Some(t), _) => self.lower_type(&t),
            (None, Some((_, r))) => r.clone(),
            (None, None) => self.fresh(VarKind::General),
        };
        let ret = if is_async && c.ret_type().is_none() {
            self.async_closure_output(ret)
        } else {
            ret
        };
        let saved_ret = std::mem::replace(&mut self.ret_ty, ret.clone());
        let saved_async = std::mem::replace(&mut self.in_async, is_async);
        // A closure body can't `break` out of the loop around it.
        let saved_loops = std::mem::take(&mut self.loops);
        let tries = self.open_tries.len();
        if let Some(body) = c.body() {
            let found = self.infer(&body, Some(&ret));
            if !self.unify(&found, &ret) {
                let msg = format!(
                    "mismatched types: expected `{}`, found `{}`",
                    self.describe(&ret),
                    self.describe(&found)
                );
                self.error(body.syntax(), msg);
            }
        }
        self.settle_open_tries(tries);
        self.ret_ty = saved_ret;
        self.in_async = saved_async;
        self.loops = saved_loops;
        self.scopes.pop();
        let ret = if is_async {
            Ty::Future(Box::new(ret))
        } else {
            ret
        };
        Ty::Closure {
            params: ptys,
            ret: Box::new(ret),
        }
    }

    /// The output of an `async` closure without a return annotation, from the return type it's
    /// expected to have (`impl Future<Output = T>`), or a fresh type.
    fn async_closure_output(&mut self, hinted: Ty) -> Ty {
        match self.shallow(&hinted) {
            Ty::Future(t) => *t,
            _ => self.fresh(VarKind::General),
        }
    }

    /// Check `arg` as a closure (or function item) of the given shape; returns its return type.
    pub(super) fn closure_arg(&mut self, arg: Option<&ast::Expr>, params: Vec<Ty>, ret: Ty) -> Ty {
        if let Some(a) = arg {
            let expected = Ty::Closure {
                params,
                ret: Box::new(ret.clone()),
            };
            self.check(a, &expected);
        }
        ret
    }

    /// A closure type's parameter: `&mut i32` / `&mut String` (or `&mut T`) is a `MutRef`, which
    /// the closure takes as a cell.
    pub(super) fn closure_param_ty(&mut self, p: &ast::Type) -> Ty {
        if let ast::Type::RefType(r) = p
            && r.mut_token().is_some()
            && let Some(inner) = r.ty()
        {
            let t = self.lower_type(&inner);
            return if self.cell_param(&t) {
                Ty::MutRef(Box::new(t))
            } else {
                t
            };
        }
        self.lower_type(p)
    }

    /// `impl Fn(A) -> R`, `&dyn FnMut(A)`, `fn(A) -> R`.
    pub(super) fn lower_fn_type(&mut self, t: &ast::Type) -> Option<Ty> {
        let (params, ret): (Vec<ast::Type>, Option<ast::Type>) = match t {
            ast::Type::FnPtrType(f) => (
                f.param_list()?.params().filter_map(|p| p.ty()).collect(),
                f.ret_type().and_then(|r| r.ty()),
            ),
            ast::Type::ImplTraitType(i) => return self.lower_fn_bounds(&i.type_bound_list()?),
            ast::Type::DynTraitType(d) => return self.lower_fn_bounds(&d.type_bound_list()?),
            _ => return None,
        };
        let params = params.iter().map(|p| self.closure_param_ty(p)).collect();
        let ret = ret.map(|r| self.lower_type(&r)).unwrap_or(Ty::Unit);
        Some(Ty::Closure {
            params,
            ret: Box::new(ret),
        })
    }

    /// `Fn(A, B) -> R` (or `FnMut` / `FnOnce`) among `bounds`, as a closure type.
    pub(super) fn lower_fn_bounds(&mut self, bounds: &ast::TypeBoundList) -> Option<Ty> {
        let seg = bounds.bounds().find_map(|b| match b.ty()? {
            ast::Type::PathType(p) => {
                let seg = p.path()?.segment()?;
                let name = seg.name_ref()?.text().to_string();
                matches!(
                    name.as_str(),
                    "Fn" | "FnMut" | "FnOnce" | "AsyncFn" | "AsyncFnMut" | "AsyncFnOnce"
                )
                .then_some(seg)
            }
            _ => None,
        })?;
        // `AsyncFn(A) -> R`: calling it gives a future of `R`.
        let is_async = seg
            .name_ref()
            .is_some_and(|n| n.text().to_string().starts_with("Async"));
        let params: Vec<ast::Type> = seg
            .parenthesized_arg_list()?
            .type_args()
            .filter_map(|a| a.ty())
            .collect();
        let ret = seg.ret_type().and_then(|r| r.ty());
        let params = params.iter().map(|p| self.closure_param_ty(p)).collect();
        let ret = ret.map(|r| self.lower_type(&r)).unwrap_or(Ty::Unit);
        let ret = if is_async {
            Ty::Future(Box::new(ret))
        } else {
            ret
        };
        Some(Ty::Closure {
            params,
            ret: Box::new(ret),
        })
    }

    // ------------------------------------------------------------ helpers

    /// `.field(..)`, `.entry(..)`, `.entries(..)`, `.key(..)`, `.value(..)`, `.finish()` on a
    /// `DebugStruct` / `DebugTuple` / `DebugList` / `DebugSet` / `DebugMap`.
    fn fmt_builder_method(
        &mut self,
        m: &ast::MethodCallExpr,
        kind: &str,
        method: &str,
        args: &[ast::Expr],
    ) -> Ty {
        let fmt_result = Ty::Result(
            Box::new(Ty::Unit),
            Box::new(Ty::Extern("fmt::Error".into())),
        );
        let builder = Ty::FmtBuilder(kind.to_string());
        let value = |c: &mut Self, a: &ast::Expr| {
            let t = c.infer(a, None);
            c.check_debug_value(a.syntax(), &t);
        };
        let ok = match (kind, method) {
            (_, "finish" | "finish_non_exhaustive") => {
                self.arg_count(m.syntax(), "method", 0, args.len());
                return fmt_result;
            }
            ("DebugStruct", "field") => {
                self.arg_count(m.syntax(), "method", 2, args.len());
                if let [n, v] = args {
                    self.check(n, &Ty::Str);
                    value(self, v);
                }
                true
            }
            ("DebugTuple", "field") | ("DebugList" | "DebugSet", "entry") => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let [v] = args {
                    value(self, v);
                }
                true
            }
            ("DebugMap", "entry") => {
                self.arg_count(m.syntax(), "method", 2, args.len());
                for a in args {
                    value(self, a);
                }
                true
            }
            ("DebugMap", "key" | "value") => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let [v] = args {
                    value(self, v);
                }
                true
            }
            ("DebugList" | "DebugSet" | "DebugMap", "entries") => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let [a] = args {
                    let t = self.infer(a, None);
                    match self.iter_elem(&t) {
                        Some(e) => match (kind, self.shallow(&e)) {
                            ("DebugMap", Ty::Tuple(kv)) if kv.len() == 2 => {
                                self.check_debug_value(a.syntax(), &kv[0]);
                                self.check_debug_value(a.syntax(), &kv[1]);
                            }
                            ("DebugMap", Ty::Unknown) => {}
                            ("DebugMap", other) => {
                                let msg = format!(
                                    "`DebugMap::entries` needs an iterator of `(key, value)` pairs, found items of type `{}`",
                                    self.describe(&other)
                                );
                                self.error(a.syntax(), msg);
                            }
                            _ => self.check_debug_value(a.syntax(), &e),
                        },
                        None => {
                            let msg = format!("`{}` is not an iterator", self.describe(&t));
                            self.error(a.syntax(), msg);
                        }
                    }
                }
                true
            }
            _ => false,
        };
        if !ok {
            for a in args {
                self.infer(a, None);
            }
            let msg = format!(
                "no method named `{method}` found for struct `{kind}` in the current scope"
            );
            self.error(m.syntax(), msg);
            return Ty::Unknown;
        }
        builder
    }

    /// `flat_map` / `flatten` of fixed-size arrays: their length, for `size_hint` (`flat_sizes`).
    fn note_flat_size(&mut self, m: &ast::MethodCallExpr) {
        if let Some(n) = self.flat_fixed_len(m) {
            let r = self.range(m.syntax());
            self.flat_sizes.insert(r, n);
        }
    }

    /// The element type of something a `for` loop / `zip` / `extend` / `flat_map` accepts.
    pub(super) fn iter_elem(&self, t: &Ty) -> Option<Ty> {
        match self.shallow(t) {
            Ty::Adt(n, targs) if self.adts.iter_items.contains_key(&n) => {
                let map = self.adt_subst(&n, &targs);
                Some(super::generic::subst(&self.adts.iter_items[&n], &map))
            }
            Ty::Coll(_, view) => self.iter_elem(&view),
            Ty::Vec(e) | Ty::Set(e) | Ty::Option(e) | Ty::Result(e, _) => Some(*e),
            Ty::Iter { elem, .. } | Ty::IntoIter(elem) | Ty::Range(elem, _) => Some(*elem),
            Ty::Map(k, v) => Some(Ty::Tuple(vec![*k, *v])),
            Ty::Unknown => Some(Ty::Unknown),
            // (An `L: IntoIterator` kept a parameter, or `where &'a I: IntoIterator`.)
            Ty::Param(n) if self.param_has(&n, "IntoIterator") => {
                let key = format!("{n}::Item");
                Some(self.generics.get(&key).cloned().unwrap_or(Ty::Param(key)))
            }
            _ => None,
        }
    }

    /// Reports a missing `Ord` (floats anywhere in the type) for sorting and min/max.
    pub(super) fn require_ord(&mut self, node: &SyntaxNode, t: &Ty, what: &str) {
        let z = self.zonk(t);
        if z.contains_float() || self.var_kind(t) == Some(VarKind::Float) {
            let msg = format!(
                "the trait bound `{}: Ord` is not satisfied (floats aren't totally ordered; use `{what}_by(|a, b| a.partial_cmp(b).unwrap())`)",
                self.describe(t)
            );
            self.error(node, msg);
        }
    }

    pub(super) fn turbofish(&mut self, m: &ast::MethodCallExpr) -> Option<Ty> {
        use ra_ap_syntax::ast::HasGenericArgs;
        match m.generic_arg_list()?.generic_args().next()? {
            ast::GenericArg::TypeArg(ta) => ta.ty().map(|t| self.lower_type(&t)),
            _ => None,
        }
    }

    /// Whether `collect` can build `target` from elements of `elem`. `None` means the target isn't
    /// known yet.
    fn collect_into(&mut self, target: &Ty, elem: &Ty, node: &SyntaxNode) -> Option<bool> {
        Some(match self.shallow(target) {
            Ty::Vec(x) | Ty::Set(x) => self.unify(&x, elem),
            Ty::Map(k, v) => self.unify(&Ty::Tuple(vec![*k, *v]), elem),
            Ty::Coll(_, view) => return self.collect_into(&view, elem, node),
            // `Result<C, E>` from `Result<T, E>` items, collecting the `T`s into `C`.
            Ty::Result(inner, err) => {
                let item = self.fresh(VarKind::General);
                if !self.unify(elem, &Ty::Result(Box::new(item.clone()), err)) {
                    return Some(false);
                }
                return self.collect_into(&inner, &item, node);
            }
            Ty::Option(inner) => {
                let item = self.fresh(VarKind::General);
                if !self.unify(elem, &Ty::Option(Box::new(item.clone()))) {
                    return Some(false);
                }
                return self.collect_into(&inner, &item, node);
            }
            Ty::Str => matches!(
                self.shallow(elem),
                Ty::Char | Ty::Str | Ty::Unknown | Ty::Var(_)
            ),
            // `trees.collect::<TokenStream>()` in a proc-macro crate.
            Ty::Adt(n, _) if n == "TokenStream" && self.adts.method(&n, "__push").is_some() => {
                self.tokens_like(&Ty::Vec(Box::new(elem.clone())))
            }
            // `impl FromIterator<T> for Bag`
            Ty::Adt(n, args) if self.adts.method(&n, "from_iter").is_some() => {
                // (Several `impl FromIterator<X>`: the one for these elements.)
                let key = self.pick_alt_by_item(&n, "from_iter", 0, elem, node);
                let m = self.adts.method(&n, &key).cloned().unwrap();
                let m = self.method_inst(&m, Some(&args));
                match m.params.first().map(|p| self.shallow(p)) {
                    Some(Ty::IntoIter(item)) => self.unify(&item, elem),
                    _ => true,
                }
            }
            // `C: FromIterator<T>`: by `C`'s class.
            Ty::Param(p) if self.param_has(&p, "FromIterator") => {
                self.param_class(&p, node, None);
                true
            }
            Ty::Unknown => true,
            Ty::Var(_) => return None,
            _ => false,
        })
    }

    /// Resolve `collect()` calls whose target type was only known later in the function.
    pub(super) fn resolve_collects(&mut self) {
        let saved = self.base;
        for (target, elem, node, base) in std::mem::take(&mut self.pending_collects) {
            self.base = base;
            match self.collect_into(&target, &elem, &node) {
                Some(true) => {}
                Some(false) => {
                    let msg = format!(
                        "a value of type `{}` cannot be built from an iterator over `{}`",
                        self.describe(&target),
                        self.describe(&elem)
                    );
                    self.error(&node, msg);
                }
                None => self.error(
                    &node,
                    "type annotations needed: say what to collect into, e.g. `collect::<Vec<_>>()`",
                ),
            }
        }
        self.base = saved;
    }

    // ------------------------------------------------------------ methods

    /// Methods that take closures or produce iterators. `None` when the method isn't one of them.
    pub(super) fn method_ext(
        &mut self,
        m: &ast::MethodCallExpr,
        recv: &ast::Expr,
        rt: &Ty,
        method: &str,
        args: &[ast::Expr],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let a0 = args.first();
        let a1 = args.get(1);
        let count = |c: &mut Self, n: usize| c.arg_count(m.syntax(), "method", n, args.len());
        let fresh = |c: &mut Self| c.fresh(VarKind::General);
        let iter = |elem: Ty| Ty::Iter {
            elem: Box::new(elem),
            mutable: false,
        };
        if let Some(t) = self.std_method(m, recv, rt, method, args) {
            return Some(t);
        }
        if let Some(t) = self.gaps_method(m, recv, rt, method, args) {
            return Some(t);
        }
        match self.shallow(rt) {
            Ty::Result(t, e) => return self.result_method(m, *t, *e, method, args),
            Ty::Option(inner) if matches!(method, "ok_or" | "ok_or_else") => {
                return self.option_to_result(m, *inner, method, args);
            }
            // `f.pad(s)`; `__pad_whole` pads without cutting to the precision (std's
            // `Duration` in the `std::time` prelude).
            Ty::Formatter if matches!(method, "write_str" | "pad" | "__pad_whole") => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &Ty::Str);
                }
                return Some(Ty::Result(
                    Box::new(Ty::Unit),
                    Box::new(Ty::Extern("fmt::Error".into())),
                ));
            }
            Ty::Formatter if method == "write_char" => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &Ty::Char);
                }
                return Some(Ty::Result(
                    Box::new(Ty::Unit),
                    Box::new(Ty::Extern("fmt::Error".into())),
                ));
            }
            // `f.debug_struct("P")`, `f.debug_list()`, ..: a builder writing `P { x: 1 }`.
            Ty::Formatter
                if matches!(
                    method,
                    "debug_struct" | "debug_tuple" | "debug_list" | "debug_set" | "debug_map"
                ) =>
            {
                let named = matches!(method, "debug_struct" | "debug_tuple");
                self.arg_count(m.syntax(), "method", usize::from(named), args.len());
                if named && let Some(a) = args.first() {
                    self.check(a, &Ty::Str);
                }
                let kind = match method {
                    "debug_struct" => "DebugStruct",
                    "debug_tuple" => "DebugTuple",
                    "debug_list" => "DebugList",
                    "debug_set" => "DebugSet",
                    _ => "DebugMap",
                };
                return Some(Ty::FmtBuilder(kind.into()));
            }
            Ty::FmtBuilder(kind) => return Some(self.fmt_builder_method(m, &kind, method, args)),
            // The spec the value is formatted with (`{:>8.2}`).
            Ty::Formatter
                if matches!(
                    method,
                    "width"
                        | "precision"
                        | "fill"
                        | "sign_plus"
                        | "sign_minus"
                        | "alternate"
                        | "sign_aware_zero_pad"
                        | "align"
                ) =>
            {
                self.arg_count(m.syntax(), "method", 0, args.len());
                return Some(match method {
                    "align" => Ty::Option(Box::new(Ty::Adt("FmtAlignment".into(), vec![]))),
                    "width" | "precision" => {
                        Ty::Option(Box::new(Ty::Int(crate::ty::IntKind::Usize)))
                    }
                    "fill" => Ty::Char,
                    _ => Ty::Bool,
                });
            }
            Ty::Str if method == "parse" => {
                let target = self.turbofish(m);
                return Some(self.parse_method(m, target, expected));
            }
            _ => {}
        }
        Some(match (self.shallow(rt), method) {
            // ---- iterator sources
            (Ty::Str, "chars") => {
                count(self, 0);
                iter(Ty::Char)
            }
            (Ty::Str, "split") => {
                count(self, 1);
                self.str_pattern(a0);
                iter(Ty::Str)
            }
            (Ty::Str, "split_whitespace" | "lines") => {
                count(self, 0);
                iter(Ty::Str)
            }
            // `s.split_at(mid)`: both halves, by byte offset.
            (Ty::Str, "split_at") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                Ty::Tuple(vec![Ty::Str, Ty::Str])
            }
            (Ty::Vec(e), "windows" | "chunks" | "chunks_exact") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                iter(Ty::Vec(e))
            }

            // ---- Vec methods taking closures
            (Ty::Vec(e), "sort_by" | "sort_unstable_by") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![(*e).clone(), *e], Ty::Ordering);
                Ty::Unit
            }
            (Ty::Vec(e), "sort_by_key" | "sort_unstable_by_key" | "sort_by_cached_key") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                let k = fresh(self);
                self.closure_arg(a0, vec![*e], k.clone());
                self.require_ord(m.syntax(), &k, "sort");
                Ty::Unit
            }
            (Ty::Vec(e), "retain") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![*e], Ty::Bool);
                Ty::Unit
            }
            (Ty::Vec(_), "dedup") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 0);
                Ty::Unit
            }
            (Ty::Vec(e), "dedup_by_key") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                let k = fresh(self);
                self.closure_arg(a0, vec![*e], k);
                Ty::Unit
            }
            (Ty::Vec(e) | Ty::Set(e), "extend") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.extend_arg(a0, &e);
                Ty::Unit
            }

            // ---- HashSet / HashMap
            (Ty::Set(e), "retain") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![*e], Ty::Bool);
                Ty::Unit
            }
            (Ty::Set(e), "union" | "intersection" | "difference" | "symmetric_difference") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Set(e.clone()));
                }
                iter(*e)
            }
            (Ty::Map(k, v), "retain") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![*k, *v], Ty::Bool);
                Ty::Unit
            }
            (Ty::Map(k, v), "extend") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.extend_arg(a0, &Ty::Tuple(vec![*k, *v]));
                Ty::Unit
            }
            (Ty::Entry(k, v), "and_modify") => {
                count(self, 1);
                self.closure_arg(a0, vec![(*v).clone()], Ty::Unit);
                Ty::Entry(k, v)
            }
            (Ty::Entry(_, v), "or_insert_with")
                if matches!(a0, Some(ast::Expr::ClosureExpr(_))) =>
            {
                count(self, 1);
                self.closure_arg(a0, vec![], (*v).clone());
                *v
            }
            (Ty::Entry(k, v), "or_insert_with_key") => {
                count(self, 1);
                self.closure_arg(a0, vec![*k], (*v).clone());
                *v
            }

            // ---- Option methods taking closures
            // `opt.get_or_insert_with(f)`: a `&mut T` into the option.
            (Ty::Option(t), "get_or_insert_with")
                if matches!(a0, Some(ast::Expr::ClosureExpr(_))) =>
            {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![], *t)
            }
            (Ty::Option(t), m2) if is_option_closure_method(m2) => {
                let t = *t;
                let opt = |x: Ty| Ty::Option(Box::new(x));
                // `o.map(|n| *n += 1)` / `.filter(|n| **n > 0)` on an `Option<&mut i32>` value:
                // the closure's parameter binds the slot.
                let slot_recv = self.option_slot_shape(recv).is_some();
                if slot_recv
                    && matches!(
                        m2,
                        "map" | "and_then" | "filter" | "is_some_and" | "is_none_or" | "inspect"
                    )
                {
                    self.closure_slots = vec![(0, super::slots::SlotShape::Slot)];
                }
                match m2 {
                    "map" => {
                        count(self, 1);
                        let r = fresh(self);
                        opt(self.closure_arg(a0, vec![t], r))
                    }
                    "and_then" => {
                        count(self, 1);
                        let r = fresh(self);
                        self.closure_arg(a0, vec![t], opt(r.clone()));
                        opt(r)
                    }
                    "filter" => {
                        count(self, 1);
                        self.closure_arg(a0, vec![t.clone()], Ty::Bool);
                        opt(t)
                    }
                    "unwrap_or_else" => {
                        count(self, 1);
                        let r = self.closure_arg(a0, vec![], t);
                        // `*m.get_mut(k).unwrap_or_else(|| &mut spare) += 1`: the closure's
                        // default is a slot too (over a local, or holding the value).
                        if slot_recv
                            && let Some(ast::Expr::ClosureExpr(cl)) = a0.map(super::strip_parens)
                            && let Some(body) = cl.body()
                        {
                            let tail = match super::strip_parens(&body) {
                                ast::Expr::BlockExpr(b) => b.stmt_list().and_then(|l| l.tail_expr()),
                                other => Some(other),
                            };
                            if let Some(tail) = tail
                                && !self.keep_slot(&tail)
                            {
                                let tr = self.range(tail.syntax());
                                self.slot_wraps.insert(tr, false);
                            }
                            // (Of a local holding `m.get_mut(k)` or a parameter, which codegen
                            // doesn't see as a slot call: the result is the slot.)
                            if self.option_slot_shape(recv) == Some(super::slots::SlotShape::Slot)
                                && !matches!(super::strip_parens(recv), ast::Expr::MethodCallExpr(x)
                                if self.slot_calls.contains(&self.range(x.syntax())))
                            {
                                let mr = self.range(m.syntax());
                                self.slot_values.insert(mr);
                            }
                        }
                        r
                    }
                    "map_or" => {
                        count(self, 2);
                        let r = a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown);
                        if slot_recv {
                            self.closure_slots = vec![(0, super::slots::SlotShape::Slot)];
                        }
                        self.closure_arg(a1, vec![t], r)
                    }
                    "map_or_else" => {
                        count(self, 2);
                        let r = fresh(self);
                        self.closure_arg(a0, vec![], r.clone());
                        if slot_recv {
                            self.closure_slots = vec![(0, super::slots::SlotShape::Slot)];
                        }
                        self.closure_arg(a1, vec![t], r)
                    }
                    "is_some_and" | "is_none_or" => {
                        count(self, 1);
                        self.closure_arg(a0, vec![t], Ty::Bool)
                    }
                    "or" => {
                        count(self, 1);
                        if let Some(a) = a0 {
                            self.check(a, &opt(t.clone()));
                        }
                        opt(t)
                    }
                    "or_else" => {
                        count(self, 1);
                        self.closure_arg(a0, vec![], opt(t))
                    }
                    "zip" => {
                        count(self, 1);
                        let u = fresh(self);
                        if let Some(a) = a0 {
                            self.check(a, &opt(u.clone()));
                        }
                        opt(Ty::Tuple(vec![t, u]))
                    }
                    "inspect" => {
                        count(self, 1);
                        self.closure_arg(a0, vec![t.clone()], Ty::Unit);
                        opt(t)
                    }
                    _ => unreachable!(),
                }
            }

            // ---- bool
            (Ty::Bool, "then") => {
                count(self, 1);
                let r = fresh(self);
                Ty::Option(Box::new(self.closure_arg(a0, vec![], r)))
            }
            (Ty::Bool, "then_some") => {
                count(self, 1);
                let r = a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown);
                Ty::Option(Box::new(r))
            }

            // ---- char
            (Ty::Char, m2) if char_predicate(m2).is_some() => {
                count(self, 0);
                Ty::Bool
            }
            // `b.is_ascii_digit()` on a byte.
            (Ty::Int(crate::ty::IntKind::U8), m2)
                if m2.starts_with("is_ascii") && char_predicate(m2).is_some() =>
            {
                count(self, 0);
                Ty::Bool
            }
            (Ty::Int(crate::ty::IntKind::U8), "to_ascii_lowercase" | "to_ascii_uppercase") => {
                count(self, 0);
                Ty::Int(crate::ty::IntKind::U8)
            }
            (Ty::Char, "to_ascii_uppercase" | "to_ascii_lowercase") => {
                count(self, 0);
                Ty::Char
            }
            // An iterator of chars (`'ß'.to_uppercase()` is "SS").
            (Ty::Char, "to_uppercase" | "to_lowercase") => {
                count(self, 0);
                iter(Ty::Char)
            }
            (Ty::Char, "to_digit" | "is_digit") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Int(crate::ty::IntKind::U32));
                }
                if method == "is_digit" {
                    Ty::Bool
                } else {
                    Ty::Option(Box::new(Ty::Int(crate::ty::IntKind::U32)))
                }
            }

            // ---- comparisons
            (t, "cmp") if !matches!(t, Ty::Float { .. } | Ty::Iter { .. } | Ty::Closure { .. }) => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &t);
                }
                self.require_ord(m.syntax(), &t, "max");
                Ty::Ordering
            }
            (t, "partial_cmp") if !matches!(t, Ty::Iter { .. } | Ty::Closure { .. }) => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &t);
                }
                Ty::Option(Box::new(Ty::Ordering))
            }
            // `PartialEq` / `PartialOrd`'s methods (`a.eq(&b)` on a `String` or `Rc<String>`).
            (t, "eq" | "ne" | "lt" | "le" | "gt" | "ge")
                if !matches!(t, Ty::Iter { .. } | Ty::Closure { .. }) =>
            {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &t);
                }
                Ty::Bool
            }
            (Ty::Ordering, m2) => match m2 {
                "reverse" => {
                    count(self, 0);
                    Ty::Ordering
                }
                "then" => {
                    count(self, 1);
                    if let Some(a) = a0 {
                        self.check(a, &Ty::Ordering);
                    }
                    Ty::Ordering
                }
                "then_with" => {
                    count(self, 1);
                    self.closure_arg(a0, vec![], Ty::Ordering)
                }
                "is_lt" | "is_le" | "is_gt" | "is_ge" | "is_eq" | "is_ne" => {
                    count(self, 0);
                    Ty::Bool
                }
                _ => return None,
            },

            // ---- iterators
            (Ty::Iter { elem, mutable }, m2) => {
                // (These advance the iterator, or may: `let mut it`.)
                if matches!(
                    m2,
                    "peek" | "peek_mut" | "next_if" | "next_if_eq" | "next_back" | "nth_back"
                        | "by_ref"
                ) {
                    self.check_mutable(recv, super::Mutation::Borrow);
                }
                if m2 == "next" {
                    // Advancing an iterator held in a variable needs `let mut`.
                    self.check_mutable(recv, super::Mutation::Borrow);
                    self.arg_count(m.syntax(), "method", 0, args.len());
                    return Some(Ty::Option(elem));
                }
                return self.iter_method(m, m2, *elem, mutable, args, expected);
            }
            _ => return None,
        })
    }

    /// `v.extend(iter)`: anything iterable whose elements match.
    pub(super) fn extend_arg(&mut self, arg: Option<&ast::Expr>, elem: &Ty) {
        let Some(a) = arg else { return };
        let t = self.infer(a, None);
        self.extend_arg_ty(a, &t, elem);
    }

    /// `extend_arg` with the argument's type `t` already inferred.
    fn extend_arg_ty(&mut self, a: &ast::Expr, t: &Ty, elem: &Ty) {
        let t = t.clone();
        match self.iter_elem(&t) {
            Some(e) => {
                if !self.unify(&e, elem) {
                    let msg = format!(
                        "mismatched types: expected items of type `{}`, found `{}`",
                        self.describe(elem),
                        self.describe(&e)
                    );
                    self.error(a.syntax(), msg);
                }
            }
            None => {
                let msg = format!("`{}` is not an iterator", self.describe(&t));
                self.error(a.syntax(), msg);
            }
        }
    }

    /// rustc's E0631 for an iterator closure whose written parameter type has the wrong number of
    /// `&`s: `(1..5).is_sorted_by_key(|x: &i32| -x)` (the key closure takes the item by value),
    /// `(1..5).filter(|x: i32| ..)` (it takes `&Self::Item`). The types here erase references,
    /// so this goes by syntax, and speaks only when it's certain: the item is a value when the
    /// iterator is a range or `chars()` / `bytes()` / `char_indices()` / `enumerate()` / `zip()`
    /// through adapters that keep the items; otherwise only a missing `&` before a type that
    /// can't be a reference is an error.
    fn check_closure_ref_depth(&mut self, m: &ast::MethodCallExpr, method: &str, args: &[ast::Expr]) {
        // The closure argument, and how many `&`s the method adds before each of its parameters
        // (`None`: not an item, as `fold`'s accumulator).
        let (at, wraps): (usize, &[Option<usize>]) = match method {
            "map" | "for_each" | "flat_map" | "filter_map" | "map_while" | "any" | "all"
            | "find_map" | "position" | "rposition" | "try_for_each" | "is_sorted_by_key" => {
                (0, &[Some(0)])
            }
            "filter" | "find" | "take_while" | "skip_while" | "inspect" | "partition"
            | "max_by_key" | "min_by_key" => (0, &[Some(1)]),
            "max_by" | "min_by" | "is_sorted_by" => (0, &[Some(1), Some(1)]),
            "reduce" => (0, &[Some(0), Some(0)]),
            "fold" | "try_fold" => (1, &[None, Some(0)]),
            _ => return,
        };
        let Some(ast::Expr::ClosureExpr(c)) = args.get(at).map(super::strip_parens) else {
            return;
        };
        let params: Vec<ast::Param> = c.param_list().map(|l| l.params().collect()).unwrap_or_default();
        if params.len() != wraps.len() {
            return;
        }
        let owned = m.receiver().is_some_and(|r| owned_items(&r));
        for (p, w) in params.iter().zip(wraps) {
            let (Some(w), Some(t)) = (w, p.ty()) else { continue };
            let Some((depth, plain)) = self.written_ref_depth(&t) else { continue };
            // (`plain`: the type under the `&`s can't itself be a reference.)
            let wrong = if owned { depth > *w || (plain && depth < *w) } else { plain && depth < *w };
            if !wrong {
                continue;
            }
            let item = if owned { "Self::Item" } else { "_" };
            let want = format!("{}{item}", "&".repeat(*w));
            let msg = format!(
                "type mismatch in closure arguments: `{method}` passes `{want}`, but this parameter is \
                 `{}`",
                t.syntax().text()
            );
            self.error(t.syntax(), msg);
            return;
        }
    }

    /// The `&`s written before a closure parameter's type, and whether what's under them is
    /// certainly not a reference (a primitive, `String`, a tuple, an array, `Vec` / `Option`,
    /// a struct or enum of this file; not an alias or a type parameter). `None` for `_`.
    fn written_ref_depth(&self, t: &ast::Type) -> Option<(usize, bool)> {
        let mut depth = 0;
        let mut t = t.clone();
        loop {
            t = match t {
                ast::Type::RefType(r) => {
                    depth += 1;
                    r.ty()?
                }
                ast::Type::ParenType(p) => p.ty()?,
                _ => break,
            };
        }
        let plain = match &t {
            ast::Type::InferType(_) => return None,
            ast::Type::TupleType(_) | ast::Type::ArrayType(_) => true,
            ast::Type::PathType(p) => p
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|n| {
                    let n = n.text().to_string();
                    matches!(
                        n.as_str(),
                        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32"
                            | "u64" | "u128" | "usize" | "f32" | "f64" | "bool" | "char"
                            | "String" | "Vec" | "Option"
                    ) || self.adts.defs.contains_key(&n)
                }),
            _ => false,
        };
        Some((depth, plain))
    }

    fn iter_method(
        &mut self,
        m: &ast::MethodCallExpr,
        method: &str,
        e: Ty,
        mutable: bool,
        args: &[ast::Expr],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let a0 = args.first();
        self.check_closure_ref_depth(m, method, args);
        let count = |c: &mut Self, n: usize| c.arg_count(m.syntax(), "method", n, args.len());
        let fresh = |c: &mut Self| c.fresh(VarKind::General);
        let iter = |elem: Ty| Ty::Iter {
            elem: Box::new(elem),
            mutable: false,
        };
        // `v.iter_mut().for_each(bump)` with `fn bump(x: &mut i32)`: each element as a cell.
        if method == "for_each"
            && mutable
            && let Some(ast::Expr::PathExpr(p)) = a0.map(super::strip_parens)
            && let Some(n) = p.path().and_then(|p| p.as_single_name_ref())
            && self
                .fns
                .get(n.text().to_string().as_str())
                .is_some_and(|s| s.cell_params.first() == Some(&true))
        {
            let r = self.range(p.syntax());
            self.fn_cell_args.insert(r);
        }
        let opt = |x: Ty| Ty::Option(Box::new(x));
        // Adapters that hand on the same items keep an `iter_mut()` mutable.
        let keep = |elem: Ty| Ty::Iter {
            elem: Box::new(elem),
            mutable,
        };
        // `iter_mut()` over JS objects (structs, tuples, ..) yields the objects themselves, so
        // writes through any adapter reach them; over numbers and strings they'd be copies.
        let objects = {
            let z = self.zonk(&e);
            !self.prim(&z) && z != Ty::Unknown
        };
        // (`for (x, y) in v.iter_mut().zip(..)` loops by index, so writes reach `v`.)
        let for_zip = method == "zip"
            && m.syntax()
                .parent()
                .and_then(ast::ForExpr::cast)
                .and_then(|f| f.iterable())
                .is_some_and(|it| it.syntax() == m.syntax());
        // Slots (see `typeck_slots.rs`) pass through adapters that don't look at the items.
        let recv_shape = m.receiver().and_then(|r| self.iter_slot_shape(&r));
        // Adapters with closures: the parameter that gets an item binds a slot.
        let closure_params: &[usize] = match method {
            "filter" | "find" | "position" | "any" | "all" | "map" | "filter_map" | "inspect"
            | "skip_while" | "take_while" | "max_by_key" | "min_by_key" | "for_each"
            | "try_for_each" | "find_map" | "partition" => &[0],
            "fold" | "try_fold" | "try_rfold" => &[1],
            "max_by" | "min_by" => &[0, 1],
            _ => &[],
        };
        if let Some(shape) = &recv_shape
            && !closure_params.is_empty()
        {
            self.closure_slots = closure_params.iter().map(|i| (*i, shape.clone())).collect();
        }
        let slots = recv_shape.is_some()
            && (!closure_params.is_empty()
                || matches!(
                    method,
                    "skip"
                        | "take"
                        | "rev"
                        | "step_by"
                        | "peekable"
                        | "by_ref"
                        | "fuse"
                        | "zip"
                        | "collect"
                        | "partition"
                        | "count"
                        | "nth"
                        | "nth_back"
                        | "last"
                        | "next_back"
                        | "max"
                        | "min"
                        | "set_from"
                        | "into_slice"
                ));
        // (Items of a type defined elsewhere, or whose type failed: an error says so already.)
        let unknown_after_errors =
            self.zonk(&e) == Ty::Unknown && self.diags.iter().any(|d| d.severity == "error");
        if mutable
            && !objects
            && !matches!(method, "for_each" | "enumerate")
            && !for_zip
            && !slots
            && !unknown_after_errors
        {
            self.error(
                m.syntax(),
                format!("`iter_mut()` followed by `.{method}()` isn't supported yet over numbers, strings or bools (only `.for_each(..)` and adapters without closures: `next`, `enumerate`, `zip`, `skip`, `rev`, `collect`, ..); use a `for` loop"),
            );
            for a in args {
                self.infer(a, None);
            }
            return Some(Ty::Unknown);
        }
        let usize_arg = |c: &mut Self| {
            count(c, 1);
            if let Some(a) = a0 {
                c.check(a, &USIZE);
            }
        };
        Some(match method {
            "map" => {
                count(self, 1);
                let r = fresh(self);
                iter(self.closure_arg(a0, vec![e], r))
            }
            "filter" | "take_while" | "skip_while" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Bool);
                keep(e)
            }
            "filter_map" => {
                count(self, 1);
                let r = fresh(self);
                self.closure_arg(a0, vec![e], opt(r.clone()));
                iter(r)
            }
            "flat_map" => {
                count(self, 1);
                self.note_flat_size(m);
                let r = fresh(self);
                let produced = self.closure_arg(a0, vec![e], r);
                match self.iter_elem(&produced) {
                    Some(x) => iter(x),
                    None => {
                        let msg = format!(
                            "`flat_map` needs a closure returning something iterable, found `{}`",
                            self.describe(&produced)
                        );
                        self.error(m.syntax(), msg);
                        iter(Ty::Unknown)
                    }
                }
            }
            "flatten" => {
                count(self, 0);
                self.note_flat_size(m);
                // (`Result`s: their `Ok` values.)
                let ok = match self.shallow(&e) {
                    Ty::Result(ok, _) => Some(*ok),
                    _ => self.iter_elem(&e),
                };
                match ok {
                    Some(x) => iter(x),
                    None => {
                        let msg = format!(
                            "`flatten` needs items that are iterable, found `{}`",
                            self.describe(&e)
                        );
                        self.error(m.syntax(), msg);
                        iter(Ty::Unknown)
                    }
                }
            }
            "inspect" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Unit);
                iter(e)
            }
            "enumerate" => {
                count(self, 0);
                Ty::Iter {
                    elem: Box::new(Ty::Tuple(vec![USIZE, e])),
                    mutable,
                }
            }
            "zip" => {
                count(self, 1);
                let other = a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown);
                let u = self.iter_elem(&other).unwrap_or_else(|| {
                    let msg = format!("`{}` is not an iterator", self.describe(&other));
                    self.error(m.syntax(), msg);
                    Ty::Unknown
                });
                keep(Ty::Tuple(vec![e, u]))
            }
            "chain" => {
                count(self, 1);
                self.extend_arg(a0, &e);
                keep(e)
            }
            // `peekable()` is the same iterator: `peek` works on any (it buffers one item).
            "rev" | "cycle" | "peekable" | "fuse" | "by_ref" | "into_iter" => {
                count(self, 0);
                keep(e)
            }
            "peek" | "next_back" => {
                count(self, 0);
                opt(e)
            }
            // A slot over the buffered item for numbers, strings and bools, where one can stand
            // in (`if let Some(p) = it.peek_mut()`, `*it.peek_mut().unwrap() += 1`).
            "peek_mut" => {
                count(self, 0);
                let resolved = self.zonk(&e);
                if self.prim(&resolved) && super::slot_position(m) {
                    let r = self.range(m.syntax());
                    self.slot_calls.insert(r);
                    if let Some(n) = super::slot_let_binding(m) {
                        let r = self.range(n.syntax());
                        self.slot_bindings.insert(r);
                    }
                } else if self.prim(&resolved) && !super::only_tested(m) {
                    let msg = format!(
                        "`Peekable::peek_mut` over `{}` items isn't supported here (the item would be copied, so changes wouldn't stick); use it in `if let Some(x) = ..` / `match`, or as `*it.peek_mut().unwrap()`",
                        self.describe(&e)
                    );
                    self.error(m.syntax(), msg);
                }
                opt(e)
            }
            "nth_back" => {
                usize_arg(self);
                opt(e)
            }
            "next_if" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Bool);
                opt(e)
            }
            "next_if_eq" => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &e);
                }
                opt(e)
            }
            // `ExactSizeIterator::len`: what's left.
            "len" => {
                count(self, 0);
                USIZE
            }
            // `slice::Iter::as_slice` / `vec::IntoIter::as_slice`: the items not yet taken.
            "as_slice" => {
                count(self, 0);
                Ty::Vec(Box::new(e))
            }
            // `slice::IterMut::into_slice`: the items not yet taken, as a `&mut [T]` (a view).
            "into_slice" if mutable => {
                count(self, 0);
                Ty::Vec(Box::new(e))
            }
            // (Exact here: what's left is counted.)
            "size_hint" => {
                count(self, 0);
                Ty::Tuple(vec![USIZE, Ty::Option(Box::new(USIZE))])
            }
            "rfind" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Bool);
                opt(e)
            }
            "rfold" => {
                count(self, 2);
                let acc = args
                    .first()
                    .map(|a| self.infer(a, expected))
                    .unwrap_or(Ty::Unknown);
                self.closure_arg(args.get(1), vec![acc.clone(), e], acc)
            }
            // `try_fold(init, |acc, x| ..)` / `try_for_each(|x| ..)`: the closure returns a
            // `Result` or `Option`; the first `Err` / `None` ends it.
            "try_fold" | "try_rfold" | "try_for_each" => {
                let fold = method != "try_for_each";
                count(self, if fold { 2 } else { 1 });
                let (acc, params, f) = if fold {
                    let acc = args
                        .first()
                        .map(|a| self.infer(a, None))
                        .unwrap_or(Ty::Unknown);
                    (acc.clone(), vec![acc, e], args.get(1))
                } else {
                    (Ty::Unit, vec![e], a0)
                };
                let r = fresh(self);
                let r = self.closure_arg(f, params, r);
                let ok = match self.shallow(&r) {
                    Ty::Result(t, _) | Ty::Option(t) => self.unify(&t, &acc),
                    Ty::Unknown => true,
                    // (Not known yet: a closure calling something unchecked.)
                    Ty::Var(_) => self.var_kind(&r) == Some(VarKind::General),
                    _ => false,
                };
                if !ok {
                    let msg = format!(
                        "`{method}` needs a closure returning `Result<{0}, E>` or `Option<{0}>`, found `{1}`",
                        self.describe(&acc),
                        self.describe(&r)
                    );
                    self.error(m.syntax(), msg);
                }
                r
            }
            // Comparing what two iterators yield.
            "eq" | "ne" | "lt" | "le" | "gt" | "ge" | "cmp" | "partial_cmp" => {
                count(self, 1);
                // (`a.into_iter().eq(b)` with `I::Item: PartialEq<J::Item>`.)
                let tr = if matches!(method, "eq" | "ne") {
                    "PartialEq"
                } else {
                    "PartialOrd"
                };
                if let Some(a) = a0 {
                    let t = self.infer(a, None);
                    let bounded = method != "cmp"
                        && self.iter_elem(&t).is_some_and(|o| {
                            self.cmp_bound_fits(&e, &o, tr)
                        });
                    if !bounded {
                        self.extend_arg_ty(a, &t, &e);
                    }
                }
                match method {
                    "cmp" => {
                        self.require_ord(m.syntax(), &e, "sort");
                        Ty::Ordering
                    }
                    "partial_cmp" => opt(Ty::Ordering),
                    _ => Ty::Bool,
                }
            }
            "is_sorted" => {
                count(self, 0);
                Ty::Bool
            }
            "is_sorted_by_key" => {
                count(self, 1);
                let k = fresh(self);
                self.closure_arg(a0, vec![e], k);
                Ty::Bool
            }
            "is_sorted_by" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone(), e], Ty::Bool);
                Ty::Bool
            }
            "cloned" | "copied" => {
                count(self, 0);
                iter(e)
            }
            "take" | "skip" | "step_by" => {
                usize_arg(self);
                keep(e)
            }
            "count" => {
                count(self, 0);
                USIZE
            }
            // `v.chunks_exact(n).remainder()`: the leftover elements.
            "remainder" | "into_remainder" if matches!(self.shallow(&e), Ty::Vec(_)) => {
                count(self, 0);
                e
            }
            // `chars.as_str()` (the rest), `c.to_uppercase().to_string()`.
            "as_str" | "to_string" if self.shallow(&e) == Ty::Char => {
                count(self, 0);
                Ty::Str
            }
            "last" => {
                count(self, 0);
                opt(e)
            }
            "nth" => {
                usize_arg(self);
                opt(e)
            }
            "sum" | "product" => {
                count(self, 0);
                let target = self
                    .turbofish(m)
                    .or_else(|| expected.cloned())
                    .unwrap_or_else(|| e.clone());
                // `impl<A> Sum<A> for Size where Size: Add<A, Output = Size>`: your impl takes
                // items of any type its `where` allows (its `sum` folds them).
                let any_items = matches!(self.zonk(&target), Ty::Adt(n, _)
                    if self.adts.method(&n, method).is_some_and(|m| !m.trait_params.is_empty()));
                if !any_items && !self.unify(&target, &e) {
                    let msg = format!(
                        "`{}` can't be the {method} of `{}` items",
                        self.describe(&target),
                        self.describe(&e)
                    );
                    self.error(m.syntax(), msg);
                }
                let z = self.zonk(&target);
                // `T: Sum` / `T: Product`: by `T`'s class.
                if let Ty::Param(p) = &z {
                    let b = if method == "sum" { "Sum" } else { "Product" };
                    if self.param_has(p, b) {
                        let p = p.clone();
                        self.param_class(&p, m.syntax(), None);
                        return Some(target);
                    }
                }
                let own = matches!(&z, Ty::Adt(n, _) if self.adts.method(n, method).is_some());
                if !(own || z.is_numeric() || z == Ty::Unknown || self.var_kind(&target).is_some())
                {
                    let msg = format!("`{}` can't be summed or multiplied", self.describe(&target));
                    self.error(m.syntax(), msg);
                }
                target
            }
            "min" | "max" => {
                count(self, 0);
                self.require_ord(m.syntax(), &e, method);
                opt(e)
            }
            "min_by_key" | "max_by_key" => {
                count(self, 1);
                let k = fresh(self);
                self.closure_arg(a0, vec![e.clone()], k.clone());
                self.require_ord(m.syntax(), &k, &method[..3]);
                opt(e)
            }
            "min_by" | "max_by" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone(), e.clone()], Ty::Ordering);
                opt(e)
            }
            "any" | "all" => {
                count(self, 1);
                self.closure_arg(a0, vec![e], Ty::Bool)
            }
            "find" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Bool);
                opt(e)
            }
            "position" | "rposition" => {
                count(self, 1);
                self.closure_arg(a0, vec![e], Ty::Bool);
                opt(USIZE)
            }
            // `(Vec<T>, Vec<T>)`: the items the closure accepts, then the rest.
            // `scan(init, |state, x| ..)`: the state is a `&mut`, a cell for numbers and strings.
            "scan" => {
                count(self, 2);
                let state = a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown);
                let r = fresh(self);
                self.closure_arg(args.get(1), vec![state.clone(), e], opt(r.clone()));
                if self.cellable(&state)
                    && let Some(ast::Expr::ClosureExpr(cl)) = args.get(1)
                    && let Some(ast::Pat::IdentPat(ip)) = cl
                        .param_list()
                        .and_then(|l| l.params().next())
                        .and_then(|p| p.pat())
                    && let Some(n) = ip.name()
                {
                    let r = self.range(n.syntax());
                    self.boxed.insert(r);
                }
                iter(r)
            }
            "map_while" => {
                count(self, 1);
                let r = fresh(self);
                self.closure_arg(a0, vec![e], opt(r.clone()));
                iter(r)
            }
            "unzip" => {
                count(self, 0);
                let (x, y) = (fresh(self), fresh(self));
                let pair = Ty::Tuple(vec![x.clone(), y.clone()]);
                if !self.unify(&e, &pair) {
                    let msg = format!(
                        "`unzip` needs an iterator of pairs, found items of type `{}`",
                        self.describe(&e)
                    );
                    self.error(m.syntax(), msg);
                }
                Ty::Tuple(vec![Ty::Vec(Box::new(x)), Ty::Vec(Box::new(y))])
            }
            "partition" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone()], Ty::Bool);
                Ty::Tuple(vec![Ty::Vec(Box::new(e.clone())), Ty::Vec(Box::new(e))])
            }
            "find_map" => {
                count(self, 1);
                let r = fresh(self);
                self.closure_arg(a0, vec![e], opt(r.clone()));
                opt(r)
            }
            "fold" => {
                count(self, 2);
                let acc = args
                    .first()
                    .map(|a| self.infer(a, expected))
                    .unwrap_or(Ty::Unknown);
                self.closure_arg(args.get(1), vec![acc.clone(), e], acc)
            }
            "reduce" => {
                count(self, 1);
                self.closure_arg(a0, vec![e.clone(), e.clone()], e.clone());
                opt(e)
            }
            "for_each" => {
                count(self, 1);
                self.closure_arg(a0, vec![e], Ty::Unit);
                Ty::Unit
            }
            "collect" => {
                count(self, 0);
                let target = match self.turbofish(m) {
                    Some(t) => t,
                    None => match expected.map(|x| self.shallow(x)) {
                        Some(
                            t @ (Ty::Vec(_)
                            | Ty::Set(_)
                            | Ty::Map(..)
                            | Ty::Str
                            | Ty::Result(..)
                            | Ty::Option(_)
                            | Ty::Coll(..)),
                        ) => t,
                        Some(t @ Ty::Adt(..)) if matches!(&t, Ty::Adt(n, _) if n == "TokenStream") => {
                            t
                        }
                        Some(t @ Ty::Param(_))
                            if matches!(&t, Ty::Param(p) if self.param_has(p, "FromIterator")) =>
                        {
                            t
                        }
                        _ => fresh(self),
                    },
                };
                match self.collect_into(&target, &e, m.syntax()) {
                    Some(true) => {}
                    Some(false) => {
                        let msg = format!(
                            "a value of type `{}` cannot be built from an iterator over `{}`",
                            self.describe(&target),
                            self.describe(&e)
                        );
                        self.error(m.syntax(), msg);
                    }
                    None => self.pending_collects.push((
                        target.clone(),
                        e,
                        m.syntax().clone(),
                        self.base,
                    )),
                }
                target
            }
            _ => return None,
        })
    }
}

pub fn is_option_closure_method(m: &str) -> bool {
    matches!(
        m,
        "map"
            | "and_then"
            | "filter"
            | "unwrap_or_else"
            | "map_or"
            | "map_or_else"
            | "is_some_and"
            | "is_none_or"
            | "or"
            | "or_else"
            | "zip"
            | "inspect"
    )
}

/// `char` classification methods, as a JS regex the (one-char) string must match.
pub fn char_predicate(m: &str) -> Option<&'static str> {
    Some(match m {
        "is_alphabetic" => r"/^\p{Alphabetic}$/u",
        "is_numeric" => r"/^\p{N}$/u",
        "is_alphanumeric" => r"/^[\p{Alphabetic}\p{N}]$/u",
        "is_whitespace" => r"/^\p{White_Space}$/u",
        "is_uppercase" => r"/^\p{Uppercase}$/u",
        "is_lowercase" => r"/^\p{Lowercase}$/u",
        "is_control" => r"/^\p{Cc}$/u",
        "is_ascii" => r"/^[\0-\x7f]$/",
        "is_ascii_digit" => r"/^[0-9]$/",
        "is_ascii_hexdigit" => r"/^[0-9a-fA-F]$/",
        "is_ascii_alphabetic" => r"/^[a-zA-Z]$/",
        "is_ascii_alphanumeric" => r"/^[a-zA-Z0-9]$/",
        "is_ascii_uppercase" => r"/^[A-Z]$/",
        "is_ascii_lowercase" => r"/^[a-z]$/",
        "is_ascii_punctuation" => r"/^[!-\/:-@\[-`{-~]$/",
        "is_ascii_whitespace" => r"/^[ \t\n\f\r]$/",
        "is_ascii_graphic" => r"/^[!-~]$/",
        "is_ascii_control" => r"/^[\0-\x1f\x7f]$/",
        _ => return None,
    })
}

/// Whether an iterator expression certainly yields values, not references: a range, or
/// `chars()` / `bytes()` / `char_indices()` / `enumerate()` / `zip()` (whose tuples are values
/// whatever is inside), through adapters that hand on the same items.
fn owned_items(e: &ast::Expr) -> bool {
    match super::strip_parens(e) {
        ast::Expr::RangeExpr(_) => true,
        ast::Expr::MethodCallExpr(m) => {
            let Some(n) = m.name_ref() else { return false };
            match n.text().to_string().as_str() {
                "chars" | "bytes" | "char_indices" | "enumerate" | "zip" => true,
                "filter" | "rev" | "skip" | "take" | "step_by" | "peekable" | "skip_while"
                | "take_while" | "inspect" | "fuse" | "cycle" | "by_ref" => {
                    m.receiver().is_some_and(|r| owned_items(&r))
                }
                _ => false,
            }
        }
        _ => false,
    }
}
