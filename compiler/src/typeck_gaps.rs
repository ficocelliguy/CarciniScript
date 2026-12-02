//! Std gaps: more `Vec` / slice / `char` / integer / `str` / `OsStr` methods, `NonZero*`,
//! `Ref::map`, and `Display::fmt` / `Debug::fmt` delegation (`self.0.fmt(f)`,
//! `fmt::Display::fmt(&self.0, f)`). A child module of `typeck`.

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericArgs, HasName},
};

use super::{Checker, Mutation, USIZE, VarKind};
use crate::ty::{IntKind, Ty};

/// `fmt::Result`.
pub(super) fn fmt_result() -> Ty {
    Ty::Result(
        Box::new(Ty::Unit),
        Box::new(Ty::Extern("fmt::Error".into())),
    )
}

/// The names `v.get_disjoint_mut([..])` is destructured into, when it's matched with `Ok([a,
/// b])` (`if let`, `while let`, `match`) or unwrapped into `let [a, b] = ..;`; `None` when it's
/// used any other way, or a pattern element is more than a name, `_` or `..`.
fn disjoint_slot_names(m: &ast::MethodCallExpr) -> Option<Vec<ast::Name>> {
    use ra_ap_syntax::SyntaxKind;
    let up = |n: &ra_ap_syntax::SyntaxNode| {
        let mut n = n.clone();
        while let Some(p) = n.parent().filter(|p| p.kind() == SyntaxKind::PAREN_EXPR) {
            n = p;
        }
        n
    };
    let slice_names = |p: &ast::Pat, out: &mut Vec<ast::Name>| -> bool {
        let ast::Pat::SlicePat(s) = p else { return false };
        for f in s.pats() {
            match f {
                ast::Pat::IdentPat(ip) if ip.pat().is_none() => match ip.name() {
                    Some(n) => out.push(n),
                    None => return false,
                },
                ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_) => {}
                _ => return false,
            }
        }
        true
    };
    // `Ok([a, b])`.
    let ok_names = |p: &ast::Pat, out: &mut Vec<ast::Name>| -> bool {
        let ast::Pat::TupleStructPat(t) = p else { return false };
        let is_ok = t.path().and_then(|p| p.segment()).is_some_and(|s| s.syntax().text() == "Ok");
        let fields: Vec<ast::Pat> = t.fields().collect();
        is_ok && fields.len() == 1 && slice_names(&fields[0], out)
    };
    let n = up(m.syntax());
    let parent = n.parent()?;
    let mut names = Vec::new();
    if let Some(l) = ast::LetExpr::cast(parent.clone()) {
        return ok_names(&l.pat()?, &mut names).then_some(names);
    }
    if let Some(me) = ast::MatchExpr::cast(parent.clone()) {
        for arm in me.match_arm_list()?.arms() {
            let p = arm.pat()?;
            let ok = match &p {
                ast::Pat::TupleStructPat(_) => ok_names(&p, &mut names),
                // (`_` binds no element.)
                ast::Pat::WildcardPat(_) => true,
                _ => false,
            };
            let err = matches!(&p, ast::Pat::TupleStructPat(t)
                if t.path().and_then(|p| p.segment()).is_some_and(|s| s.syntax().text() == "Err"));
            if !ok && !err {
                return None;
            }
        }
        return Some(names);
    }
    // `let [a, b] = v.get_disjoint_mut(..).unwrap();`
    let u = ast::MethodCallExpr::cast(parent)?;
    if !u.name_ref().is_some_and(|n| matches!(n.text(), "unwrap" | "expect")) {
        return None;
    }
    let l = ast::LetStmt::cast(up(u.syntax()).parent()?)?;
    slice_names(&l.pat()?, &mut names).then_some(names)
}

/// The unsigned kind of the same width.
fn unsigned(k: IntKind) -> IntKind {
    match k {
        IntKind::I8 => IntKind::U8,
        IntKind::I16 => IntKind::U16,
        IntKind::I32 => IntKind::U32,
        IntKind::I64 => IntKind::U64,
        IntKind::I128 => IntKind::U128,
        IntKind::Isize => IntKind::Usize,
        other => other,
    }
}

/// `Pin`'s methods that hand back the pinned value itself (`Pin` is erased).
pub fn pin_identity(method: &str) -> bool {
    matches!(
        method,
        "as_mut" | "get_mut" | "as_ref" | "get_ref" | "get_unchecked_mut" | "into_ref"
    )
}

/// Whether `node` is in an `impl Debug for ..`.
fn in_debug_impl(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors()
        .find_map(ast::Impl::cast)
        .and_then(|i| i.trait_())
        .is_some_and(|t| {
            let s = t.syntax().text().to_string();
            s == "Debug" || s.ends_with("::Debug")
        })
}

/// Which of `fmt::Display` / `fmt::Debug` the file's `use`s bring into scope (so `x.fmt(f)`
/// can name its method).
fn fmt_traits_in_scope(node: &ra_ap_syntax::SyntaxNode) -> (bool, bool) {
    let mut found = (false, false);
    let Some(root) = node.ancestors().last() else {
        return found;
    };
    for u in root.descendants().filter_map(ast::Use::cast) {
        for (path, _, star) in super::use_leaves(&u) {
            match path
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .as_slice()
            {
                [.., "fmt"] if star => found = (true, true),
                [.., "fmt", "Display"] => found.0 = true,
                [.., "fmt", "Debug"] => found.1 = true,
                _ => {}
            }
        }
    }
    found
}

/// Which `fmt` `x.fmt(f)` at `node` calls, for a type with a `Display` / `Debug` impl or not:
/// `Ok(true)` for `Debug::fmt`; `Err((true, true))` when both apply, `Err((false, false))` when
/// neither trait is in scope.
pub fn fmt_choice(
    node: &ra_ap_syntax::SyntaxNode,
    has_display: bool,
    has_debug: bool,
) -> Result<bool, (bool, bool)> {
    let (display, debug) = fmt_traits_in_scope(node);
    match (display && has_display, debug && has_debug) {
        (true, false) => Ok(false),
        (false, true) => Ok(true),
        both => Err(both),
    }
}

/// Whether `x.fmt(f)` at `node` is `Debug::fmt`: by `fmt_choice`, else by the impl it's in.
pub fn delegated_fmt_is_debug(
    node: &ra_ap_syntax::SyntaxNode,
    has_display: bool,
    has_debug: bool,
) -> bool {
    fmt_choice(node, has_display, has_debug).unwrap_or_else(|_| in_debug_impl(node))
}

impl Checker<'_> {
    /// Methods from this module; `None` when `method` isn't one of them.
    pub(super) fn gaps_method(
        &mut self,
        m: &ast::MethodCallExpr,
        recv: &ast::Expr,
        rt: &Ty,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<Ty> {
        let a0 = args.first();
        let a1 = args.get(1);
        let count = |c: &mut Self, n: usize| c.arg_count(m.syntax(), "method", n, args.len());
        let opt = |t: Ty| Ty::Option(Box::new(t));
        let u8s = || Ty::Vec(Box::new(Ty::Int(IntKind::U8)));
        let user_hasher_arg = method == "hash" && args.len() == 1 && {
            let t = self.infer(&args[0], None);
            matches!(self.shallow(&t), Ty::Adt(n, _) if self.is_user_hasher(&n))
        };
        Some(match (self.shallow(rt), method) {
            // ---- Futures: `Pin` is erased, so `pinned.as_mut()` / `.get_mut()` are the future
            // itself; `fut.poll(cx)` on an async fn's or block's future (a promise) or one
            // passed as an `F: Future`.
            (t @ Ty::Future(_), m2) | (t @ Ty::Adt(..), m2)
                if pin_identity(m2)
                    && args.is_empty()
                    && match &t {
                        Ty::Adt(n, _) => self.adts.future_outputs.contains_key(n),
                        _ => true,
                    } =>
            {
                t
            }
            // `Pin<&mut S>` / `Pin<Box<S>>` (erased) of a program that names `Pin`:
            // `p.get_unchecked_mut()`, `b.as_mut()` and the like are the value.
            (t @ Ty::Adt(..), m2)
                if pin_identity(m2)
                    && args.is_empty()
                    && crate::stdtime::has_word(self.src, "Pin") =>
            {
                t
            }
            (Ty::Future(t), "poll") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.infer(a, None);
                }
                Ty::Adt("TaskPoll".into(), vec![*t])
            }
            // ---- `self.0.fmt(f)`: the value formatted with `f`'s spec.
            (t, "fmt") if args.len() == 1 && !matches!(t, Ty::Var(_) | Ty::Formatter) => {
                if let Some(a) = a0 {
                    self.check(a, &Ty::Formatter);
                }
                let (has_display, has_debug) = match &t {
                    Ty::Adt(n, _) => (
                        self.adts.defs.get(n).is_some_and(|d| d.display),
                        self.implements(&t, "Debug"),
                    ),
                    _ => (true, true),
                };
                // (Neither imported: the impl it's in decides, as rustc accepts it.)
                if let Err((true, true)) = fmt_choice(m.syntax(), has_display, has_debug) {
                    self.error(
                        m.syntax(),
                        "multiple applicable items in scope: `fmt` is `Display::fmt` and `Debug::fmt` here (write `fmt::Display::fmt(&x, f)`)",
                    );
                }
                fmt_result()
            }
            // ---- `OsStr` / `OsString` (strings here), and `str::get(range)`
            (Ty::Str, "to_str") => {
                count(self, 0);
                opt(Ty::Str)
            }
            (
                Ty::Str,
                "to_string_lossy"
                | "to_os_string"
                | "as_os_str"
                | "into_os_string"
                | "into_boxed_str"
                | "as_encoded_bytes_str",
            ) => {
                count(self, 0);
                Ty::Str
            }
            (Ty::Str, "into_string") => {
                count(self, 0);
                Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))
            }
            (Ty::Str, "get") if matches!(a0, Some(ast::Expr::RangeExpr(_))) => {
                count(self, 1);
                self.range_bounds(a0);
                opt(Ty::Str)
            }
            // (`s.get(r)` with a range value, or an `i: I` of `I: SliceIndex<str>`.)
            (Ty::Str, "get")
                if args.len() == 1 && {
                    let t = self.infer(&args[0], None);
                    match self.shallow(&t) {
                        Ty::Range(e, _) => self.unify(&e, &USIZE),
                        Ty::Iter { elem, .. } => self.unify(&elem, &USIZE),
                        Ty::Param(p) => self
                            .slice_index_params
                            .get(&p)
                            .is_some_and(|(e, o)| *e == Ty::Str && *o == Some(Ty::Str)),
                        _ => false,
                    }
                } =>
            {
                opt(Ty::Str)
            }
            // ---- Vec and slices
            (Ty::Vec(e), "into_boxed_slice" | "into_vec") => {
                count(self, 0);
                Ty::Vec(e)
            }
            (Ty::Vec(_), "capacity") => {
                count(self, 0);
                USIZE
            }
            // (Its length in bytes: JS strings have no spare room to report.)
            (Ty::Str, "capacity") => {
                count(self, 0);
                USIZE
            }
            (Ty::Vec(_), "reserve" | "reserve_exact" | "shrink_to") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                Ty::Unit
            }
            (Ty::Vec(_), "shrink_to_fit") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 0);
                Ty::Unit
            }
            (Ty::Vec(e), "resize") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 2);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                if let Some(a) = a1 {
                    self.check(a, &e);
                }
                Ty::Unit
            }
            (Ty::Vec(e), "resize_with") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 2);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                self.closure_arg(a1, vec![], *e);
                Ty::Unit
            }
            (Ty::Vec(e), "chunks_mut" | "chunks_exact_mut" | "rchunks_mut") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                Ty::Iter {
                    elem: Box::new(Ty::Vec(e)),
                    mutable: true,
                }
            }
            (Ty::Vec(_), "copy_within") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 2);
                self.range_bounds(a0);
                if let Some(a) = a1 {
                    self.check(a, &USIZE);
                }
                Ty::Unit
            }
            (Ty::Vec(e), "retain_mut") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![*e], Ty::Bool);
                Ty::Unit
            }
            (Ty::Vec(e), "splice") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 2);
                self.range_bounds(a0);
                self.extend_arg(a1, &e);
                Ty::Iter {
                    elem: e,
                    mutable: false,
                }
            }
            // `[T; N]::map`.
            (Ty::Vec(e), "map") => {
                count(self, 1);
                let r = self.fresh(VarKind::General);
                let r = self.closure_arg(a0, vec![*e], r);
                Ty::Vec(Box::new(r))
            }
            (Ty::Vec(e), "strip_prefix" | "strip_suffix") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Vec(e.clone()));
                }
                opt(Ty::Vec(e))
            }
            (Ty::Vec(e), "is_ascii") if matches!(self.shallow(&e), Ty::Int(IntKind::U8)) => {
                count(self, 0);
                Ty::Bool
            }
            // `bytes.to_ascii_uppercase()`: a new `Vec<u8>`; `make_ascii_uppercase()` in place.
            (Ty::Vec(e), "to_ascii_uppercase" | "to_ascii_lowercase")
                if matches!(self.shallow(&e), Ty::Int(IntKind::U8)) =>
            {
                count(self, 0);
                Ty::Vec(e)
            }
            (Ty::Vec(e), "make_ascii_uppercase" | "make_ascii_lowercase")
                if matches!(self.shallow(&e), Ty::Int(IntKind::U8)) =>
            {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 0);
                Ty::Unit
            }
            (Ty::Vec(e), "eq_ignore_ascii_case")
                if matches!(self.shallow(&e), Ty::Int(IntKind::U8)) =>
            {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Vec(e));
                }
                Ty::Bool
            }
            (Ty::Vec(e), "split_at_checked" | "split_at_mut_checked") => {
                if method == "split_at_mut_checked" {
                    self.check_mutable(recv, Mutation::Borrow);
                }
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                opt(Ty::Tuple(vec![Ty::Vec(e.clone()), Ty::Vec(e)]))
            }
            (Ty::Vec(e), "split_first_mut" | "split_last_mut") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 0);
                let el = self.zonk(&e);
                if self.prim(&el) {
                    self.error(
                        m.syntax(),
                        format!("`{method}` over numbers, strings or bools is not supported; index the slice instead"),
                    );
                }
                opt(Ty::Tuple(vec![(*e).clone(), Ty::Vec(e)]))
            }
            (Ty::Vec(e), "partition_point") => {
                count(self, 1);
                self.closure_arg(a0, vec![*e], Ty::Bool);
                USIZE
            }
            (Ty::Vec(e), "is_sorted_by") => {
                count(self, 1);
                self.closure_arg(a0, vec![(*e).clone(), *e], Ty::Bool);
                Ty::Bool
            }
            (Ty::Vec(e), "is_sorted_by_key") => {
                count(self, 1);
                let k = self.fresh(VarKind::General);
                self.closure_arg(a0, vec![*e], k);
                Ty::Bool
            }
            (Ty::Vec(e), "dedup_by") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                self.closure_arg(a0, vec![(*e).clone(), *e], Ty::Bool);
                Ty::Unit
            }
            // `v.split(|x| ..)` / `split_inclusive` / `rsplit`: the runs between matches.
            (Ty::Vec(e), "split" | "split_inclusive" | "rsplit") => {
                count(self, 1);
                self.closure_arg(a0, vec![(*e).clone()], Ty::Bool);
                Ty::Iter {
                    elem: Box::new(Ty::Vec(e)),
                    mutable: false,
                }
            }
            // `v.chunk_by(|a, b| ..)`: the runs whose neighbours the predicate joins.
            (Ty::Vec(e), "chunk_by") => {
                count(self, 1);
                self.closure_arg(a0, vec![(*e).clone(), (*e).clone()], Ty::Bool);
                Ty::Iter {
                    elem: Box::new(Ty::Vec(e)),
                    mutable: false,
                }
            }
            (Ty::Vec(e), "rchunks" | "rchunks_exact") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                Ty::Iter {
                    elem: Box::new(Ty::Vec(e)),
                    mutable: false,
                }
            }
            // `v.splitn(n, |x| ..)` / `rsplitn`: at most `n` runs.
            (Ty::Vec(e), "splitn" | "rsplitn") => {
                count(self, 2);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                self.closure_arg(a1, vec![(*e).clone()], Ty::Bool);
                Ty::Iter {
                    elem: Box::new(Ty::Vec(e)),
                    mutable: false,
                }
            }
            // `v.select_nth_unstable(i)`: (before, &mut v[i], after), sorted around `i`.
            (Ty::Vec(e), "select_nth_unstable" | "select_nth_unstable_by" | "select_nth_unstable_by_key") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, if method == "select_nth_unstable" { 1 } else { 2 });
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                match method {
                    "select_nth_unstable" => self.require_ord(m.syntax(), &e, "select_nth_unstable"),
                    "select_nth_unstable_by" => {
                        self.closure_arg(a1, vec![(*e).clone(), (*e).clone()], Ty::Ordering);
                    }
                    _ => {
                        let k = self.fresh(VarKind::General);
                        self.closure_arg(a1, vec![(*e).clone()], k.clone());
                        self.require_ord(m.syntax(), &k, "select_nth_unstable_by_key");
                    }
                }
                Ty::Tuple(vec![Ty::Vec(e.clone()), (*e).clone(), Ty::Vec(e)])
            }
            // `v.split_first_chunk::<N>()`: the first `N` and the rest (`last`: the rest first).
            (
                Ty::Vec(e),
                "split_first_chunk" | "split_last_chunk" | "split_first_chunk_mut" | "split_last_chunk_mut"
                | "as_chunks" | "as_rchunks" | "as_chunks_mut" | "as_rchunks_mut",
            ) => {
                if method.ends_with("_mut") {
                    self.check_mutable(recv, Mutation::Borrow);
                }
                count(self, 0);
                if m.generic_arg_list().is_none() {
                    self.error(
                        m.syntax(),
                        format!("`{method}` needs its length written: `{method}::<N>()`"),
                    );
                }
                let v = Ty::Vec(e.clone());
                let vv = Ty::Vec(Box::new(v.clone()));
                match method.trim_end_matches("_mut") {
                    "split_first_chunk" | "split_last_chunk" => opt(Ty::Tuple(vec![v.clone(), v])),
                    "as_chunks" => Ty::Tuple(vec![vv, v]),
                    _ => Ty::Tuple(vec![v, vv]),
                }
            }
            // `v.get_disjoint_mut([i, j])`: the elements themselves (JS objects), so writes stick.
            (Ty::Vec(e), "get_disjoint_mut") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Vec(Box::new(USIZE)));
                }
                // (Numbers, strings and bools: slots over the elements, which the names the
                // array is destructured into read and write.)
                let el = self.zonk(&e);
                if self.prim(&el) {
                    match disjoint_slot_names(m) {
                        Some(names) => {
                            let r = self.range(m.syntax());
                            self.slot_calls.insert(r);
                            for n in names {
                                let r = self.range(n.syntax());
                                self.slot_bindings.insert(r);
                            }
                        }
                        None => self.error(
                            m.syntax(),
                            "`get_disjoint_mut` over numbers, strings or bools is only supported destructured into names here: `if let Ok([a, b]) = v.get_disjoint_mut([i, j])`, a `match` with `Ok([a, b])`, or `let [a, b] = v.get_disjoint_mut([i, j]).unwrap();`".to_string(),
                        ),
                    }
                }
                // (`[&mut T; N]`, its length that of the indices, so `let [a, b] = ..unwrap()` and
                // `Ok([a, b])` arms cover it.)
                let n = match a0.map(super::strip_parens) {
                    Some(ast::Expr::ArrayExpr(arr)) if arr.semicolon_token().is_none() => Some(arr.exprs().count()),
                    Some(a) => super::arrays::array_dims_in_file(&a, 0).first().copied(),
                    None => None,
                };
                if let Some(n) = n {
                    self.std_array_dims.insert(m.syntax().text_range(), vec![n]);
                    // (And `v.get_disjoint_mut(..).unwrap()`, a `let` initializer.)
                    if let Some(u) = m.syntax().parent().and_then(ast::MethodCallExpr::cast)
                        && u.name_ref().is_some_and(|n| matches!(n.text(), "unwrap" | "expect"))
                    {
                        self.std_array_dims.insert(u.syntax().text_range(), vec![n]);
                    }
                }
                Ty::Result(
                    Box::new(Ty::Vec(e)),
                    Box::new(Ty::Extern("GetDisjointMutError".into())),
                )
            }
            // `v.extract_if(.., |x| ..)`: removes and yields the matches in the range, lazily.
            (Ty::Vec(e), "extract_if") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 2);
                self.range_bounds(a0);
                self.closure_arg(a1, vec![(*e).clone()], Ty::Bool);
                Ty::Iter {
                    elem: e,
                    mutable: false,
                }
            }
            (Ty::Vec(_), "try_reserve" | "try_reserve_exact") => {
                self.check_mutable(recv, Mutation::Borrow);
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                Ty::Result(
                    Box::new(Ty::Unit),
                    Box::new(Ty::Extern("TryReserveError".into())),
                )
            }
            // `v.first_chunk::<N>()` / `last_chunk` / `first_chunk_mut`: the first `N`, if
            // there are that many (an array is a `Vec` here).
            (Ty::Vec(e), "first_chunk" | "last_chunk" | "first_chunk_mut" | "last_chunk_mut") => {
                if method.ends_with("_mut") {
                    self.check_mutable(recv, Mutation::Borrow);
                }
                count(self, 0);
                if m.generic_arg_list().is_none() {
                    self.error(
                        m.syntax(),
                        format!("`{method}` needs its length written: `{method}::<N>()`"),
                    );
                }
                opt(Ty::Vec(e))
            }
            // ---- char
            (Ty::Char, "len_utf8" | "len_utf16") => {
                count(self, 0);
                USIZE
            }
            (Ty::Char, "encode_utf8") => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &u8s());
                }
                Ty::Str
            }
            (Ty::Char, "escape_debug" | "escape_default" | "escape_unicode") => {
                count(self, 0);
                Ty::Str
            }
            // ---- integers
            (Ty::Int(k), "to_le_bytes" | "to_be_bytes" | "to_ne_bytes") => {
                count(self, 0);
                let bytes = match k {
                    IntKind::I8 | IntKind::U8 => 1,
                    IntKind::I16 | IntKind::U16 => 2,
                    IntKind::I32 | IntKind::U32 => 4,
                    IntKind::I128 | IntKind::U128 => 16,
                    _ => 8,
                };
                self.std_array_dims.insert(m.syntax().text_range(), vec![bytes]);
                u8s()
            }
            (Ty::Float { f32 }, "to_le_bytes" | "to_be_bytes" | "to_ne_bytes") => {
                count(self, 0);
                let bytes = if f32 { 4 } else { 8 };
                self.std_array_dims.insert(m.syntax().text_range(), vec![bytes]);
                u8s()
            }
            (Ty::Int(k), "unsigned_abs") => {
                count(self, 0);
                Ty::Int(unsigned(k))
            }
            (Ty::Int(k), "next_power_of_two") if !k.is_signed() => {
                count(self, 0);
                Ty::Int(k)
            }
            (Ty::Int(k), "checked_next_power_of_two") if !k.is_signed() => {
                count(self, 0);
                opt(Ty::Int(k))
            }
            // Your own `Hasher`'s provided methods, and `x.hash(&mut it)`.
            (Ty::Adt(n, _), m2) if self.is_user_hasher(&n) && m2.starts_with("write_") => {
                count(self, 1);
                let want = Ty::Int(IntKind::from_name(&m2["write_".len()..])?);
                if let Some(a) = a0 {
                    self.check(a, &want);
                }
                Ty::Unit
            }
            (_, "hash") if user_hasher_arg => Ty::Unit,
            (Ty::Adt(n, _), "hash_one") if self.adts.method(&n, "build_hasher").is_some() => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.infer(a, None);
                }
                Ty::Int(IntKind::U64)
            }
            // `NonZeroU32::get` (a `NonZero*` is its integer here).
            (Ty::Int(k), "get") if args.is_empty() => Ty::Int(k),
            (Ty::Char, "get") if args.is_empty() => Ty::Char,
            _ => return None,
        })
    }

    /// `Self::Item` outside the `Iterator` impl (in `impl DoubleEndedIterator for T`): the
    /// `Iterator` impl's `type Item`, which may come later in the file.
    pub(super) fn gaps_self_item(&mut self, p: &ast::PathType) -> Option<Ty> {
        let q = p.path()?.qualifier()?;
        if q.syntax().text() != "Self" {
            return None;
        }
        let Some(Ty::Adt(n, _)) = self.self_ty.clone() else {
            return None;
        };
        if let Some(t) = self.adts.iter_items.get(&n) {
            return Some(t.clone());
        }
        let root = p.syntax().ancestors().last()?;
        let item = root
            .descendants()
            .filter_map(ast::Impl::cast)
            .find_map(|imp| {
                let tr = imp.trait_()?.syntax().text().to_string();
                let ty = imp.self_ty()?.syntax().text().to_string();
                let base = ty.split('<').next().unwrap_or_default().trim().to_string();
                if !(tr == "Iterator" || tr.ends_with("::Iterator")) || base != n {
                    return None;
                }
                imp.assoc_item_list()?.assoc_items().find_map(|a| match a {
                    ast::AssocItem::TypeAlias(t)
                        if t.name().is_some_and(|x| x.text() == "Item") =>
                    {
                        t.ty()
                    }
                    _ => None,
                })
            })?;
        Some(self.lower_type(&item))
    }

    /// Whether `n` is a struct you wrote `impl Hasher for` (it has `write` and `finish`).
    /// The `Output` of a hand-written future (`impl Future for X`), with `X`'s type arguments.
    pub(super) fn adt_future_output(&self, t: &Ty) -> Option<Ty> {
        let Ty::Adt(n, targs) = self.shallow(t) else {
            return None;
        };
        let out = self.adts.future_outputs.get(&n)?;
        let mut map = self.adt_subst(&n, &targs);
        // (`impl<F: Future> Future for Counted<F> { type Output = F::Output; .. }`.)
        for (p, a) in map.clone() {
            let inner = match self.shallow(&a) {
                Ty::Future(t) => Some(*t),
                a @ Ty::Adt(..) => self.adt_future_output(&a),
                _ => None,
            };
            if let Some(t) = inner {
                map.insert(format!("{p}::Output"), t);
            }
        }
        Some(super::generic::subst(out, &map))
    }

    pub(super) fn is_user_hasher(&self, n: &str) -> bool {
        self.adts.method(n, "write").is_some() && self.adts.method(n, "finish").is_some()
    }

    /// The bounds of a range argument (`1..3`, `..`) as `usize`s.
    pub(super) fn range_bounds(&mut self, a: Option<&ast::Expr>) {
        use ra_ap_syntax::ast::RangeItem;
        match a {
            Some(ast::Expr::RangeExpr(r)) => {
                for b in [r.start(), r.end()].into_iter().flatten() {
                    self.check(&b, &USIZE);
                }
            }
            Some(a) => {
                self.error(a.syntax(), "a range is expected here: `1..3`, `..n`, `..`");
            }
            None => {}
        }
    }

    /// Associated functions from this module: `u32::from_le_bytes`, `NonZeroU32::new` (written
    /// `u32::__nz_new` by the pre-pass), `fmt::Display::fmt(&x, f)`, `Ref::map(r, f)`.
    pub(super) fn gaps_call(
        &mut self,
        c: &ast::CallExpr,
        names: &[&str],
        args: &[ast::Expr],
    ) -> Option<Ty> {
        let tail = match names {
            ["std" | "core", rest @ ..] => rest,
            all => all,
        };
        let count = |c2: &mut Self, n: usize| c2.arg_count(c.syntax(), "function", n, args.len());
        let a0 = args.first();
        let a1 = args.get(1);
        Some(match tail {
            // `Option::from(x)`: `Some(x)`.
            ["Option", "from"] => {
                count(self, 1);
                let t = match a0 {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                Ty::Option(Box::new(t))
            }
            // `slice::from_mut(&mut x)`: a one-element slice sharing `x`. (A number, string or bool
            // is shared through its cell or slot, as for a `&mut i32` argument.)
            ["slice", "from_mut"] => {
                count(self, 1);
                let t = match a0 {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                let t = match self.shallow(&t) {
                    Ty::MutRef(inner) => self.shallow(&inner),
                    t => t,
                };
                if self.cellable(&t)
                    && let Some(a) = a0
                {
                    self.cell_arg(a);
                    let r = self.range(c.syntax());
                    self.slot_slices.insert(r);
                }
                Ty::Vec(Box::new(t))
            }
            // `slice::from_ref(&x)`: a one-element slice.
            ["slice", "from_ref"] => {
                count(self, 1);
                let t = match a0 {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                Ty::Vec(Box::new(t))
            }
            [int, "from_le_bytes" | "from_be_bytes" | "from_ne_bytes"]
                if IntKind::from_name(int).is_some() =>
            {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Vec(Box::new(Ty::Int(IntKind::U8))));
                }
                Ty::Int(IntKind::from_name(int)?)
            }
            // `f64::from_le_bytes(bytes)`
            [float @ ("f32" | "f64"), "from_le_bytes" | "from_be_bytes" | "from_ne_bytes"] => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Vec(Box::new(Ty::Int(IntKind::U8))));
                }
                Ty::Float { f32: *float == "f32" }
            }
            // (`NonZero<char>` is a `char`.)
            ["char", "__nz_new"] => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Char);
                }
                Ty::Option(Box::new(Ty::Char))
            }
            ["char", "__nz_new_unchecked"] => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.check(a, &Ty::Char);
                }
                Ty::Char
            }
            // `NonZero::new(x)`: `Some(x)` unless `x` is zero, of `x`'s type.
            [.., "NonZero", f @ ("new" | "new_unchecked")] => {
                count(self, 1);
                let t = match a0 {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if *f == "new" { Ty::Option(Box::new(t)) } else { t }
            }
            [int, "__nz_new"] if IntKind::from_name(int).is_some() => {
                count(self, 1);
                let k = Ty::Int(IntKind::from_name(int)?);
                if let Some(a) = a0 {
                    self.check(a, &k);
                }
                Ty::Option(Box::new(k))
            }
            [int, "__nz_new_unchecked"] if IntKind::from_name(int).is_some() => {
                count(self, 1);
                let k = Ty::Int(IntKind::from_name(int)?);
                if let Some(a) = a0 {
                    self.check(a, &k);
                }
                k
            }
            [.., "fmt", tr, "fmt"] | [tr, "fmt"]
                if matches!(*tr, "Display" | "Debug") || crate::adt::is_num_fmt_trait(tr) => {
                count(self, 2);
                if let Some(a) = a0 {
                    self.infer(a, None);
                }
                if let Some(a) = a1 {
                    self.check(a, &Ty::Formatter);
                }
                fmt_result()
            }
            [.., "Ref" | "RefMut", "map"] => {
                count(self, 2);
                let t = a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown);
                let r = self.fresh(VarKind::General);
                self.closure_arg(a1, vec![t], r)
            }
            // An allocator (`A: Allocator`, `Global`) isn't used: `Vec::new_in(alloc)` is a
            // `Vec::new()`, `Box::new_in(x, alloc)` is `x`.
            [.., "Vec", "new_in"] => {
                count(self, 1);
                if let Some(a) = a0 {
                    self.infer(a, None);
                }
                Ty::Vec(Box::new(self.fresh(VarKind::General)))
            }
            [.., "Vec", "with_capacity_in"] => {
                count(self, 2);
                if let Some(a) = a0 {
                    self.check(a, &USIZE);
                }
                if let Some(a) = a1 {
                    self.infer(a, None);
                }
                Ty::Vec(Box::new(self.fresh(VarKind::General)))
            }
            [.., "Box", "new_in" | "pin_in"] => {
                count(self, 2);
                if let Some(a) = a1 {
                    self.infer(a, None);
                }
                match a0 {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                }
            }
            // A map with your own `BuildHasher`: the hasher isn't used (keys are compared by value).
            [
                ..,
                "HashMap",
                "with_hasher" | "with_capacity_and_hasher" | "default",
            ] => {
                // (The hasher, `Default::default()` or `FxBuildHasher`, is never used: only a
                // capacity is typed.)
                if names.last() == Some(&"with_capacity_and_hasher")
                    && let Some(a) = a0
                {
                    self.check(a, &Ty::Int(crate::ty::IntKind::Usize));
                }
                let (k, v) = (self.fresh(VarKind::General), self.fresh(VarKind::General));
                Ty::Map(Box::new(k), Box::new(v))
            }
            [
                ..,
                "HashSet",
                "with_hasher" | "with_capacity_and_hasher" | "default",
            ] => {
                // (The hasher, `Default::default()` or `FxBuildHasher`, is never used: only a
                // capacity is typed.)
                if names.last() == Some(&"with_capacity_and_hasher")
                    && let Some(a) = a0
                {
                    self.check(a, &Ty::Int(crate::ty::IntKind::Usize));
                }
                Ty::Set(Box::new(self.fresh(VarKind::General)))
            }
            // `RandomState::new()`: a map ignores its hasher, so it's nothing at run time.
            [.., "RandomState" | "BuildHasherDefault", "new" | "default"] => {
                count(self, 0);
                Ty::Unit
            }
            [.., "Ref" | "RefMut", "clone"] => {
                count(self, 1);
                a0.map(|a| self.infer(a, None)).unwrap_or(Ty::Unknown)
            }
            _ => return None,
        })
    }
}
