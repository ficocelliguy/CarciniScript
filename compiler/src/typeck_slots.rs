//! `iter_mut()` over numbers, strings and bools outside a `for` loop: the iterator yields slots
//! (`κσ.$iterMutSlots`, each item's `[1]` reads and writes the element), and the bindings that
//! receive them (`if let Some(x) = it.next()`, `while let Some((i, x)) = it.next()`,
//! `for r in refs` over a collected `Vec<&mut T>`) read and write `x[1]`, so writes reach the
//! Vec. The checker follows where those slots go through adapters, `next()` and `collect()`.
//! A child module of `typeck`.

use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode,
    ast::{self, HasArgList, HasName, UnaryOp},
};

use super::{Checker, is_place_expr, strip_parens};
use crate::ty::Ty;

/// Where `place.as_mut()` of an `Option` of a number, string or bool stands for a slot over the
/// place (`κσ.$optSlot`): unwrapped into a deref or a kept position, kept itself (an argument,
/// a `let`, a return), handed to a closure (`.map(|n| ..)`, `.is_some_and(..)`), or matched or
/// unwrapped after an adapter (`if let Some(n) = o.as_mut().filter(..)`). Matched directly, the
/// bindings alias the place instead (`alias_place_bindings`).
pub(super) fn opt_slot_position(m: &ast::MethodCallExpr) -> bool {
    let mut top = m.clone();
    loop {
        let Some(parent) = method_parent(&top) else { break };
        match parent.name_ref().map(|n| n.text().to_string()).as_deref() {
            Some("filter" | "inspect" | "take_if") => top = parent,
            Some("map" | "and_then" | "is_some_and" | "is_none_or" | "map_or" | "map_or_else") => {
                return true;
            }
            _ => break,
        }
    }
    (top.syntax() != m.syntax() && super::matched_position(&top))
        || super::unwrapped_position(&top)
        || keep_position(top.syntax())
}

/// Whether `f`, declared `-> &mut T` / `-> Option<&mut T>` with `T` a type parameter, returns
/// a slot whatever `T` is: one of your free functions or inherent methods. (A trait method's
/// result is also reached through `deref_mut` / `index_mut` / `dyn` calls, which don't read a
/// slot, and the bundled preludes, after the program, return what their JS helpers give.)
fn generic_slot_fn(f: &ast::Fn, src: &str) -> bool {
    let in_trait = f.syntax().ancestors().any(|a| {
        ast::Trait::can_cast(a.kind())
            || ast::Impl::cast(a).is_some_and(|i| i.trait_().is_some())
    });
    let at = usize::from(f.syntax().text_range().start());
    // (The preludes whose `&mut T` methods borrow a field, as yours do, are yours here.)
    let prelude = src
        .get(..at)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.starts_with("// (") && l.ends_with("prelude)"))
        .last();
    !in_trait
        && prelude.is_none_or(|l| {
            matches!(
                l.trim_end(),
                "// (manually drop prelude)" | "// (unsafe cell prelude)" | "// (maybe uninit prelude)"
            )
        })
}

/// The method call `m` is the receiver of, if any.
fn method_parent(m: &ast::MethodCallExpr) -> Option<ast::MethodCallExpr> {
    let mut n = m.syntax().clone();
    while let Some(p) = n.parent().filter(|p| p.kind() == SyntaxKind::PAREN_EXPR) {
        n = p;
    }
    let p = ast::MethodCallExpr::cast(n.parent()?)?;
    p.receiver().is_some_and(|r| r.syntax() == &n).then_some(p)
}

/// Whether the expression at `n` is where a `&mut i32`-style value is kept rather than read: a
/// `let` initializer, a `return`, a call's argument, a struct field's value, the right side of an
/// assignment, or the tail of a function body or of an `if` / `match` / block in one of those.
/// A `get_mut`-style call there may yield its slot.
pub(crate) fn keep_position(n: &SyntaxNode) -> bool {
    keep_position_in(n, false)
}

/// Whether the expression at `n` is what its function returns: a `return`'s value or the body's
/// tail, through `if` / `match` / block tails.
pub(crate) fn return_position(n: &SyntaxNode) -> bool {
    keep_position_in(n, true)
}

fn keep_position_in(n: &SyntaxNode, returns_only: bool) -> bool {
    let mut n = n.clone();
    loop {
        let Some(p) = n.parent() else { return false };
        match p.kind() {
            SyntaxKind::PAREN_EXPR => {}
            SyntaxKind::LET_STMT => {
                if returns_only {
                    return false;
                }
                return ast::LetStmt::cast(p)
                    .and_then(|l| l.initializer())
                    .is_some_and(|i| i.syntax() == &n);
            }
            SyntaxKind::RETURN_EXPR => return true,
            SyntaxKind::ARG_LIST | SyntaxKind::RECORD_EXPR_FIELD => return !returns_only,
            SyntaxKind::BIN_EXPR => {
                if returns_only {
                    return false;
                }
                return ast::BinExpr::cast(p).is_some_and(|b| {
                    matches!(b.op_kind(), Some(ast::BinaryOp::Assignment { op: None }))
                        && b.rhs().is_some_and(|r| r.syntax() == &n)
                });
            }
            SyntaxKind::STMT_LIST => {
                let is_tail = ast::StmtList::cast(p.clone())
                    .and_then(|l| l.tail_expr())
                    .is_some_and(|t| t.syntax() == &n);
                if !is_tail {
                    return false;
                }
                let Some(block) = p.parent() else { return false };
                match block.parent().map(|pp| pp.kind()) {
                    Some(SyntaxKind::FN) => return true,
                    Some(SyntaxKind::CLOSURE_EXPR) | None => return false,
                    _ => {}
                }
                n = block;
            }
            SyntaxKind::MATCH_ARM => {
                let arm_expr = ast::MatchArm::cast(p.clone())
                    .and_then(|a| a.expr())
                    .is_some_and(|e| e.syntax() == &n);
                if !arm_expr {
                    return false;
                }
                // arm → arm list → match
                let Some(list) = p.parent() else { return false };
                let Some(me) = list.parent() else { return false };
                n = me;
            }
            SyntaxKind::IF_EXPR => {
                // (The condition isn't a branch.)
                let is_branch = ast::IfExpr::cast(p.clone()).is_some_and(|i| {
                    i.then_branch().is_some_and(|b| b.syntax() == &n)
                        || i.else_branch().is_some_and(|b| match b {
                            ast::ElseBranch::Block(b) => b.syntax() == &n,
                            ast::ElseBranch::IfExpr(e) => e.syntax() == &n,
                        })
                });
                if !is_branch {
                    return false;
                }
                n = p;
            }
            _ => return false,
        }
    }
}

/// Where an item holds slots: the item itself, or some fields of a tuple item.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SlotShape {
    Slot,
    Tuple(Vec<Option<SlotShape>>),
}

impl SlotShape {
    /// The JS form `κσ.$readSlots` takes: `1` for a slot, an array (`0` where there is none) for
    /// a tuple.
    pub(super) fn js(&self) -> String {
        match self {
            SlotShape::Slot => "1".into(),
            SlotShape::Tuple(fields) => {
                let fs: Vec<String> = fields
                    .iter()
                    .map(|f| f.as_ref().map_or_else(|| "0".into(), SlotShape::js))
                    .collect();
                format!("[{}]", fs.join(", "))
            }
        }
    }
}

/// Whether a `for` loop's bindings are kept past their item in its body: assigned (`found =
/// Some(r)`, `best = (i, r)`), bound by a `let`, or pushed or inserted into a collection.
fn for_bindings_escape(f: &ast::ForExpr) -> bool {
    use ra_ap_syntax::ast::HasLoopBody;
    let Some(pat) = f.pat() else { return false };
    let names: Vec<String> = std::iter::once(pat.syntax().clone())
        .chain(pat.syntax().descendants())
        .filter_map(ast::IdentPat::cast)
        .filter_map(|ip| ip.name())
        .map(|n| n.text().to_string())
        .collect();
    let Some(body) = f.loop_body() else { return false };
    body.syntax().descendants().filter_map(ast::PathExpr::cast).any(|p| {
        let named = p
            .path()
            .and_then(|p| p.as_single_name_ref())
            .is_some_and(|n| names.iter().any(|x| *x == n.text()));
        if !named {
            return false;
        }
        let mut n = p.syntax().clone();
        loop {
            let Some(parent) = n.parent() else { return false };
            match parent.kind() {
                SyntaxKind::PAREN_EXPR | SyntaxKind::TUPLE_EXPR => {}
                SyntaxKind::ARG_LIST => {
                    let Some(call) = parent.parent() else { return false };
                    if let Some(c) = ast::CallExpr::cast(call.clone()) {
                        let wrap = matches!(c.expr(), Some(ast::Expr::PathExpr(f))
                            if f.path().and_then(|p| p.as_single_name_ref())
                                .is_some_and(|n| matches!(&*n.text(), "Some" | "Ok")));
                        if !wrap {
                            return false;
                        }
                        n = call;
                        continue;
                    }
                    return ast::MethodCallExpr::cast(call).and_then(|m| m.name_ref()).is_some_and(|m| {
                        matches!(&*m.text(), "push" | "insert" | "push_back" | "push_front")
                    });
                }
                SyntaxKind::BIN_EXPR => {
                    return ast::BinExpr::cast(parent).is_some_and(|b| {
                        matches!(b.op_kind(), Some(ast::BinaryOp::Assignment { op: None }))
                            && b.rhs().is_some_and(|r| r.syntax() == &n)
                    });
                }
                SyntaxKind::LET_STMT => return true,
                _ => return false,
            }
            n = parent;
        }
    })
}

/// Whether the `iter_mut()` call `m` is consumed where the code generator loops by index
/// (`for x in v.iter_mut()`, `.for_each(..)`, `.enumerate()` into either, `for .. in
/// v.iter_mut().zip(..)`), so its items needn't be slots.
pub(super) fn iter_mut_indexed(m: &ast::MethodCallExpr) -> bool {
    let up = |n: &ra_ap_syntax::SyntaxNode| {
        let mut n = n.clone();
        while let Some(p) = n
            .parent()
            .filter(|p| p.kind() == ra_ap_syntax::SyntaxKind::PAREN_EXPR)
        {
            n = p;
        }
        n
    };
    let for_iterable = |n: &ra_ap_syntax::SyntaxNode| {
        let n = up(n);
        n.parent()
            .and_then(ast::ForExpr::cast)
            .and_then(|f| f.iterable())
            .is_some_and(|it| it.syntax() == &n)
            // (A loop that keeps a binding past its item, `found = Some(r)`, needs slots.)
            && !n.parent().and_then(ast::ForExpr::cast).is_some_and(|f| for_bindings_escape(&f))
    };
    let receiver_of = |n: &ra_ap_syntax::SyntaxNode| -> Option<ast::MethodCallExpr> {
        let n = up(n);
        let p = ast::MethodCallExpr::cast(n.parent()?)?;
        p.receiver().is_some_and(|r| r.syntax() == &n).then_some(p)
    };
    if for_iterable(m.syntax()) {
        return true;
    }
    let Some(p) = receiver_of(m.syntax()) else {
        return false;
    };
    match p.name_ref().map(|n| n.text().to_string()).as_deref() {
        Some("for_each") => true,
        Some("enumerate") => {
            for_iterable(p.syntax())
                || receiver_of(p.syntax())
                    .is_some_and(|q| q.name_ref().is_some_and(|n| n.text() == "for_each"))
        }
        Some("zip") => for_iterable(p.syntax()),
        _ => false,
    }
}

impl Checker<'_> {
    /// What a function declared `-> &mut T` / `-> Option<&mut T>` returns when `T` is a number,
    /// string, bool or `Option` (`written`: the return type as written, `ret`: lowered): a slot
    /// over the place (`Some(false)`), or `null` / a slot (`Some(true)`). `None` for other
    /// return types: a struct or collection is shared by reference anyway. A type parameter
    /// `T` counts too in your own functions and inherent methods (`generic_slot_fn`).
    pub(super) fn ret_slot_kind(&self, f: &ast::Fn, ret: &Ty) -> Option<bool> {
        let w = f.ret_type()?.ty()?;
        // `-> *mut i32` / `-> *const i32`: the slot over the place, as `-> &mut i32` returns.
        if super::is_ptr_type(&w) {
            return self.cellable(ret).then_some(false);
        }
        if !super::written_mut_ref(&w) {
            return None;
        }
        let referent = |t: &Ty| {
            self.cellable(t) || matches!(self.zonk(t), Ty::Param(_)) && generic_slot_fn(f, self.src)
        };
        if matches!(w, ast::Type::RefType(_)) {
            return referent(ret).then_some(false);
        }
        match self.zonk(ret) {
            Ty::Option(inner) if referent(&inner) => Some(true),
            // `-> Result<&mut i32, E>`: `Ok(slot)` or the error (not for a type parameter).
            Ty::Result(inner, _) if self.cellable(&inner) => Some(true),
            _ => None,
        }
    }

    /// What a call of a function declared with slot return `kind` (`ret`: its return type as
    /// declared, `inst`: the call's) hands back. With `T` a type parameter (`fn first_mut<T>(v:
    /// &mut [T]) -> Option<&mut T>`) the function always returns a slot, which the call keeps
    /// when `T` is a number, string, bool or `Option` there (or still a type parameter); `None`
    /// when it reads the value out (`slot_unwraps`).
    pub(super) fn call_ret_slot(&self, kind: Option<bool>, ret: &Ty, inst: &Ty) -> Option<bool> {
        let kind = kind?;
        let strip = |t: Ty| match t {
            Ty::Option(i) if kind => *i,
            t => t,
        };
        if !matches!(strip(ret.clone()), Ty::Param(_)) {
            return Some(kind);
        }
        self.cell_param(&strip(self.zonk(inst))).then_some(kind)
    }

    /// After a call of a function declared with slot return `kind` (`ret`: as declared, `inst`:
    /// the call's type): a `-> &mut i32` call is a slot value; a generic one whose `T` is a
    /// struct or collection here is read out of its slot.
    pub(super) fn note_call_slot(&mut self, e: &ast::Expr, kind: Option<bool>, ret: &Ty, inst: &Ty) {
        let r = self.range(e.syntax());
        match (kind, self.call_ret_slot(kind, ret, inst)) {
            (_, Some(false)) => {
                self.slot_values.insert(r);
            }
            (Some(k), None) => {
                self.slot_unwraps.insert(r, k);
            }
            _ => {}
        }
    }

    /// A number, string, bool or `Option`, or (while checking what a generic `-> &mut T`
    /// returns, which is always a slot) a type parameter.
    fn slot_elem(&self, t: &Ty) -> bool {
        self.cellable(t) || (self.slot_param_ok && matches!(self.zonk(t), Ty::Param(_)))
    }

    /// `ret` returned from a function declared `-> &mut T` / `-> Option<&mut T>` (`opt`) whose
    /// referent is a number, string, bool, `Option` or type parameter: kept as a slot.
    pub(super) fn keep_ret_slot(&mut self, ret: &ast::Expr, opt: bool) {
        if !self.ret_slot_param {
            if opt {
                self.keep_opt_slot(ret);
            } else {
                self.keep_slot(ret);
            }
            return;
        }
        self.slot_param_ok = true;
        self.keep_generic_ret(ret, opt);
        self.slot_param_ok = false;
    }

    /// What a generic `-> &mut T` returns is a slot on every path: each branch's slot, or one
    /// holding the value where it isn't a slot (`m.get_mut(k)` of a map; `slot_wraps`), which
    /// writes reach when `T` is a struct or collection, as before.
    fn keep_generic_ret(&mut self, e: &ast::Expr, opt: bool) {
        let e = strip_parens(e);
        match &e {
            ast::Expr::IfExpr(i) => {
                if let Some(b) = i.then_branch() {
                    self.keep_generic_ret(&ast::Expr::BlockExpr(b), opt);
                }
                match i.else_branch() {
                    Some(ast::ElseBranch::Block(b)) => {
                        self.keep_generic_ret(&ast::Expr::BlockExpr(b), opt)
                    }
                    Some(ast::ElseBranch::IfExpr(e)) => {
                        self.keep_generic_ret(&ast::Expr::IfExpr(e), opt)
                    }
                    None => {}
                }
            }
            ast::Expr::MatchExpr(m) => {
                let arms: Vec<ast::Expr> = m
                    .match_arm_list()
                    .into_iter()
                    .flat_map(|l| l.arms())
                    .filter_map(|a| a.expr())
                    .collect();
                for a in arms {
                    self.keep_generic_ret(&a, opt);
                }
            }
            ast::Expr::BlockExpr(b) => {
                if let Some(t) = b.stmt_list().and_then(|l| l.tail_expr()) {
                    self.keep_generic_ret(&t, opt);
                }
            }
            ast::Expr::PathExpr(p) if opt && p.syntax().text() == "None" => {}
            _ => {
                let r = self.range(e.syntax());
                if self.raw.get(&r).is_some_and(|t| self.zonk(t) == Ty::Never) {
                    return;
                }
                let kept = if opt {
                    self.keep_opt_slot(&e)
                } else {
                    self.keep_slot(&e)
                };
                if !kept {
                    self.slot_wraps.insert(r, opt);
                }
            }
        }
    }

    /// Which parameters are written `Option<&mut T>` with `T` a number, string, bool or
    /// `Option`: they hold `null` or a slot.
    pub(super) fn opt_slot_params(&self, f: &ast::Fn, params: &[Ty]) -> Vec<bool> {
        f.param_list()
            .map(|pl| {
                pl.params()
                    .zip(params)
                    .map(|(p, t)| {
                        p.ty().is_some_and(|w| {
                            matches!(w, ast::Type::PathType(_)) && super::written_mut_ref(&w)
                        }) && matches!(self.zonk(t), Ty::Option(inner) | Ty::Result(inner, _) if self.cellable(&inner))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// `e` sits where a `&mut T` value (`T` a number, string, bool or `Option`) is kept rather
    /// than read (`keep_position`): the slot itself is wanted. Marks what codegen needs
    /// (`place_slots` for `&mut s.count`, a box for `&mut local`, `slot_keeps` so a local's slot
    /// is passed on and a slot-valued call isn't read) and returns whether `e` yields a slot.
    /// Walks into `if` / `match` / block tails.
    pub(super) fn keep_slot(&mut self, e: &ast::Expr) -> bool {
        let e = strip_parens(e);
        match &e {
            ast::Expr::RefExpr(r) => {
                if r.mut_token().is_none() && !self.shared_slot_ok {
                    return false;
                }
                let Some(inner) = r.expr() else { return false };
                let inner = strip_parens(&inner);
                // `&mut refs[i]` of a `Vec<&mut i32>`: the item's slot, passed on.
                let ir = self.range(inner.syntax());
                if matches!(inner, ast::Expr::IndexExpr(_)) && self.slot_values.contains(&ir) {
                    self.slot_keeps.insert(ir);
                    return true;
                }
                let Some(t) = self.raw.get(&self.range(inner.syntax())).cloned() else {
                    return false;
                };
                if !self.slot_elem(&t) {
                    return false;
                }
                match &inner {
                    // (`&mut v[a..b]` is a view, not a slot.)
                    ast::Expr::IndexExpr(ix)
                        if matches!(ix.index(), Some(ast::Expr::RangeExpr(_))) =>
                    {
                        false
                    }
                    ast::Expr::FieldExpr(_) | ast::Expr::IndexExpr(_) => {
                        let rr = self.range(r.syntax());
                        self.place_slots.insert(rr);
                        true
                    }
                    // `&mut x` of a local: its box (a slot over it); `&mut r` / `&mut *r` of a
                    // `&mut` local: its slot or cell.
                    ast::Expr::PathExpr(p) => self.keep_local_ref(r, p),
                    ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(UnaryOp::Deref) => {
                        match pe.expr().map(|x| strip_parens(&x)) {
                            Some(ast::Expr::PathExpr(p)) => self.keep_local_ref(r, &p),
                            // `&mut *self.p` with `p: *mut i32`: the cell or slot it holds.
                            Some(x) if self.is_ptr(&x) => {
                                // (A pointer field is a slot, not read through `[1]`.)
                                if matches!(x, ast::Expr::FieldExpr(_)) {
                                    let xr = self.range(x.syntax());
                                    self.slot_keeps.insert(xr);
                                }
                                let rr = self.range(r.syntax());
                                self.slot_keeps.insert(rr);
                                true
                            }
                            _ => false,
                        }
                    }
                    _ => false,
                }
            }
            // A `&mut` local passed on as the `&mut` itself (`return r`, `W { n: r }`, `q = r`).
            ast::Expr::PathExpr(p) => {
                if self.is_ref_local(&e) {
                    let pr = self.range(p.syntax());
                    self.slot_keeps.insert(pr);
                    true
                } else {
                    false
                }
            }
            // A call returning a slot, `o.unwrap()` of an `Option<&mut i32>` value, a `&mut i32`
            // field, an item of a `Vec<&mut i32>`: kept as is (not read through `[1]`).
            ast::Expr::CallExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::FieldExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::TryExpr(_) => {
                let r = self.range(e.syntax());
                let slot = self.slot_values.contains(&r)
                    || self.value_slot_shape(&e) == Some(SlotShape::Slot)
                    || self.fn_ret_slot(&e) == Some(false);
                if slot {
                    self.slot_keeps.insert(r);
                }
                slot
            }
            ast::Expr::IfExpr(i) => {
                let mut any = false;
                if let Some(b) = i.then_branch() {
                    any |= self.keep_arm_slot(&ast::Expr::BlockExpr(b));
                }
                match i.else_branch() {
                    Some(ast::ElseBranch::Block(b)) => any |= self.keep_arm_slot(&ast::Expr::BlockExpr(b)),
                    Some(ast::ElseBranch::IfExpr(e)) => any |= self.keep_slot(&ast::Expr::IfExpr(e)),
                    None => {}
                }
                any
            }
            ast::Expr::MatchExpr(m) => {
                let arms: Vec<ast::Expr> = m
                    .match_arm_list()
                    .into_iter()
                    .flat_map(|l| l.arms())
                    .filter_map(|a| a.expr())
                    .collect();
                let mut any = false;
                for a in arms {
                    any |= self.keep_arm_slot(&a);
                }
                any
            }
            ast::Expr::BlockExpr(b) => match b.stmt_list().and_then(|l| l.tail_expr()) {
                Some(t) => self.keep_slot(&t),
                None => false,
            },
            _ => false,
        }
    }

    /// An `if` / `match` arm kept as a slot (`keep_slot`). Beside what `keep_slot` takes: the
    /// arm's own binding aliasing a place (`Some(t) => t` with `o.as_mut()` matched, `t` being
    /// `o[0]`), and `o.insert(x)` / `o.get_or_insert(x)` of an `Option` (`place_cells`).
    fn keep_arm_slot(&mut self, e: &ast::Expr) -> bool {
        let mut tail = strip_parens(e);
        while let ast::Expr::BlockExpr(b) = &tail
            && let Some(t) = b.stmt_list().and_then(|l| l.tail_expr())
        {
            tail = strip_parens(&t);
        }
        match &tail {
            ast::Expr::PathExpr(p)
                if !self.is_ref_local(&tail)
                    && self
                        .raw
                        .get(&self.range(p.syntax()))
                        .is_some_and(|t| self.slot_elem(&self.zonk(t)))
                    && self.place_alias_arm(p) =>
            {
                let r = self.range(p.syntax());
                self.place_cells.insert(r, false);
                true
            }
            ast::Expr::MethodCallExpr(m)
                if m.name_ref().is_some_and(|n| {
                    matches!(
                        n.text(),
                        "insert" | "get_or_insert" | "get_or_insert_with" | "get_or_insert_default"
                    )
                }) && m.receiver().is_some_and(|r| {
                    is_place_expr(&strip_parens(&r))
                        && self
                            .raw
                            .get(&self.range(r.syntax()))
                            .is_some_and(|t| matches!(self.zonk(t), Ty::Option(p) if self.slot_elem(&p)))
                }) =>
            {
                let r = self.range(m.syntax());
                self.place_cells.insert(r, true);
                true
            }
            _ => self.keep_slot(e),
        }
    }

    /// `p`, an arm's value, is a binding of that arm's pattern that aliases the matched place
    /// (`mut_bindings`): the `t` of `Some(t) => t` / `if let Some(t) = o.as_mut() { t }`.
    pub(super) fn place_alias_arm(&self, p: &ast::PathExpr) -> bool {
        let Some(n) = p.path().and_then(|p| p.as_single_name_ref()) else {
            return false;
        };
        let pat = p.syntax().ancestors().find_map(|a| {
            if let Some(arm) = ast::MatchArm::cast(a.clone()) {
                return Some(arm.pat());
            }
            let i = ast::IfExpr::cast(a)?;
            let inside = i.then_branch().is_some_and(|b| b.syntax().text_range().contains_range(p.syntax().text_range()));
            match i.condition() {
                Some(ast::Expr::LetExpr(l)) if inside => Some(l.pat()),
                _ => None,
            }
        });
        let Some(Some(pat)) = pat else { return false };
        pat.syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .filter_map(|ip| ip.name())
            .find(|m| m.text() == n.text())
            .is_some_and(|m| self.mut_bindings.contains(&self.range(m.syntax())))
    }

    /// `&mut x` (`r`: the `&mut`, `p`: `x`) kept as a slot: a plain local goes into a box, which
    /// codegen hands out as a slot over it; a `&mut` local's slot or cell is passed on.
    fn keep_local_ref(&mut self, r: &ast::RefExpr, p: &ast::PathExpr) -> bool {
        let Some(name) = p.path().and_then(|p| p.as_single_name_ref()) else {
            return false;
        };
        let Some(local) = self.lookup(name.text().to_string().as_str()).cloned() else {
            return false;
        };
        if local.reference == Some(true) {
            let pr = self.range(p.syntax());
            self.slot_keeps.insert(pr);
        } else {
            self.box_if_needed(&ast::Expr::PathExpr(p.clone()));
        }
        let rr = self.range(r.syntax());
        self.slot_keeps.insert(rr);
        true
    }

    /// A local holding a `&mut` to a number, string, bool or `Option` (a slot or a cell).
    pub(super) fn is_ref_local(&self, e: &ast::Expr) -> bool {
        let ast::Expr::PathExpr(p) = strip_parens(e) else {
            return false;
        };
        let Some(name) = p.path().and_then(|p| p.as_single_name_ref()) else {
            return false;
        };
        self.lookup(name.text().to_string().as_str())
            .is_some_and(|l| {
                l.reference == Some(true)
                    && (self.cellable(&l.ty)
                        // A `&mut T` parameter: a cell.
                        || self.slot_elem(&l.ty) && l.decl.is_some_and(|d| self.boxed.contains(&d)))
            })
    }

    /// `e` sits where an `Option<&mut T>` value is kept: `Some(&mut place)`, `place.as_mut()`,
    /// a `get_mut`-style call, a call of one of the file's functions returning one, a local
    /// holding one, or `if` / `match` / blocks of those. Marks what codegen needs and returns
    /// whether `e` yields `null` or a slot. (`None` alone is nothing to mark: false.)
    pub(super) fn keep_opt_slot(&mut self, e: &ast::Expr) -> bool {
        let e = strip_parens(e);
        match &e {
            ast::Expr::CallExpr(c) => {
                // (`Ok(&mut x)` for a `Result<&mut i32, E>`: `Ok` of the slot.)
                // (`Ok::<&mut i32, u8>(..)` too.)
                if let Some(ast::Expr::PathExpr(p)) = c.expr()
                    && let Some(path) = p.path()
                    && path.qualifier().is_none()
                    && path
                        .segment()
                        .and_then(|s| s.name_ref())
                        .is_some_and(|n| matches!(n.text().to_string().as_str(), "Some" | "Ok"))
                    && let Some(a) = c.arg_list().and_then(|l| l.args().next())
                {
                    return self.keep_slot(&a);
                }
                self.fn_ret_slot(&e) == Some(true)
            }
            ast::Expr::PathExpr(_) => {
                self.option_slot_shape(&e).is_some() || self.result_slot_local(&e).is_some()
            }
            ast::Expr::MethodCallExpr(m) => {
                let name = m.name_ref().map(|n| n.text().to_string()).unwrap_or_default();
                if matches!(name.as_str(), "as_mut" | "as_deref_mut") && self.as_mut_of_place(&e) {
                    return self.mark_as_mut_slot_kept(m);
                }
                // `v.first_mut()` of a `Vec<T>` returned from a generic `-> Option<&mut T>`.
                if self.slot_param_ok
                    && matches!(name.as_str(), "get_mut" | "first_mut" | "last_mut")
                    && let Some(r) = m.receiver()
                    && let Some(t) = self.raw.get(&self.range(r.syntax()))
                    && matches!(self.zonk(t), Ty::Vec(el) if matches!(*el, Ty::Param(_)))
                {
                    let r = self.range(m.syntax());
                    self.slot_calls.insert(r);
                    return true;
                }
                // `o.as_mut().filter(..)`: the same `Option<&mut T>`, handed on.
                if matches!(name.as_str(), "filter" | "inspect" | "take_if")
                    && let Some(r) = m.receiver()
                {
                    return self.keep_opt_slot(&r);
                }
                // `m.get_mut(k).ok_or(e)` returned as a `Result<&mut i32, E>`: `Ok` of the slot.
                if matches!(name.as_str(), "ok_or" | "ok_or_else")
                    && let Some(r) = m.receiver()
                    && let ast::Expr::MethodCallExpr(x) = strip_parens(&r)
                    && self.slot_calls.contains(&self.range(x.syntax()))
                {
                    return true;
                }
                self.option_slot_shape(&e) == Some(SlotShape::Slot)
            }
            ast::Expr::IfExpr(i) => {
                let mut any = false;
                if let Some(b) = i.then_branch() {
                    any |= self.keep_opt_slot(&ast::Expr::BlockExpr(b));
                }
                match i.else_branch() {
                    Some(ast::ElseBranch::Block(b)) => {
                        any |= self.keep_opt_slot(&ast::Expr::BlockExpr(b))
                    }
                    Some(ast::ElseBranch::IfExpr(e)) => {
                        any |= self.keep_opt_slot(&ast::Expr::IfExpr(e))
                    }
                    None => {}
                }
                any
            }
            ast::Expr::MatchExpr(m) => {
                let arms: Vec<ast::Expr> = m
                    .match_arm_list()
                    .into_iter()
                    .flat_map(|l| l.arms())
                    .filter_map(|a| a.expr())
                    .collect();
                let mut any = false;
                for a in arms {
                    any |= self.keep_opt_slot(&a);
                }
                any
            }
            ast::Expr::BlockExpr(b) => match b.stmt_list().and_then(|l| l.tail_expr()) {
                Some(t) => self.keep_opt_slot(&t),
                None => false,
            },
            _ => false,
        }
    }

    /// `place.as_mut()` of an `Option` of a number, string or bool, kept as an
    /// `Option<&mut T>` value: `κσ.$optSlot` over the place (a local's needs the local boxed).
    fn mark_as_mut_slot_kept(&mut self, m: &ast::MethodCallExpr) -> bool {
        let Some(recv) = m.receiver() else { return false };
        let recv = strip_parens(&recv);
        let Some(t) = self.raw.get(&self.range(recv.syntax())).cloned() else {
            return false;
        };
        let Ty::Option(inner) = self.zonk(&t) else {
            return false;
        };
        if !self.prim(&self.zonk(&inner)) || !is_place_expr(&recv) {
            return false;
        }
        if matches!(recv, ast::Expr::PathExpr(_)) {
            self.box_if_needed(&recv);
        }
        let r = self.range(m.syntax());
        self.slot_calls.insert(r);
        true
    }

    /// What a call of one of the file's functions or methods returns, by its declared type:
    /// `Some(false)` for `-> &mut i32` (a slot), `Some(true)` for `-> Option<&mut i32>`.
    pub(super) fn fn_ret_slot(&self, e: &ast::Expr) -> Option<bool> {
        match strip_parens(e) {
            ast::Expr::CallExpr(c) => {
                if let Some(sig) = self.assoc_call_sig(&c) {
                    let inst = self.raw.get(&self.range(c.syntax())).unwrap_or(&Ty::Unknown);
                    return self.call_ret_slot(sig.ret_slot, &sig.ret, inst);
                }
                let ast::Expr::PathExpr(p) = c.expr()? else {
                    return None;
                };
                let name = p.path()?.as_single_name_ref()?.text().to_string();
                let sig = self.fns.get(name.as_str())?;
                let inst = self.raw.get(&self.range(c.syntax())).unwrap_or(&Ty::Unknown);
                self.call_ret_slot(sig.ret_slot, &sig.ret, inst)
            }
            ast::Expr::MethodCallExpr(m) => {
                let recv = m.receiver()?;
                let rt = self.raw.get(&self.range(recv.syntax()))?;
                let Ty::Adt(adt, _) = self.zonk(rt) else {
                    return None;
                };
                let name = m.name_ref()?.text().to_string();
                let sig = self.adts.method(&adt, &name)?;
                let inst = self.raw.get(&self.range(m.syntax())).unwrap_or(&Ty::Unknown);
                self.call_ret_slot(sig.ret_slot, &sig.ret, inst)
            }
            _ => None,
        }
    }

    /// The signature of the file's associated function or method that a path call names
    /// (`Bx::get(&mut b)`, `Self::at(this, 0)`).
    pub(super) fn assoc_call_sig(&self, c: &ast::CallExpr) -> Option<&crate::adt::Method> {
        let ast::Expr::PathExpr(p) = c.expr()? else {
            return None;
        };
        let segs = super::adt_check::path_segs(p.path());
        if segs.len() < 2 {
            return None;
        }
        match self.resolve(&segs)? {
            crate::adt::Resolved::Assoc(adt, m) => self.adts.method(&adt, &m),
            _ => None,
        }
    }

    /// Whether assigning to `e` goes through a `*` of a slot-valued expression (`*w.n += 1` with
    /// `n: &mut i32`, `*s.at(i) = 0`): a write through the reference, which needs no `mut`.
    pub(super) fn through_slot(&self, e: &ast::Expr) -> bool {
        let mut cur = strip_parens(e);
        loop {
            cur = match &cur {
                ast::Expr::PrefixExpr(p) if p.op_kind() == Some(UnaryOp::Deref) => {
                    let Some(inner) = p.expr() else { return false };
                    let inner = strip_parens(&inner);
                    if self.slot_values.contains(&self.range(inner.syntax())) {
                        return true;
                    }
                    inner
                }
                ast::Expr::FieldExpr(f) => match f.expr() {
                    Some(b) => strip_parens(&b),
                    None => return false,
                },
                ast::Expr::IndexExpr(ix) => match ix.base() {
                    Some(b) => strip_parens(&b),
                    None => return false,
                },
                _ => return false,
            };
        }
    }

    /// `v.iter_mut()` of numbers, strings or bools (element type `elem`): a slot iterator unless
    /// it's looped over by index.
    pub(super) fn note_iter_mut(&mut self, m: &ast::MethodCallExpr, elem: &Ty) {
        let z = self.zonk(elem);
        if self.prim(&z) && !iter_mut_indexed(m) {
            let r = self.range(m.syntax());
            self.slot_calls.insert(r);
        }
    }

    /// `map.values_mut()` / `map.iter_mut()` of numbers, strings or bools (value type `v`): a slot
    /// iterator (`κσ.$mapMutSlots`) unless a `for` loop iterates it directly.
    pub(super) fn note_map_iter_mut(&mut self, m: &ast::MethodCallExpr, v: &Ty) {
        let mut n = m.syntax().clone();
        while let Some(p) = n
            .parent()
            .filter(|p| p.kind() == ra_ap_syntax::SyntaxKind::PAREN_EXPR)
        {
            n = p;
        }
        let for_iterable = n
            .parent()
            .and_then(ast::ForExpr::cast)
            .and_then(|f| f.iterable())
            .is_some_and(|it| it.syntax() == &n);
        if self.prim(&self.zonk(v)) && !for_iterable {
            let r = self.range(m.syntax());
            self.slot_calls.insert(r);
        }
    }

    /// The slot shape of the items of iterator expression `e`, if any hold slots.
    pub(super) fn iter_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        // `&m` / `&mut m` / `m` of a map of slots: `(k, slot)` items.
        if self.map_of_slots(e) {
            return Some(SlotShape::Tuple(vec![None, Some(SlotShape::Slot)]));
        }
        match strip_parens(e) {
            ast::Expr::MethodCallExpr(m) => {
                let name = m.name_ref()?.text().to_string();
                let recv = m.receiver()?;
                // A map of slots: its values are the slots themselves.
                if self.map_of_slots(&recv) {
                    return match name.as_str() {
                        "values" | "values_mut" | "into_values" => Some(SlotShape::Slot),
                        "iter" | "iter_mut" | "into_iter" | "drain" => {
                            Some(SlotShape::Tuple(vec![None, Some(SlotShape::Slot)]))
                        }
                        _ => None,
                    };
                }
                match name.as_str() {
                    // A map's `iter_mut()` yields `(k, slot)`.
                    "iter_mut" | "range_mut" if self.slot_calls.contains(&self.range(m.syntax())) => {
                        let map = self.raw.get(&self.range(recv.syntax())).is_some_and(|t| {
                            match self.zonk(t) {
                                Ty::Map(..) => true,
                                // (`BTreeMap`, `IndexMap`: a map underneath.)
                                Ty::Coll(_, view) => matches!(*view, Ty::Map(..)),
                                _ => false,
                            }
                        });
                        Some(if map {
                            SlotShape::Tuple(vec![None, Some(SlotShape::Slot)])
                        } else {
                            SlotShape::Slot
                        })
                    }
                    "values_mut" if self.slot_calls.contains(&self.range(m.syntax())) => {
                        Some(SlotShape::Slot)
                    }
                    // (`for v in map.values_mut()` writes through the map's own slots.)
                    "values_mut" => None,
                    // `r.into_iter()` of a `Result` holding `Ok(slot)`.
                    "into_iter" if self.result_slot_expr(&recv) => Some(SlotShape::Slot),
                    // A collected `Vec<&mut T>`.
                    // (`(&mut s).into_iter()` of your `impl IntoIterator for &mut S`.)
                    "into_iter" if matches!(strip_parens(&recv), ast::Expr::RefExpr(_)) => {
                        self.iter_slot_shape(&recv)
                    }
                    "iter" | "iter_mut" | "into_iter" => self.vec_slot_shape(&recv),
                    "skip" | "take" | "rev" | "step_by" | "peekable" | "by_ref" | "fuse"
                    | "cycle" | "filter" | "skip_while" | "take_while" | "inspect" => {
                        self.iter_slot_shape(&recv)
                    }
                    // `rows.iter_mut().flat_map(|row| row.iter_mut())`: the closure's slots.
                    "flat_map" => {
                        let arg = m.arg_list()?.args().next()?;
                        let ast::Expr::ClosureExpr(c) = strip_parens(&arg) else {
                            return None;
                        };
                        let mut body = c.body()?;
                        while let ast::Expr::BlockExpr(b) = &body {
                            body = b.tail_expr()?;
                        }
                        self.iter_slot_shape(&body)
                    }
                    "enumerate" => Some(SlotShape::Tuple(vec![
                        None,
                        Some(self.iter_slot_shape(&recv)?),
                    ])),
                    "zip" => {
                        let a = self.iter_slot_shape(&recv);
                        let b = m.arg_list().and_then(|l| l.args().next()).and_then(|x| {
                            self.iter_slot_shape(&x).or_else(|| self.vec_slot_shape(&x))
                        });
                        (a.is_some() || b.is_some()).then(|| SlotShape::Tuple(vec![a, b]))
                    }
                    _ => self.returned_slots(e),
                }
            }
            ast::Expr::PathExpr(p) => {
                let n = p.path()?.as_single_name_ref()?.text().to_string();
                match self.slot_locals.get(&n) {
                    Some((false, s)) => Some(s.clone()),
                    Some(_) => None,
                    // A parameter: `it: impl Iterator<Item = &mut i32>`.
                    None => self.returned_slots(e),
                }
            }
            ast::Expr::RefExpr(r) => self.vec_slot_shape(&r.expr()?).or_else(|| {
                // `&mut s` with your `impl IntoIterator for &'a mut S { type Item = &'a mut u8 }`:
                // its `into_iter()` hands on the slots of the `iter_mut()` it returns.
                r.mut_token()?;
                let t = self.raw.get(&self.range(r.expr()?.syntax()))?;
                let Ty::Adt(n, targs) = self.zonk(t) else { return None };
                if !(self.adts.into_iters.contains(&n) && self.adts.iter_mut_items.contains(&n)) {
                    return None;
                }
                let map = self.adt_subst(&n, &targs);
                let item = super::generic::subst(&self.adts.iter_items[&n], &map);
                self.prim(&item).then_some(SlotShape::Slot)
            }),
            // A call, or a field holding one (`self.it.next()`).
            _ => self.returned_slots(e),
        }
    }

    /// A `&mut` iterator over numbers, strings or bools that comes from elsewhere: a call
    /// returning one (`-> impl Iterator<Item = &mut i32>`, `-> slice::IterMut<'_, String>`), a
    /// parameter or a field. It was made as a slot iterator (`v.iter_mut()` that isn't looped over
    /// by index), so the items are slots.
    fn returned_slots(&self, e: &ast::Expr) -> Option<SlotShape> {
        let t = self.raw.get(&self.range(e.syntax()))?;
        match self.zonk(t) {
            Ty::Iter {
                elem,
                mutable: true,
            } if self.prim(&elem) => Some(SlotShape::Slot),
            // `-> impl Iterator<Item = (usize, &mut u8)>`: the call's items hold slots where
            // the declared type says.
            Ty::Iter {
                elem,
                mutable: true,
            } if matches!(*elem, Ty::Tuple(_)) => {
                let key = match strip_parens(e) {
                    ast::Expr::CallExpr(c) => match c.expr()? {
                        ast::Expr::PathExpr(p) => p.path()?.as_single_name_ref()?.text().to_string(),
                        _ => return None,
                    },
                    ast::Expr::MethodCallExpr(m) => {
                        let rt = self.raw.get(&self.range(m.receiver()?.syntax()))?;
                        let Ty::Adt(adt, _) = self.zonk(rt) else {
                            return None;
                        };
                        format!("{adt}::{}", m.name_ref()?.text())
                    }
                    _ => return None,
                };
                self.ret_item_slots.get(&key).cloned()
            }
            // Your own iterator with `type Item = &'a mut T` (`for w in self.words_mut()`): its
            // `next()` hands on the slots of the `iter_mut()` it wraps.
            Ty::Adt(n, targs) if self.adts.iter_mut_items.contains(&n) => {
                let map = self.adt_subst(&n, &targs);
                let item = super::generic::subst(&self.adts.iter_items[&n], &map);
                self.prim(&item).then_some(SlotShape::Slot)
            }
            _ => None,
        }
    }

    /// `f` declared `-> impl Iterator<Item = (usize, &mut T)>` with `T` a number, string, bool
    /// or `Option`: its items' slot shape, under `key` (`returned_slots`).
    pub(super) fn note_ret_item_slots(&mut self, f: &ast::Fn, key: String) {
        use ra_ap_syntax::ast::HasGenericArgs;
        let Some(mut ret) = f.ret_type().and_then(|r| r.ty()) else {
            return;
        };
        // `-> Vec<(u8, &mut i32)>`: the returned Vec's items' slots.
        if let Some(shape) = self.written_slot_shape(&ret) {
            self.ret_vec_slots.insert(key, shape);
            return;
        }
        // `-> (u8, &mut i32)`: the returned tuple's slots.
        if let ast::Type::TupleType(_) = &ret
            && let Some(shape) = self.written_slot_elem(&ret)
        {
            self.ret_tuple_slots.insert(key, shape);
            return;
        }
        // `Box<dyn Iterator<..>>`
        if let ast::Type::PathType(p) = &ret
            && let Some(seg) = p.path().and_then(|p| p.segment())
            && seg.name_ref().is_some_and(|n| n.text() == "Box")
            && let Some(ast::GenericArg::TypeArg(a)) =
                seg.generic_arg_list().and_then(|l| l.generic_args().next())
            && let Some(t) = a.ty()
        {
            ret = t;
        }
        let item = super::iterator_item(&ret);
        if let Some(Some(t @ ast::Type::TupleType(_))) = item
            && let Some(shape) = self.written_slot_elem(&t)
        {
            self.ret_item_slots.insert(key, shape);
        }
    }

    /// What a `for` loop over `e` binds: a slot iterator's items, or a collected `Vec<&mut T>`'s.
    pub(super) fn for_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        // (`for v in r` of a `Result` holding `Ok(slot)`: the slot, if any.)
        if self.result_slot_expr(e) {
            return Some(SlotShape::Slot);
        }
        self.iter_slot_shape(e).or_else(|| self.vec_slot_shape(e))
    }

    /// The item shape of a local Vec collected from a slot iterator (`refs`, `&mut refs`).
    pub(super) fn vec_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        match strip_parens(e) {
            ast::Expr::PathExpr(p) => {
                let n = p.path()?.as_single_name_ref()?.text().to_string();
                match self.slot_locals.get(&n)? {
                    (true, s) => Some(s.clone()),
                    _ => None,
                }
            }
            ast::Expr::RefExpr(r) => self.vec_slot_shape(&r.expr()?),
            // `s.v` with `v: Vec<(u8, &'a mut i32)>` (a struct's field, or a tuple struct's `.0`).
            ast::Expr::FieldExpr(f) => {
                let name = f.name_ref()?.text().to_string();
                let rt = self.raw.get(&self.range(f.expr()?.syntax()))?;
                let Ty::Adt(adt, _) = self.zonk(rt) else { return None };
                self.vec_slot_fields.get(&(adt, name)).cloned()
            }
            // `pairs(&mut x, &mut y)` with `fn pairs(..) -> Vec<(u8, &mut i32)>`.
            e @ (ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)) => {
                self.ret_vec_slots.get(&self.call_key(&e)?).cloned()
            }
            _ => None,
        }
    }

    /// The key a call's function or method is recorded under (`ret_item_slots`): its name, or
    /// `Adt::name` for a method.
    fn call_key(&self, e: &ast::Expr) -> Option<String> {
        match strip_parens(e) {
            ast::Expr::CallExpr(c) => match c.expr()? {
                ast::Expr::PathExpr(p) => {
                    let path = p.path()?;
                    match path.qualifier() {
                        None => Some(path.segment()?.name_ref()?.text().to_string()),
                        Some(q) => Some(format!("{}::{}", q.syntax().text(), path.segment()?.name_ref()?.text())),
                    }
                }
                _ => None,
            },
            ast::Expr::MethodCallExpr(m) => {
                let rt = self.raw.get(&self.range(m.receiver()?.syntax()))?;
                let Ty::Adt(adt, _) = self.zonk(rt) else {
                    return None;
                };
                Some(format!("{adt}::{}", m.name_ref()?.text()))
            }
            _ => None,
        }
    }

    /// What a function declared `-> Vec<(u8, &mut i32)>` returns: a literal keeps its `&mut`s as
    /// slots, a Vec already holding slots goes as it is, and any other Vec is wrapped (copies).
    pub(super) fn keep_ret_vec(&mut self, e: &ast::Expr, shape: &SlotShape) {
        self.note_slot_chain_source(e, shape);
        self.note_slot_field_vec(Ok(e), e.syntax(), shape);
    }

    /// `tagged[i]` / `&tagged[i]` / `&mut tagged[i]` of a `Vec<(usize, &mut i32)>` of slots: the
    /// index expression and the item's shape.
    pub(super) fn slot_tuple_item(&self, e: &ast::Expr) -> Option<(ast::IndexExpr, SlotShape)> {
        match strip_parens(e) {
            ast::Expr::RefExpr(r) => self.slot_tuple_item(&r.expr()?),
            ast::Expr::IndexExpr(ix) => match self.vec_slot_shape(&ix.base()?)? {
                s @ SlotShape::Tuple(_) => Some((ix, s)),
                SlotShape::Slot => None,
            },
            _ => None,
        }
    }

    /// `v.push(t)` into a local Vec not known to hold slots, `t` a local holding a tuple item with
    /// slots in it (`let t = &mut rs[1];` of a `Vec<(usize, &mut i32)>` of slots): the item
    /// goes as it is, so `v` is a Vec of them from here (`*v[0].1 += 5` writes `w[1]`).
    pub(super) fn note_slot_item_push(&mut self, recv: &ast::Expr, a: &ast::Expr) {
        let name_of = |e: &ast::Expr| match strip_parens(e) {
            ast::Expr::PathExpr(p) => {
                p.path().and_then(|p| p.as_single_name_ref()).map(|n| n.text().to_string())
            }
            _ => None,
        };
        let Some(v) = name_of(recv) else { return };
        let Some(t) = name_of(a) else { return };
        if self.slot_locals.contains_key(&v) {
            return;
        }
        if let Some(s @ SlotShape::Tuple(_)) = self.slot_items.get(&t).cloned() {
            self.slot_locals.insert(v, (true, s));
        }
    }

    /// `{:?}` of a whole value holding slots: a Vec of them (`refs`, `&tagged`), an item of one
    /// (`tagged[1]`) or a local holding an item (`t` of `for t in &tagged`). Marks it to be
    /// copied out (`slot_reads`).
    pub(super) fn note_slot_read(&mut self, e: &ast::Expr) {
        let js = if let Some((ix, s)) = self.slot_tuple_item(e) {
            let r = self.range(ix.syntax());
            self.whole_slot_items.insert(r);
            s.js()
        } else if let Some(s) = self.vec_slot_shape(e) {
            format!("{{e: {}}}", s.js())
        } else if self.map_of_slots(e) {
            // (A map of slots: a copy with its values read.)
            format!("{{m: {}}}", SlotShape::Slot.js())
        } else if let ast::Expr::PathExpr(p) = strip_parens(e)
            && let Some(n) = p.path().and_then(|p| p.as_single_name_ref())
            && let Some(js) = self.local_slot_read(n.text().to_string().as_str())
        {
            js
        } else if let ast::Expr::MethodCallExpr(m) = strip_parens(e)
            && m.name_ref().is_some_and(|x| x.text() == "ok")
            && let Some(s) = self.option_slot_shape(e)
        {
            // (`r.ok()` of a kept `Result` holding `Ok(slot)`: `None`, or the value read.)
            format!("{{o: {}}}", s.js())
        } else if let ast::Expr::MethodCallExpr(m) = strip_parens(e)
            && m.name_ref().is_some_and(|x| {
                matches!(x.text().to_string().as_str(), "or" | "or_else" | "map_err" | "inspect" | "inspect_err")
            })
            && self.result_slot_expr(e)
        {
            // (`r.or(Err(1))` of one: the error, or `Ok` of the value read.)
            format!("{{r: {}}}", SlotShape::Slot.js())
        } else if let ast::Expr::FieldExpr(_) = strip_parens(e)
            && let Some(s @ SlotShape::Tuple(_)) = self.tuple_slot_shape(e)
        {
            // (`t.0` of `let t = (&mut tagged[1], 2);`: the item, its slots read.)
            s.js()
        } else {
            return;
        };
        let r = self.range(e.syntax());
        self.slot_reads.insert(r, js);
    }

    /// The `κσ.$readSlots` shape of a local holding a Vec of slots, an item of one or an `Option`
    /// of a slot.
    pub(super) fn local_slot_read(&self, name: &str) -> Option<String> {
        match self.slot_locals.get(name) {
            Some((true, s)) => Some(format!("{{e: {}}}", s.js())),
            // A kept `Option` of a slot (`let o = m.get_mut(k);`): `None`, or the value read.
            _ if let Some(s) = self.slot_options.get(name) => Some(format!("{{o: {}}}", s.js())),
            // A kept `Result` of one (`let r = m.get_mut(k).ok_or(e);`): the error, or `Ok` of
            // the value read.
            _ if let Some(s) = self.slot_results.get(name) => Some(format!("{{r: {}}}", s.js())),
            // A struct whose generic fields hold slots: a copy with those fields read.
            _ if let Some(fs) = self.slot_struct_locals.get(name) => {
                let fs: Vec<String> =
                    fs.iter().map(|(js, s)| format!("{js:?}: {}", s.js())).collect();
                Some(format!("{{f: {{{}}}}}", fs.join(", ")))
            }
            _ => self.slot_items.get(name).map(SlotShape::js),
        }
    }

    /// A use of a local holding `m.get_mut(k).ok_or(e)`: `r?`, `r.unwrap()` / `expect`,
    /// `r.is_ok()` / `is_err()`, or matched (`match r` / `if let Ok(v) = r`); anything else would
    /// see the slot, so it's an error. (Printed, `println!("{:?}", r)`, it's read (`slot_reads`);
    /// passed to a `Result<&mut i32, E>` parameter, `finish_slot_args` takes the error back.)
    pub(super) fn check_slot_result_use(&mut self, p: &ast::PathExpr) {
        let Some(name) = p.path().and_then(|p| p.as_single_name_ref()) else {
            return;
        };
        if !self
            .slot_results
            .contains_key(name.text().to_string().as_str())
        {
            return;
        }
        let mut n = p.syntax().clone();
        let ok = loop {
            while let Some(up) = n.parent().filter(|x| x.kind() == SyntaxKind::PAREN_EXPR) {
                n = up;
            }
            if self.slot_reads.contains_key(&self.range(&n)) {
                return;
            }
            // `r.map_err(f)` / `r.inspect(f)` hand the same `Ok(slot)` on: check their use.
            if let Some(m) = n.parent().and_then(ast::MethodCallExpr::cast)
                && m.receiver().is_some_and(|r| r.syntax() == &n)
                && m.name_ref()
                    .is_some_and(|x| matches!(x.text().to_string().as_str(), "map_err" | "inspect" | "inspect_err"))
            {
                n = m.syntax().clone();
                continue;
            }
            // `r.or(Ok(&mut spare))` / `r.or_else(..)`: `Ok(slot)` or the other `Result`, whose
            // `Ok` is a slot too (`result_method`): check its use.
            if let Some(m) = n.parent().and_then(ast::MethodCallExpr::cast)
                && m.receiver().is_some_and(|r| r.syntax() == &n)
                && m.name_ref().is_some_and(|x| matches!(x.text(), "or" | "or_else"))
            {
                n = m.syntax().clone();
                continue;
            }
            // `for v in r`: the slot, if any (`for_slot_shape`).
            if let Some(f) = n.parent().and_then(ast::ForExpr::cast)
                && f.iterable().is_some_and(|i| i.syntax() == &n)
            {
                return;
            }
            // `r.copied()` / `r.cloned()`: `Ok` of the value read; `r.iter()`: the value read,
            // all a `&&mut i32` can see.
            if let Some(m) = n.parent().and_then(ast::MethodCallExpr::cast)
                && m.receiver().is_some_and(|r| r.syntax() == &n)
                && m.name_ref().is_some_and(|x| matches!(x.text(), "copied" | "cloned" | "iter"))
            {
                let r = self.range(&n);
                self.slot_reads.insert(r, format!("{{r: {}}}", SlotShape::Slot.js()));
                return;
            }
            // (A macro argument, `println!("{:?}", r)`, has no parent: not one of those.)
            break n.parent().is_some_and(|parent| match parent.kind() {
                SyntaxKind::TRY_EXPR | SyntaxKind::MATCH_EXPR | SyntaxKind::LET_EXPR => true,
                // (`let r2 = r.or(Err(1));` keeps it too: `note_slot_let`.)
                SyntaxKind::LET_STMT => ast::LetStmt::cast(parent.clone()).is_some_and(|l| {
                    l.let_else().is_some()
                        || (matches!(l.pat(), Some(ast::Pat::IdentPat(_)))
                            && l.initializer().is_some_and(|i| i.syntax() == &n))
                }),
                SyntaxKind::METHOD_CALL_EXPR => ast::MethodCallExpr::cast(parent).is_some_and(|m| {
                    m.receiver().is_some_and(|r| r.syntax() == &n)
                        && m.name_ref().is_some_and(|x| {
                            matches!(
                                x.text().to_string().as_str(),
                                "unwrap" | "expect" | "is_ok" | "is_err" | "is_err_and"
                                    // (The default is a slot too; `ok()` is an `Option` of
                                    // the slot; the error is read.)
                                    | "unwrap_or" | "unwrap_or_else" | "ok" | "err" | "unwrap_err"
                                    | "expect_err" | "map_or" | "map_or_else"
                                    // (The closure's parameter binds the slot, as for an
                                    // `Option` of one.)
                                    | "map" | "and_then" | "is_ok_and"
                                    // (The other `Result`; an iterator of the slot.)
                                    | "and" | "into_iter"
                            )
                        })
                }),
                _ => false,
            });
        };
        if !ok {
            let msg = format!(
                "a `Result` of `get_mut` over numbers, strings or bools kept in a local is only matched (`if let Ok(v) = {n}`), `?`-ed or unwrapped here",
                n = name.text()
            );
            self.error(p.syntax(), msg);
        }
    }

    /// A local holding `Ok(slot)` or an error (`let r = m.get_mut(k).ok_or(e);`): the slot's shape.
    pub(super) fn result_slot_local(&self, e: &ast::Expr) -> Option<SlotShape> {
        let ast::Expr::PathExpr(p) = strip_parens(e) else {
            return None;
        };
        let n = p.path()?.as_single_name_ref()?.text().to_string();
        self.slot_results.get(&n).cloned()
    }

    /// A `Result` holding `Ok(slot)` or an error: a local holding `m.get_mut(k).ok_or(e)`, or a
    /// call of one of your functions declared `-> Result<&mut i32, E>`.
    pub(super) fn result_slot_expr(&self, e: &ast::Expr) -> bool {
        // (`r.map_err(f)` / `r.inspect(f)` of one hand the same `Ok(slot)` on.)
        if let ast::Expr::MethodCallExpr(m) = strip_parens(e)
            && m.name_ref()
                .is_some_and(|x| matches!(x.text().to_string().as_str(), "map_err" | "inspect" | "inspect_err" | "or" | "or_else"))
            && let Some(r) = m.receiver()
        {
            return self.result_slot_expr(&r);
        }
        self.result_slot_local(e).is_some()
            || (self.fn_ret_slot(e) == Some(true)
                && self
                    .raw
                    .get(&self.range(e.syntax()))
                    .is_some_and(|t| matches!(self.zonk(t), Ty::Result(..))))
    }

    /// The default of `unwrap_or(&mut spare)` (or the tail of `unwrap_or_else`'s closure,
    /// `closure`) where the unwrapped value is a slot: a slot too, over the local or holding
    /// the value.
    pub(super) fn wrap_slot_default(&mut self, a: &ast::Expr, closure: bool) {
        let tail = if closure {
            let ast::Expr::ClosureExpr(cl) = strip_parens(a) else { return };
            let Some(body) = cl.body() else { return };
            match strip_parens(&body) {
                ast::Expr::BlockExpr(b) => match b.stmt_list().and_then(|l| l.tail_expr()) {
                    Some(t) => t,
                    None => return,
                },
                other => other,
            }
        } else {
            a.clone()
        };
        if !self.keep_slot(&tail) {
            let r = self.range(tail.syntax());
            self.slot_wraps.insert(r, false);
        }
    }

    /// `m.get_mut(k).ok_or(e)` / `.ok_or_else(..)` of numbers, strings or bools: `Ok` of the slot
    /// or the error.
    pub(super) fn ok_or_slot_call(&self, e: &ast::Expr) -> bool {
        matches!(strip_parens(e), ast::Expr::MethodCallExpr(m)
            if m.name_ref().is_some_and(|x| matches!(x.text(), "ok_or" | "ok_or_else"))
                && matches!(m.receiver().map(|r| strip_parens(&r)), Some(ast::Expr::MethodCallExpr(x))
                    if self.slot_calls.contains(&self.range(x.syntax()))))
    }

    /// The shape of what an `Option` of an item holds: `it.next()`, `.nth(n)`, `.last()`, ..
    pub(super) fn option_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        // (`unsafe { p.as_mut() }` of a raw pointer: the call.)
        let e = &super::ptr::unsafe_tail(e);
        // A local that holds one (`let big = it.find(..);`).
        if let ast::Expr::PathExpr(p) = strip_parens(e) {
            let n = p.path()?.as_single_name_ref()?.text().to_string();
            return self.slot_options.get(&n).cloned();
        }
        // One of the file's functions declared `-> Option<&mut i32>`.
        if self.fn_ret_slot(e) == Some(true) {
            return Some(SlotShape::Slot);
        }
        let ast::Expr::MethodCallExpr(m) = strip_parens(e) else {
            return None;
        };
        // `m.get_mut(&k)` / `get` / `remove` / `insert` of a map of slots: `None` or the slot.
        if m.name_ref().is_some_and(|n| matches!(&*n.text(), "get" | "get_mut" | "remove" | "insert"))
            && m.receiver().is_some_and(|r| self.map_of_slots(&r))
        {
            return Some(SlotShape::Slot);
        }
        match m.name_ref()?.text().to_string().as_str() {
            "next" | "next_back" | "nth" | "nth_back" | "last" | "find" | "max" | "min"
            | "max_by_key" | "min_by_key" | "max_by" | "min_by" => {
                self.iter_slot_shape(&m.receiver()?)
            }
            // `v.get_mut(i)` / `map.get_mut(k)` / `self.timer.as_mut()` of numbers, strings or
            // bools where a slot stands in for the result (`slot_calls`).
            "get_mut" | "first_mut" | "last_mut" | "as_mut" | "as_deref_mut" | "node_weight_mut"
            | "edge_weight_mut" | "peek_mut"
                if self.slot_calls.contains(&self.range(m.syntax())) =>
            {
                Some(SlotShape::Slot)
            }
            // `tagged.get_mut(i)` / `first_mut()` / `last_mut()` of a `Vec<(usize, &mut i32)>` of
            // slots: `None` or the item itself, its slots and all.
            "get_mut" | "first_mut" | "last_mut"
                if !m.arg_list().and_then(|l| l.args().next()).is_some_and(|a| matches!(strip_parens(&a), ast::Expr::RangeExpr(_)))
                    && matches!(self.vec_slot_shape(&m.receiver()?), Some(SlotShape::Tuple(_))) =>
            {
                self.vec_slot_shape(&m.receiver()?)
            }
            "get_index_mut" if self.slot_calls.contains(&self.range(m.syntax())) => {
                Some(SlotShape::Tuple(vec![None, Some(SlotShape::Slot)]))
            }
            // `r.ok()` of a `Result` holding `Ok(slot)` (`let r = m.get_mut(k).ok_or(e);`).
            "ok" if self.result_slot_expr(&m.receiver()?) => Some(SlotShape::Slot),
            // Adapters that hand the same `Option<&mut T>` on.
            "filter" | "inspect" | "take_if" => self.option_slot_shape(&m.receiver()?),
            // `v.pop()` of a local `Vec<(u8, &mut i32)>` of slots: the item as it was.
            "pop" => match self.vec_slot_shape(&m.receiver()?)? {
                s @ SlotShape::Tuple(_) => Some(s),
                SlotShape::Slot => None,
            },
            _ => None,
        }
    }

    /// An item itself: `it.next().unwrap()`.
    fn value_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        match strip_parens(e) {
            // `let s = o?;` of an `Option<&mut String>` parameter: the slot too.
            ast::Expr::TryExpr(t) => self.option_slot_shape(&t.expr()?),
            ast::Expr::MethodCallExpr(m) => match m.name_ref()?.text().to_string().as_str() {
                "unwrap" | "expect" | "unwrap_or" => self.option_slot_shape(&m.receiver()?),
                // `v.remove(i)` of a local `Vec<(u8, &mut i32)>` of slots: the item as it was.
                "remove" | "swap_remove" => match self.vec_slot_shape(&m.receiver()?)? {
                    s @ SlotShape::Tuple(_) => Some(s),
                    SlotShape::Slot => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    /// `let name = init;`: a slot binding (`it.next().unwrap()`), or a local that holds a slot
    /// iterator or a Vec of slots, recorded for later bindings. Before the local is declared.
    pub(super) fn note_slot_let(&mut self, name: &ast::Name, init: Option<&ast::Expr>) {
        let n = name.text().to_string();
        self.slot_locals.remove(&n);
        self.slot_maps.remove(&n);
        self.slot_options.remove(&n);
        self.slot_results.remove(&n);
        self.slot_items.remove(&n);
        let Some(init) = init else { return };
        // `let o = Some((1, &mut x));`: `o` holds `None` or a tuple of slots.
        if let Some(a) = some_inner(init)
            && let Some(s @ SlotShape::Tuple(_)) = self.literal_slot_shape(&a)
        {
            self.keep_slot_shape(&a, &s);
            self.slot_options.insert(n, s);
            return;
        }
        // `let o = Some(&mut tagged[1]);` of a `Vec<(usize, &mut i32)>` of slots: `o` holds `None`
        // or the item, its slots and all.
        if let Some(a) = some_inner(init)
            && matches!(strip_parens(&a), ast::Expr::RefExpr(re) if re.mut_token().is_some())
            && let Some((_, s @ SlotShape::Tuple(_))) = self.slot_tuple_item(&a)
        {
            self.slot_options.insert(n, s);
            return;
        }
        // `let r = m.get_mut(k).ok_or(e);`: `r` holds `Ok(slot)` or the error.
        if let ast::Expr::MethodCallExpr(m) = strip_parens(init)
            && m.name_ref()
                .is_some_and(|x| matches!(x.text(), "ok_or" | "ok_or_else"))
            && let Some(ast::Expr::MethodCallExpr(x)) = m.receiver().map(|r| strip_parens(&r))
            && self.slot_calls.contains(&self.range(x.syntax()))
        {
            self.slot_results.insert(n, SlotShape::Slot);
            return;
        }
        // `let r2 = r.or(Err(e));` / `r.map_err(f)` of one: the same.
        if matches!(strip_parens(init), ast::Expr::MethodCallExpr(_)) && self.result_slot_expr(init) {
            self.slot_results.insert(n, SlotShape::Slot);
            return;
        }
        // `let o = self.timer.as_mut();` / `let o = Some(&mut x);` / `let o = s.find("a");`:
        // `o` holds `null` or a slot.
        if self.keep_opt_slot(init) {
            // (`let r = Ok(&mut x);` / `let r = q;` of such a `Result`: `Ok(slot)`.)
            let ok = matches!(strip_parens(init), ast::Expr::CallExpr(c)
                if c.expr().is_some_and(|f| f.syntax().text() == "Ok"))
                || self.result_slot_local(init).is_some();
            if ok {
                // (`let r2 = r;`: the same `Res`, not a copy, which would read the slot.)
                if let ast::Expr::PathExpr(p) = strip_parens(init) {
                    let r = self.range(p.syntax());
                    self.mut_ref_reads.insert(r);
                }
                self.slot_results.insert(n, SlotShape::Slot);
            } else {
                self.slot_options.insert(n, SlotShape::Slot);
            }
            return;
        }
        if let Some(s) = self.option_slot_shape(init) {
            self.slot_options.insert(n, s);
            return;
        }
        // (`let r = &mut x;` of a local, `let r = unsafe { &mut *p };` of a pointer: `r` is
        // the local's cell, handled with the `let`.)
        if let ast::Expr::RefExpr(r) = strip_parens(&super::ptr::unsafe_tail(init))
            && let Some(inner) = r.expr()
            && let inner = match strip_parens(&inner) {
                ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(UnaryOp::Deref) => {
                    pe.expr().map(|x| strip_parens(&x))
                }
                other => Some(other),
            }
            && matches!(inner, Some(ast::Expr::PathExpr(_)))
        {
            return;
        }
        // `let r = it.next().unwrap();` / `let r = s.at(0);` / `let r = &mut s.count;`: a slot.
        if self.keep_slot(init) {
            let r = self.range(name.syntax());
            self.slot_bindings.insert(r);
            return;
        }
        if let Some(s) = self.iter_slot_shape(init) {
            self.slot_locals.insert(n, (false, s));
            return;
        }
        // `let v = pairs(&mut x, &mut y);` with `-> Vec<(u8, &mut i32)>`: a Vec of slots.
        if matches!(strip_parens(init), ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_))
            && let Some(s) = self.vec_slot_shape(init)
        {
            self.slot_locals.insert(n, (true, s));
            return;
        }
        if let ast::Expr::MethodCallExpr(m) = strip_parens(init)
            && m.name_ref().is_some_and(|x| x.text() == "collect")
            && let Some(s) = m.receiver().and_then(|r| self.iter_slot_shape(&r))
        {
            self.slot_locals.insert(n, (true, s));
        }
    }

    /// `let (evens, odds): (Vec<&mut i32>, Vec<&mut i32>) = v.iter_mut().partition(..);`: both
    /// locals hold Vecs of slots. After the pattern's names are declared.
    pub(super) fn note_slot_tuple_let(&mut self, pat: &ast::Pat, init: Option<&ast::Expr>) {
        let (ast::Pat::TuplePat(tp), Some(init)) = (super::strip_pat(pat), init) else {
            return;
        };
        let ast::Expr::MethodCallExpr(m) = strip_parens(init) else {
            return;
        };
        if !m.name_ref().is_some_and(|n| n.text() == "partition") {
            return;
        }
        let Some(shape) = m.receiver().and_then(|r| self.iter_slot_shape(&r)) else {
            return;
        };
        for p in tp.fields() {
            if let ast::Pat::IdentPat(ip) = p
                && let Some(n) = ip.name()
            {
                self.slot_locals
                    .insert(n.text().to_string(), (true, shape.clone()));
            }
        }
    }

    /// The slot shape a written `Vec<&mut T>` / `Vec<(usize, &mut T)>` gives its elements, for a
    /// `T` kept in cells (a number, string, bool or `Option`); None when there is none.
    pub(super) fn written_slot_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        use ra_ap_syntax::ast::HasGenericArgs;
        let ast::Type::PathType(p) = t else {
            return None;
        };
        let seg = p.path()?.segment()?;
        if seg.name_ref()?.text() != "Vec" {
            return None;
        }
        let ast::GenericArg::TypeArg(a) = seg.generic_arg_list()?.generic_args().next()? else {
            return None;
        };
        self.written_slot_elem(&a.ty()?)
    }

    /// Whether `t` is written `HashMap<K, &mut T>` / `BTreeMap` / `IndexMap` (or `&mut` / `&`
    /// one) with `T` kept in cells (a number, string, bool or `Option`): its values are slots.
    pub(super) fn written_map_slots(&mut self, t: &ast::Type) -> bool {
        use ra_ap_syntax::ast::HasGenericArgs;
        let t = match t {
            ast::Type::RefType(r) => match r.ty() {
                Some(t) => t,
                None => return false,
            },
            t => t.clone(),
        };
        let ast::Type::PathType(p) = &t else {
            return false;
        };
        let Some(seg) = p.path().and_then(|p| p.segment()) else {
            return false;
        };
        if !seg
            .name_ref()
            .is_some_and(|n| matches!(&*n.text(), "HashMap" | "BTreeMap" | "IndexMap"))
        {
            return false;
        }
        let Some(ast::GenericArg::TypeArg(v)) =
            seg.generic_arg_list().and_then(|l| l.generic_args().nth(1))
        else {
            return false;
        };
        v.ty().and_then(|v| self.written_slot_elem(&v)) == Some(SlotShape::Slot)
    }

    /// Whether `e` is a map of slots (`slot_maps`): the local or parameter, or a reference to it.
    pub(super) fn map_of_slots(&self, e: &ast::Expr) -> bool {
        match strip_parens(e) {
            ast::Expr::PathExpr(p) => p
                .path()
                .and_then(|p| p.as_single_name_ref())
                .is_some_and(|n| self.slot_maps.contains(&*n.text())),
            ast::Expr::RefExpr(r) => r.expr().is_some_and(|x| self.map_of_slots(&x)),
            ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(UnaryOp::Deref) => {
                pe.expr().is_some_and(|x| self.map_of_slots(&x))
            }
            // `r.m` with `m: HashMap<u8, &'a mut i32>` (a struct's field, or a tuple struct's `.0`).
            ast::Expr::FieldExpr(f) => {
                let Some(name) = f.name_ref().map(|n| n.text().to_string()) else {
                    return false;
                };
                let Some(rt) = f.expr().and_then(|x| self.raw.get(&self.range(x.syntax()))) else {
                    return false;
                };
                let Ty::Adt(adt, _) = self.zonk(rt) else { return false };
                self.map_slot_fields.contains(&(adt, name))
            }
            _ => false,
        }
    }

    /// `m.insert(k, &mut x)` into a local map whose type isn't written (`let mut m =
    /// HashMap::new();`), `x` a number, string, bool or `Option`: a map of slots from here.
    pub(super) fn note_map_slot_insert(&mut self, recv: &ast::Expr, a: &ast::Expr) {
        let ast::Expr::PathExpr(p) = strip_parens(recv) else { return };
        let Some(n) = p.path().and_then(|p| p.as_single_name_ref()) else { return };
        let ast::Expr::RefExpr(r) = strip_parens(a) else { return };
        if r.mut_token().is_none() {
            return;
        }
        let Some(t) = r.expr().and_then(|x| self.raw.get(&self.range(x.syntax())).cloned()) else {
            return;
        };
        if self.cellable(&t) {
            self.slot_maps.insert(n.text().to_string());
        }
    }

    /// `let t = (1, &mut x);` (or `let t: (usize, &mut i32) = ..`) of a number, string, bool or
    /// `Option` `x`: the tuple holds a slot over `x` there, so writes through `t.1` reach it.
    /// Marks the `&mut`s to be kept as slots and returns the tuple's shape. After the
    /// initializer is checked.
    pub(super) fn tuple_let_slot_shape(
        &mut self,
        written: Option<&ast::Type>,
        init: Option<&ast::Expr>,
    ) -> Option<SlotShape> {
        let shape = match written {
            Some(t @ ast::Type::TupleType(_)) => self.written_slot_elem(t),
            Some(_) => None,
            None => init.and_then(|i| self.literal_slot_shape(i)),
        }?;
        if let Some(i) = init {
            self.keep_slot_shape(i, &shape);
        }
        Some(shape)
    }

    /// `show(&t)` / `Some(&t)` of a local tuple holding slots (`let t = (1, &mut x);`): nothing
    /// can be written through a `&(usize, &mut i32)`, so it's a copy with the slots read.
    /// (`let u = &t;` takes the shape on instead.)
    pub(super) fn note_slot_tuple_ref(&mut self, p: &ast::PathExpr) {
        let Some(n) = p.path().and_then(|p| p.as_single_name_ref()) else {
            return;
        };
        let Some(s @ SlotShape::Tuple(_)) = self.slot_items.get(n.text().to_string().as_str())
        else {
            return;
        };
        let js = s.js();
        let Some(re) = p
            .syntax()
            .ancestors()
            .skip(1)
            .find(|x| x.kind() != SyntaxKind::PAREN_EXPR)
            .and_then(ast::RefExpr::cast)
        else {
            return;
        };
        if re.mut_token().is_some()
            || re
                .syntax()
                .parent()
                .is_some_and(|x| x.kind() == SyntaxKind::LET_STMT)
        {
            return;
        }
        let r = self.range(re.syntax());
        self.slot_reads.insert(r, js);
    }

    /// The slot shape of a tuple whose fields are read: `tagged[1]` of a `Vec<(usize, &mut
    /// i32)>`, a local holding one (`t` of `let t = (1, &mut x);`), or a tuple field of either
    /// (`(w.1).1`).
    pub(super) fn tuple_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        match strip_parens(e) {
            ast::Expr::RefExpr(r) => self.tuple_slot_shape(&r.expr()?),
            ast::Expr::IndexExpr(ix) => self.vec_slot_shape(&ix.base()?),
            ast::Expr::PathExpr(p) => {
                let n = p.path()?.as_single_name_ref()?;
                self.slot_items.get(n.text().to_string().as_str()).cloned()
            }
            // `pick(&mut x).1` of your `fn pick(..) -> (u8, &mut i32)`.
            e @ ast::Expr::CallExpr(_) => self.call_tuple_slot_shape(&e),
            // (Or an item taken out of a `Vec<(u8, &mut i32)>` of slots by value: `v.pop()
            // .unwrap()`, `v.remove(i)`, `it.next().unwrap()`.)
            e @ ast::Expr::MethodCallExpr(_) => self.call_tuple_slot_shape(&e).or_else(|| {
                match self.value_slot_shape(&e)? {
                    s @ SlotShape::Tuple(_) => Some(s),
                    SlotShape::Slot => None,
                }
            }),
            ast::Expr::FieldExpr(f) => {
                // `h.t` with `t: (u8, &mut i32)` (a struct's field, or a tuple struct's `.0`).
                let name = f.name_ref()?.text().to_string();
                // (`g.g` of a local `G { g: (1u8, &mut y) }` with `g: T`.)
                if let Some(s @ SlotShape::Tuple(_)) = self.local_field_slot(&f.expr()?, &name) {
                    return Some(s);
                }
                if let Some(rt) = self.raw.get(&self.range(f.expr()?.syntax()))
                    && let Ty::Adt(adt, _) = self.zonk(rt)
                {
                    return self.tuple_slot_fields.get(&(adt, name)).cloned();
                }
                let i = f.name_ref()?.as_tuple_field()?;
                match self.tuple_slot_shape(&f.expr()?)? {
                    SlotShape::Tuple(fields) => match fields.into_iter().nth(i)?? {
                        s @ SlotShape::Tuple(_) => Some(s),
                        SlotShape::Slot => None,
                    },
                    SlotShape::Slot => None,
                }
            }
            _ => None,
        }
    }

    /// `let t = inner(G { g: (1u8, &mut y) });` with your `fn inner<T>(g: G<T>) -> T` (or `id((1u8,
    /// &mut y))` with `fn id<T>(x: T) -> T`): the returned `T` is the tuple the argument holds
    /// where the parameter's type has `T`, so its `&mut`s are kept as slots and `t` takes its
    /// shape. After the initializer is checked.
    pub(super) fn generic_ret_slot_shape(&mut self, init: &ast::Expr) -> Option<SlotShape> {
        let ast::Expr::CallExpr(c) = strip_parens(init) else {
            return None;
        };
        let ast::Expr::PathExpr(p) = c.expr()? else { return None };
        let name = p.path()?.as_single_name_ref()?.text().to_string();
        let sig = self.fns.get(&name)?;
        // `wrap(&mut d)` with `fn wrap<T>(x: T) -> (u8, T)`: each `T` in the returned tuple is
        // what the argument for a parameter written `T` gives (a slot for `&mut d`).
        if let Ty::Tuple(elems) = sig.ret.clone() {
            let params = sig.params.clone();
            let args: Vec<ast::Expr> = c.arg_list()?.args().collect();
            let held = |c: &Self, tp: &str| -> Option<(ast::Expr, SlotShape)> {
                let (a, _) = args.iter().zip(&params).find(|(_, p)| matches!(p, Ty::Param(x) if *x == *tp))?;
                let shape = match strip_parens(a) {
                    ast::Expr::RefExpr(re) if re.mut_token().is_some() => {
                        let ty = c.raw.get(&c.range(re.expr()?.syntax()))?;
                        c.cellable(ty).then_some(SlotShape::Slot)?
                    }
                    e => c.literal_slot_shape(&e)?,
                };
                Some((a.clone(), shape))
            };
            let found: Vec<Option<(ast::Expr, SlotShape)>> = elems
                .iter()
                .map(|e| match e {
                    Ty::Param(tp) => held(self, tp),
                    _ => None,
                })
                .collect();
            if found.iter().all(Option::is_none) {
                return None;
            }
            let mut fields = Vec::new();
            for f in found {
                match f {
                    Some((a, s)) => {
                        self.keep_slot_shape(&a, &s);
                        fields.push(Some(s));
                    }
                    None => fields.push(None),
                }
            }
            return Some(SlotShape::Tuple(fields));
        }
        let Ty::Param(tp) = sig.ret.clone() else { return None };
        let params = sig.params.clone();
        let args: Vec<ast::Expr> = c.arg_list()?.args().collect();
        for (a, pty) in args.iter().zip(&params) {
            // (The expression that is the `T`.)
            let held = match pty {
                Ty::Param(x) if *x == tp => Some(a.clone()),
                Ty::Adt(adt, targs) => {
                    let k = targs.iter().position(|t| matches!(t, Ty::Param(x) if *x == tp));
                    match (k, strip_parens(a)) {
                        (Some(k), ast::Expr::RecordExpr(r)) => {
                            let def = self.adts.defs.get(adt)?;
                            let own = def.type_params.get(k)?.clone();
                            let variant = def.variants.first()?;
                            let field = variant
                                .fields
                                .iter()
                                .find(|f| matches!(&f.ty, Ty::Param(x) if *x == own))?
                                .name
                                .clone();
                            r.record_expr_field_list()?
                                .fields()
                                .find(|f| f.field_name().is_some_and(|n| n.text() == field))
                                .and_then(|f| f.expr())
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(e) = held
                && let Some(s @ SlotShape::Tuple(_)) = self.literal_slot_shape(&e)
            {
                self.keep_slot_shape(&e, &s);
                return Some(s);
            }
        }
        None
    }

    /// `&mut rs[1]` of a `Vec<(usize, &mut i32)>` of slots, marked to go whole: the item's shape.
    fn whole_item_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        match self.slot_tuple_item(e)? {
            (ix, s @ SlotShape::Tuple(_)) if self.whole_slot_items.contains(&self.range(ix.syntax())) => {
                Some(s)
            }
            _ => None,
        }
    }

    /// `vec![&mut rs[1]]` / `[&mut rs[0], &mut rs[1]]` / `(&mut rs[1], 2)` of a
    /// `Vec<(usize, &mut i32)>` of slots: the items go whole, their slots and all (the literal's
    /// shape then holds theirs). Before the initializer is checked.
    pub(super) fn mark_whole_slot_literal_items(&mut self, init: &ast::Expr) {
        let fields: Vec<ast::Expr> = match strip_parens(init) {
            ast::Expr::TupleExpr(t) => t.fields().collect(),
            ast::Expr::ArrayExpr(a) if a.semicolon_token().is_none() => a.exprs().collect(),
            ast::Expr::MacroExpr(me) => {
                let Some(mc) = me.macro_call() else { return };
                if crate::macros::macro_name(&mc).as_deref() != Some("vec") {
                    return;
                }
                for a in crate::macros::split_args(self.src, self.base, &mc) {
                    let (expr, _) = crate::macros::parse_arg(&a);
                    let saved = std::mem::replace(&mut self.base, a.start);
                    if let Some(e) = expr {
                        self.mark_whole_slot_field(&e);
                    }
                    self.base = saved;
                }
                return;
            }
            _ => return,
        };
        for f in fields {
            self.mark_whole_slot_field(&f);
        }
    }

    pub(super) fn mark_whole_slot_field(&mut self, f: &ast::Expr) {
        match strip_parens(f) {
            ast::Expr::RefExpr(re) if re.mut_token().is_some() => {
                if let Some((ix, SlotShape::Tuple(_))) = self.slot_tuple_item(f) {
                    let r = self.range(ix.syntax());
                    self.whole_slot_items.insert(r);
                }
            }
            t @ ast::Expr::TupleExpr(_) => self.mark_whole_slot_literal_items(&t),
            _ => {}
        }
    }

    /// The slot shape of a tuple literal's `&mut` fields over numbers, strings, bools and
    /// `Option`s (`(1, &mut x)`).
    fn literal_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        // `if c { (0, &mut a) } else { (1, &mut b) }`: the branches' common shape.
        if let Some(tails) = branch_tails(e) {
            // (A branch that never yields, `_ => unreachable!()`, has no say.)
            let diverges = |t: &ast::Expr| match strip_parens(t) {
                ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_) => true,
                ast::Expr::MacroExpr(m) => m.macro_call().and_then(|mc| crate::macros::macro_name(&mc)).is_some_and(|n| {
                    matches!(n.as_str(), "panic" | "unreachable" | "todo" | "unimplemented")
                }),
                _ => false,
            };
            let shapes: Vec<Option<SlotShape>> = tails
                .iter()
                .filter(|t| !diverges(t))
                .map(|t| self.literal_slot_shape(t))
                .collect();
            let first = shapes.first()?.clone()?;
            return shapes.iter().all(|s| s.as_ref() == Some(&first)).then_some(first);
        }
        let ast::Expr::TupleExpr(t) = strip_parens(e) else {
            return None;
        };
        let fields: Vec<Option<SlotShape>> = t
            .fields()
            .map(|f| match strip_parens(&f) {
                ast::Expr::RefExpr(r) if r.mut_token().is_some() => {
                    let inner = r.expr()?;
                    let ty = self.raw.get(&self.range(inner.syntax()))?;
                    self.cellable(ty)
                        .then_some(SlotShape::Slot)
                        .or_else(|| self.whole_item_shape(&f))
                }
                f @ ast::Expr::TupleExpr(_) => self.literal_slot_shape(&f),
                _ => None,
            })
            .collect();
        fields.iter().any(Option::is_some).then_some(SlotShape::Tuple(fields))
    }

    /// `vec![(1, &mut x), (2, &mut y)]` / `[&mut a, &mut b]` with no type written: the item shape
    /// when every item is a literal of the same one (so the `let` holds a Vec of slots, as with
    /// `Vec<(u8, &mut i32)>` written). After the initializer is checked.
    pub(super) fn vec_literal_slot_shape(&mut self, init: &ast::Expr) -> Option<SlotShape> {
        let one = |c: &Self, e: &ast::Expr| match strip_parens(e) {
            ast::Expr::RefExpr(r) if r.mut_token().is_some() => {
                let ty = c.raw.get(&c.range(r.expr()?.syntax()))?;
                c.cellable(ty)
                    .then_some(SlotShape::Slot)
                    .or_else(|| c.whole_item_shape(e))
            }
            // (`vec![a, b]` of `a: &mut i32` bindings: their slots, passed on.)
            ast::Expr::PathExpr(p) => {
                let n = p.path()?.as_single_name_ref()?;
                let local = c.lookup(n.text().as_ref())?;
                (local.reference == Some(true) && c.cellable(&local.ty)).then_some(SlotShape::Slot)
            }
            e => c.literal_slot_shape(&e),
        };
        let shapes: Vec<Option<SlotShape>> = match strip_parens(init) {
            ast::Expr::ArrayExpr(a) if a.semicolon_token().is_none() => {
                a.exprs().map(|e| one(self, &e)).collect()
            }
            ast::Expr::MacroExpr(me) => {
                let mc = me.macro_call()?;
                if crate::macros::macro_name(&mc).as_deref() != Some("vec") {
                    return None;
                }
                let mut out = Vec::new();
                // (`vec![x; n]` doesn't parse as one argument: None.)
                for a in crate::macros::split_args(self.src, self.base, &mc) {
                    let (expr, _) = crate::macros::parse_arg(&a);
                    let saved = std::mem::replace(&mut self.base, a.start);
                    out.push(expr.and_then(|e| one(self, &e)));
                    self.base = saved;
                }
                out
            }
            _ => return None,
        };
        let first = shapes.first()?.clone()?;
        shapes.iter().all(|s| s.as_ref() == Some(&first)).then_some(first)
    }

    /// A parameter `t: (usize, &mut i32)` / `t: &mut (usize, &mut i32)`: the slot shape of the
    /// tuple it receives.
    pub(super) fn param_tuple_slot_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        match t {
            // (A `&(usize, &mut i32)` gets a copy with the slots read.)
            ast::Type::RefType(r) if r.mut_token().is_some() => match r.ty()? {
                tt @ ast::Type::TupleType(_) => self.written_slot_elem(&tt),
                _ => None,
            },
            ast::Type::TupleType(_) => self.written_slot_elem(t),
            _ => None,
        }
    }

    /// `f`'s `param_vec_slot_shape`s. A trait impl's method takes only those its trait (one of
    /// yours) declares too: it's called through a `T: Tr` or a `dyn Tr` as well, where the call
    /// sees the trait's signature. (An impl of a std or bundled trait takes none.)
    pub(super) fn vec_slot_params(&mut self, f: &ast::Fn) -> Vec<Option<SlotShape>> {
        let Some(pl) = f.param_list() else {
            return Vec::new();
        };
        let own: Vec<Option<SlotShape>> =
            pl.params().map(|p| p.ty().and_then(|t| self.param_vec_slot_shape(&t))).collect();
        let Some(imp) = f.syntax().ancestors().find_map(ast::Impl::cast) else {
            return own;
        };
        let Some(tr) = imp.trait_() else {
            return own;
        };
        let tr_name = match &tr {
            ast::Type::PathType(p) => p
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .map(|n| n.text().to_string()),
            _ => None,
        };
        let declared = tr_name
            .zip(f.name())
            .and_then(|(t, n)| self.trait_method(&t, n.text().as_ref()))
            .map(|m| m.vec_slot_params)
            .unwrap_or_default();
        own.into_iter()
            .enumerate()
            .map(|(i, s)| s.filter(|s| declared.get(i) == Some(&Some(s.clone()))))
            .collect()
    }

    /// A parameter written as a Vec, slice or array of `&mut` numbers, strings, bools or `Option`s,
    /// or of tuples holding them (`Vec<(u8, &mut i32)>`, `&mut Vec<&mut i32>`, `&[(u8, &mut
    /// i32)]`, `[&mut i32; 2]`): the item shape.
    pub(super) fn param_vec_slot_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        use ra_ap_syntax::ast::HasGenericArgs;
        // The item's written type: `Vec<X>`'s or `[X]`'s `X`.
        let item = |t: &ast::Type| -> Option<ast::Type> {
            match t {
                ast::Type::SliceType(s) => s.ty(),
                ast::Type::PathType(p) => {
                    let seg = p.path()?.segment()?;
                    if seg.name_ref()?.text() != "Vec" {
                        return None;
                    }
                    match seg.generic_arg_list()?.generic_args().next()? {
                        ast::GenericArg::TypeArg(a) => a.ty(),
                        _ => None,
                    }
                }
                _ => None,
            }
        };
        let vec = match t {
            ast::Type::RefType(r) => r.ty()?,
            _ => t.clone(),
        };
        // `Vec<&mut (usize, &mut i32)>`: each item is the tuple itself (an array whose `.1` is a
        // slot), as `rs.iter_mut().collect()` of a Vec of them gives.
        if let Some(ast::Type::RefType(r)) = item(&vec)
            && r.mut_token().is_some()
            && let Some(tt @ ast::Type::TupleType(_)) = r.ty()
        {
            return self.written_slot_elem(&tt);
        }
        match vec {
            ast::Type::SliceType(s) if matches!(t, ast::Type::RefType(_)) => {
                self.written_slot_elem(&s.ty()?)
            }
            // `v: [&mut i32; 2]` (or `&mut [&mut i32; 2]`): an array of them.
            ast::Type::ArrayType(a) => self.written_slot_elem(&a.ty()?),
            _ => self.written_slot_shape(&vec),
        }
    }

    /// An argument `a` for a parameter from `param_vec_slot_shape` (`shape` the item's): a
    /// literal keeps its `&mut`s, a Vec of slots goes as it is, and any other owned Vec has
    /// each value put in a cell of its own (a copy, as before). (`&mut v` of a Vec that isn't
    /// one of slots is left alone: wrapping it would change the caller's.)
    pub(super) fn note_slot_vec_arg(&mut self, a: &ast::Expr, shape: &SlotShape) {
        match strip_parens(a) {
            ast::Expr::RefExpr(r) => {
                let Some(inner) = r.expr() else { return };
                if matches!(strip_parens(&inner), ast::Expr::ArrayExpr(_) | ast::Expr::MacroExpr(_)) {
                    self.note_slot_literal(&inner, shape);
                }
            }
            _ => self.note_slot_field_vec(Ok(a), a.syntax(), shape),
        }
    }

    /// Which of `f`'s parameters are written `&mut (usize, &mut i32)` over numbers, strings,
    /// bools or `Option`s (a tuple holding slots, received by reference).
    pub(super) fn whole_tuple_params(&mut self, f: &ast::Fn) -> Vec<bool> {
        let Some(pl) = f.param_list() else {
            return Vec::new();
        };
        pl.params()
            .map(|p| {
(                matches!(p.ty(), Some(ast::Type::RefType(_)))
                    && matches!(
                        p.ty().and_then(|t| self.param_tuple_slot_shape(&t)),
                        Some(SlotShape::Tuple(_))
                    ))
                    // (`o: Option<&mut (usize, &mut i32)>` given `Some(&mut v[i])`.)
                    || p.ty().and_then(|t| self.opt_param_tuple_slot_shape(&t)).is_some()
            })
            .collect()
    }

    /// `bump(&mut rs[1])` where that parameter is a `&mut (usize, &mut i32)` (`whole`) and `rs`
    /// a `Vec<(usize, &mut i32)>` of slots: the item itself goes, its slots and all, so using it
    /// whole is fine there. Before the arguments are checked.
    pub(super) fn mark_whole_slot_args(&mut self, args: &[ast::Expr], whole: &[bool]) {
        for (a, w) in args.iter().zip(whole) {
            // (`Some(&mut v[i])` for an `Option<&mut (usize, &mut i32)>` parameter.)
            let a = &some_inner(a).unwrap_or_else(|| a.clone());
            if *w
                && let ast::Expr::RefExpr(re) = strip_parens(a)
                && re.mut_token().is_some()
                && let Some((ix, SlotShape::Tuple(_))) = self.slot_tuple_item(a)
            {
                let r = self.range(ix.syntax());
                self.whole_slot_items.insert(r);
            }
        }
    }

    /// A function's written `-> (u8, &mut i32)`: where the tuple it returns holds slots.
    pub(super) fn ret_tuple_slot_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        self.written_slot_elem(t)
    }

    /// `e` returned from a function declared `-> (u8, &mut i32)`: its `&mut`s are kept as slots,
    /// in `if` / `match` / block tails too.
    pub(super) fn keep_ret_tuple(&mut self, e: &ast::Expr, shape: &SlotShape) {
        match strip_parens(e) {
            ast::Expr::IfExpr(i) => {
                if let Some(b) = i.then_branch() {
                    self.keep_ret_tuple(&ast::Expr::BlockExpr(b), shape);
                }
                match i.else_branch() {
                    Some(ast::ElseBranch::Block(b)) => {
                        self.keep_ret_tuple(&ast::Expr::BlockExpr(b), shape)
                    }
                    Some(ast::ElseBranch::IfExpr(e)) => {
                        self.keep_ret_tuple(&ast::Expr::IfExpr(e), shape)
                    }
                    None => {}
                }
            }
            ast::Expr::MatchExpr(m) => {
                let arms: Vec<ast::Expr> = m
                    .match_arm_list()
                    .into_iter()
                    .flat_map(|l| l.arms())
                    .filter_map(|a| a.expr())
                    .collect();
                for a in arms {
                    self.keep_ret_tuple(&a, shape);
                }
            }
            ast::Expr::BlockExpr(b) => {
                if let Some(t) = b.stmt_list().and_then(|l| l.tail_expr()) {
                    self.keep_ret_tuple(&t, shape);
                }
            }
            e => self.keep_slot_shape(&e, shape),
        }
    }

    /// A call of one of your functions or methods declared `-> (u8, &mut i32)`: the slot shape
    /// of the tuple it returns.
    pub(super) fn call_tuple_slot_shape(&self, e: &ast::Expr) -> Option<SlotShape> {
        let key = match strip_parens(e) {
            ast::Expr::CallExpr(c) => match c.expr()? {
                ast::Expr::PathExpr(p) => {
                    let path = p.path()?;
                    match path.qualifier() {
                        // `Self::pick(..)` / `W::pick(..)`
                        Some(q) => {
                            let adt = match q.syntax().text().to_string().as_str() {
                                "Self" => match self.self_ty.as_ref()? {
                                    Ty::Adt(a, _) => a.clone(),
                                    _ => return None,
                                },
                                other => other.to_string(),
                            };
                            format!("{adt}::{}", path.segment()?.name_ref()?.text())
                        }
                        None => path.as_single_name_ref()?.text().to_string(),
                    }
                }
                _ => return None,
            },
            ast::Expr::MethodCallExpr(m) => {
                let rt = self.raw.get(&self.range(m.receiver()?.syntax()))?;
                let Ty::Adt(adt, _) = self.zonk(rt) else {
                    return None;
                };
                format!("{adt}::{}", m.name_ref()?.text())
            }
            _ => return None,
        };
        self.ret_tuple_slots.get(&key).cloned()
    }

    /// `&mut T` → a slot; `(A, &mut T)` → a tuple with slots in those positions.
    /// A parameter `o: Option<&mut (usize, &mut i32)>`: the slot shape of the tuple it may hold.
    pub(super) fn opt_param_tuple_slot_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        use ra_ap_syntax::ast::HasGenericArgs;
        let ast::Type::PathType(p) = t else { return None };
        let seg = p.path()?.segment()?;
        if seg.name_ref()?.text() != "Option" {
            return None;
        }
        let ast::GenericArg::TypeArg(a) = seg.generic_arg_list()?.generic_args().next()? else {
            return None;
        };
        match a.ty()? {
            ast::Type::RefType(r) if r.mut_token().is_some() => match r.ty()? {
                tt @ ast::Type::TupleType(_) => self.written_slot_elem(&tt),
                _ => None,
            },
            _ => None,
        }
    }

    /// `Option<(usize, &mut i32)>` written: the shape of the tuple it holds.
    pub(super) fn written_opt_tuple_shape(&mut self, t: &ast::Type) -> Option<SlotShape> {
        use ra_ap_syntax::ast::HasGenericArgs;
        let ast::Type::PathType(p) = t else { return None };
        let seg = p.path()?.segment()?;
        if seg.name_ref()?.text() != "Option" {
            return None;
        }
        let ast::GenericArg::TypeArg(a) = seg.generic_arg_list()?.generic_args().next()? else {
            return None;
        };
        match a.ty()? {
            tt @ ast::Type::TupleType(_) => match self.written_slot_elem(&tt)? {
                s @ SlotShape::Tuple(_) => Some(s),
                SlotShape::Slot => None,
            },
            // (`Option<&mut i32>`: `None` or a slot.)
            r @ ast::Type::RefType(_) => match self.written_slot_elem(&r)? {
                SlotShape::Slot => Some(SlotShape::Slot),
                SlotShape::Tuple(_) => None,
            },
            _ => None,
        }
    }

    pub(super) fn written_slot_elem(&mut self, t: &ast::Type) -> Option<SlotShape> {
        match t {
            ast::Type::RefType(r) if r.mut_token().is_some() => {
                let ty = self.lower_type(&r.ty()?);
                self.cellable(&ty).then_some(SlotShape::Slot)
            }
            ast::Type::TupleType(tt) => {
                let fields: Vec<Option<SlotShape>> =
                    tt.fields().map(|f| self.written_slot_elem(&f)).collect();
                fields.iter().any(Option::is_some).then_some(SlotShape::Tuple(fields))
            }
            _ => None,
        }
    }

    /// `let tagged: Vec<(usize, &mut i32)> = vec![(0, &mut c)];` (or an array literal): the
    /// literal's `&mut` places are kept as slots where the written type says so.
    pub(super) fn note_slot_literal(&mut self, init: &ast::Expr, shape: &SlotShape) {
        match strip_parens(init) {
            ast::Expr::ArrayExpr(a) => {
                for e in a.exprs() {
                    self.keep_slot_shape(&e, shape);
                }
            }
            ast::Expr::MacroExpr(me) => {
                let Some(mc) = me.macro_call() else { return };
                if crate::macros::macro_name(&mc).as_deref() != Some("vec") {
                    return;
                }
                for a in crate::macros::split_args(self.src, self.base, &mc) {
                    let (expr, _) = crate::macros::parse_arg(&a);
                    if let Some(expr) = expr {
                        let saved = std::mem::replace(&mut self.base, a.start);
                        self.keep_slot_shape(&expr, shape);
                        self.base = saved;
                    }
                }
            }
            _ => {}
        }
    }

    /// `V { v: e }` with `v: Vec<(u8, &'a mut i32)>` (`shape` the item's): a literal keeps its
    /// `&mut`s; a Vec of slots (a local written so, `iter_mut().collect()`) goes as it is; any
    /// other Vec holds plain values, so each goes in a cell of its own (a copy, as before:
    /// writes through it don't reach the place it was made from). `at` is where the value is
    /// emitted: `e`, or the field of a shorthand `V { v }`.
    pub(super) fn note_slot_field_vec(
        &mut self,
        e: Result<&ast::Expr, &str>,
        at: &SyntaxNode,
        shape: &SlotShape,
    ) {
        match e {
            Ok(e) => match strip_parens(e) {
                ast::Expr::ArrayExpr(_) => return self.note_slot_literal(e, shape),
                ast::Expr::MacroExpr(_) => return self.note_slot_literal(e, shape),
                ast::Expr::MethodCallExpr(m)
                    if m.name_ref().is_some_and(|x| x.text() == "collect")
                        && m.receiver().and_then(|r| self.iter_slot_shape(&r)).is_some() =>
                {
                    return;
                }
                _ if self.vec_slot_shape(e).is_some() => return,
                _ => {}
            },
            // (Shorthand: the local of that name.)
            Err(name) if matches!(self.slot_locals.get(name), Some((true, _))) => return,
            Err(_) => {}
        }
        let r = self.range(at);
        self.slot_val_wraps.insert(r, format!("{{e: {}}}", shape.js()));
    }

    /// `let rs: Vec<(usize, &mut i32)> = vec![&mut a, &mut b].into_iter().enumerate().collect();`:
    /// the literal's `&mut`s are kept as slots, so the items collected hold them. (Through
    /// `into_iter` / `rev` / `skip` / `take` / `enumerate`, which hand the items on as they are.)
    pub(super) fn note_slot_chain_source(&mut self, init: &ast::Expr, shape: &SlotShape) {
        let ast::Expr::MethodCallExpr(m) = strip_parens(init) else {
            return;
        };
        if !m.name_ref().is_some_and(|n| n.text() == "collect") {
            return;
        }
        let mut shape = shape.clone();
        let Some(mut cur) = m.receiver() else { return };
        loop {
            match strip_parens(&cur) {
                ast::Expr::MethodCallExpr(m) => {
                    let Some(name) = m.name_ref().map(|n| n.text().to_string()) else {
                        return;
                    };
                    match name.as_str() {
                        "into_iter" | "rev" | "skip" | "take" => {}
                        "enumerate" => {
                            shape = match shape {
                                SlotShape::Tuple(f) if f.len() == 2 && f[0].is_none() => {
                                    match f[1].clone() {
                                        Some(s) => s,
                                        None => return,
                                    }
                                }
                                _ => return,
                            };
                        }
                        // `.map(|x| (-*x, x))` over slots: the tuple the closure builds keeps
                        // them (`x` goes as the slot it is, not read).
                        "map" => {
                            if m.receiver().and_then(|r| self.iter_slot_shape(&r)).is_none() {
                                return;
                            }
                            let Some(ast::Expr::ClosureExpr(c)) =
                                m.arg_list().and_then(|l| l.args().next())
                            else {
                                return;
                            };
                            let Some(body) = c.body() else { return };
                            let tail = match strip_parens(&body) {
                                ast::Expr::BlockExpr(b) => match b.stmt_list().and_then(|l| l.tail_expr()) {
                                    Some(t) => t,
                                    None => return,
                                },
                                other => other,
                            };
                            // (The closure's scope is gone by now: its parameters' names.)
                            let names: Vec<String> = c
                                .param_list()
                                .into_iter()
                                .flat_map(|l| l.params())
                                .filter_map(|p| p.pat())
                                .flat_map(|p| {
                                    std::iter::once(p.syntax().clone())
                                        .chain(p.syntax().descendants())
                                        .filter_map(ast::IdentPat::cast)
                                        .filter_map(|ip| ip.name())
                                        .map(|n| n.text().to_string())
                                        .collect::<Vec<_>>()
                                })
                                .collect();
                            return self.keep_param_slots(&tail, &shape, &names);
                        }
                        _ => return,
                    }
                    let Some(r) = m.receiver() else { return };
                    cur = r;
                }
                e @ (ast::Expr::ArrayExpr(_) | ast::Expr::MacroExpr(_)) => {
                    return self.note_slot_literal(&e, &shape);
                }
                _ => return,
            }
        }
    }

    /// `keep_slot_shape` for a closure's result after the closure was checked: a field naming
    /// one of its parameters (`names`, slots of the iterator it maps) goes as the slot it is.
    fn keep_param_slots(&mut self, e: &ast::Expr, shape: &SlotShape, names: &[String]) {
        match (strip_parens(e), shape) {
            (ast::Expr::PathExpr(p), SlotShape::Slot)
                if p.path()
                    .and_then(|p| p.as_single_name_ref())
                    .is_some_and(|n| names.iter().any(|x| *x == n.text())) =>
            {
                let r = self.range(p.syntax());
                self.slot_keeps.insert(r);
            }
            (ast::Expr::TupleExpr(t), SlotShape::Tuple(fields)) => {
                for (f, s) in t.fields().zip(fields) {
                    if let Some(s) = s {
                        self.keep_param_slots(&f, s, names);
                    }
                }
            }
            (e, s) => self.keep_slot_shape(&e, s),
        }
    }

    pub(super) fn keep_slot_shape(&mut self, e: &ast::Expr, shape: &SlotShape) {
        if let Some(tails) = branch_tails(e) {
            for t in tails {
                self.keep_slot_shape(&t, shape);
            }
            return;
        }
        match (strip_parens(e), shape) {
            (_, SlotShape::Slot) => {
                self.keep_slot(e);
            }
            (ast::Expr::TupleExpr(t), SlotShape::Tuple(fields)) => {
                for (f, s) in t.fields().zip(fields) {
                    if let Some(s) = s {
                        self.keep_slot_shape(&f, s);
                    }
                }
            }
            // (`vec![&mut (0, &mut y)]` for a `Vec<&mut (usize, &mut i32)>`: the tuple is the item.)
            (ast::Expr::RefExpr(r), SlotShape::Tuple(_)) if r.mut_token().is_some() => {
                if let Some(inner) = r.expr()
                    && matches!(strip_parens(&inner), ast::Expr::TupleExpr(_))
                {
                    self.keep_slot_shape(&inner, shape);
                }
            }
            _ => {}
        }
    }

    /// Bind the names of `pat` (already declared) that receive slots: they read and write `[1]`
    /// and are `&mut` references.
    pub(super) fn bind_slot_shape(&mut self, pat: &ast::Pat, shape: &SlotShape) {
        match (pat, shape) {
            (ast::Pat::IdentPat(ip), SlotShape::Slot) if ip.pat().is_none() => {
                let Some(n) = ip.name() else { return };
                let r = self.range(n.syntax());
                self.slot_bindings.insert(r);
                let name = n.text().to_string();
                if let Some(local) = self.scopes.iter_mut().rev().find_map(|s| s.get_mut(&name)) {
                    local.reference = Some(true);
                }
            }
            // `for t in &tagged`: `t.1` is a slot.
            (ast::Pat::IdentPat(ip), SlotShape::Tuple(_)) if ip.pat().is_none() => {
                if let Some(n) = ip.name() {
                    self.slot_items.insert(n.text().to_string(), shape.clone());
                }
            }
            (ast::Pat::TuplePat(t), SlotShape::Tuple(fields)) => {
                for (p, s) in t.fields().zip(fields) {
                    if let Some(s) = s {
                        self.bind_slot_shape(&p, s);
                    }
                }
            }
            (ast::Pat::ParenPat(p), _) => {
                if let Some(inner) = p.pat() {
                    self.bind_slot_shape(&inner, shape);
                }
            }
            _ => {}
        }
    }

    /// `Some(p)` matched against an `Option` of slot items.
    pub(super) fn bind_slot_option(&mut self, scrutinee: Option<&ast::Expr>, pat: &ast::Pat) {
        // (Also `Ok(p)` against a local holding `m.get_mut(k).ok_or(e)`.)
        let (shape, variant) = match scrutinee.and_then(|s| self.option_slot_shape(s)) {
            // (A call of one of your functions declared `-> Result<&mut i32, E>`: `Ok(p)`.)
            Some(s)
                if scrutinee
                    .and_then(|x| self.raw.get(&self.range(x.syntax())))
                    .is_some_and(|t| matches!(self.zonk(t), Ty::Result(..))) =>
            {
                (s, "Ok")
            }
            Some(s) => (s, "Some"),
            // `Some(&mut x)` itself, of a number, string or `Option` (`let Some(p) = Some(&mut x)
            // else { .. }`).
            None if let Some(s) = scrutinee
                && let ast::Expr::CallExpr(c) = strip_parens(s)
                && c.expr().is_some_and(|f| f.syntax().text() == "Some")
                && self.keep_opt_slot(s) =>
            {
                (SlotShape::Slot, "Some")
            }
            None => match scrutinee.and_then(|s| self.result_slot_local(s)) {
                Some(s) => (s, "Ok"),
                None => return,
            },
        };
        if let ast::Pat::TupleStructPat(tp) = pat
            && tp
                .path()
                .and_then(|p| p.segment())
                .is_some_and(|s| s.syntax().text() == variant)
            && let Some(inner) = tp.fields().next()
        {
            self.bind_slot_shape(&inner, &shape);
        }
    }
}

impl Checker<'_> {
    /// `let g = G { g: (1u8, &mut y) };` / `G { g: &mut w }` with `struct G<T> { g: T }`: the
    /// field's type is a parameter (its `&mut` is erased from the type arguments), so the local
    /// itself remembers which fields hold slots, and `*g.g.1 += 10` / `*g.g += 4` write
    /// through them. Only when every later use of the local reads a field (`g.g`); passed or
    /// called on whole, the field gets a copy as before. After the local is declared.
    pub(super) fn note_generic_field_slots(&mut self, name: &ast::Name, init: Option<&ast::Expr>) {
        let Some(ast::Expr::RecordExpr(r)) = init.map(strip_parens) else {
            return;
        };
        let Some(Ty::Adt(adt, _)) = self.raw.get(&self.range(r.syntax())).map(|t| self.zonk(t))
        else {
            return;
        };
        let Some(def) = self.adts.defs.get(&adt) else { return };
        if def.is_enum {
            return;
        }
        let Some(variant) = def.variants.first().cloned() else { return };
        let mut found: Vec<(String, ast::Expr, SlotShape)> = Vec::new();
        for f in r.record_expr_field_list().iter().flat_map(|l| l.fields()) {
            let (Some(fname), Some(e)) = (f.field_name(), f.expr()) else {
                continue;
            };
            let key = fname.text().to_string();
            let Some(field) = variant.fields.iter().find(|x| x.name == key) else {
                continue;
            };
            if !matches!(field.ty, Ty::Param(_)) {
                continue;
            }
            let shape = match strip_parens(&e) {
                ast::Expr::RefExpr(re) if re.mut_token().is_some() => re
                    .expr()
                    .and_then(|inner| self.raw.get(&self.range(inner.syntax())).cloned())
                    .filter(|t| self.cellable(t))
                    .map(|_| SlotShape::Slot),
                _ => self.literal_slot_shape(&e),
            };
            if let Some(s) = shape {
                found.push((field.js.clone(), e, s));
            }
        }
        let Some(shared) = (!found.is_empty()).then(|| self.field_or_shared_uses(name, &adt)).flatten()
        else {
            return;
        };
        let mut fields = Vec::new();
        for (js, e, s) in found {
            self.keep_slot_shape(&e, &s);
            fields.push((js, s));
        }
        self.slot_struct_locals.insert(name.text().to_string(), fields);
        // `show(&g)` / `g.describe()` with `&self`: a copy with the fields read, which is all a
        // shared borrow can see (it can't write through the `&mut`s).
        if let Some(js) = self.local_slot_read(name.text().to_string().as_str()) {
            for r in shared {
                self.slot_reads.insert(r, js.clone());
            }
        }
    }

    /// The uses of the local `name` after its `let` that take it whole by shared reference
    /// (`&g`, a method of `adt` taking `&self`), as source ranges, when every other use reads one
    /// of its fields (`g.f`) or prints it; None when one doesn't (`&mut g`, `consume(g)`).
    fn field_or_shared_uses(&self, name: &ast::Name, adt: &str) -> Option<Vec<(usize, usize)>> {
        let text = name.text().to_string();
        let stmt = name.syntax().ancestors().find_map(ast::LetStmt::cast)?;
        let after = std::iter::successors(stmt.syntax().next_sibling(), |s| s.next_sibling());
        let mut shared = Vec::new();
        for s in after {
            if !self.scan_whole_uses(&s, self.base, None, &text, adt, &mut shared) {
                return None;
            }
        }
        Some(shared)
    }

    /// `field_or_shared_uses` over `root` (at `base` in the file), through macro arguments
    /// (`println!("{}", g.describe())`). `fmt`: `root` is an argument of that macro.
    fn scan_whole_uses(
        &self,
        root: &SyntaxNode,
        base: usize,
        fmt: Option<&str>,
        text: &str,
        adt: &str,
        out: &mut Vec<(usize, usize)>,
    ) -> bool {
        for n in root.descendants() {
            if let Some(mc) = ast::MacroCall::cast(n.clone()) {
                let mentions = mc.token_tree().is_some_and(|tt| {
                    tt.syntax().descendants_with_tokens().any(|t| {
                        t.as_token().is_some_and(|t| t.kind() == SyntaxKind::IDENT && t.text() == text)
                    })
                });
                if !mentions {
                    continue;
                }
                let mname = crate::macros::macro_name(&mc).unwrap_or_default();
                for a in crate::macros::split_args(self.src, base, &mc) {
                    let (Some(e), _) = crate::macros::parse_arg(&a) else { return false };
                    if !self.scan_whole_uses(e.syntax(), a.start, Some(&mname), text, adt, out) {
                        return false;
                    }
                }
                continue;
            }
            let Some(p) = ast::PathExpr::cast(n) else { continue };
            if !p
                .path()
                .and_then(|p| p.as_single_name_ref())
                .is_some_and(|x| x.text() == text)
            {
                continue;
            }
            let parent = p.syntax().parent();
            let field_base = parent
                .clone()
                .and_then(ast::FieldExpr::cast)
                .is_some_and(|f| f.expr().is_some_and(|b| b.syntax() == p.syntax()));
            // `println!("{:?}", g)`: read where it's printed (`note_slot_read`).
            let printed = parent.is_none()
                && fmt.is_some_and(|m| {
                    matches!(m, "println" | "print" | "eprintln" | "eprint" | "format" | "write" | "writeln" | "panic")
                });
            if field_base || printed {
                continue;
            }
            let shared_ref = parent
                .clone()
                .and_then(ast::RefExpr::cast)
                .is_some_and(|r| r.mut_token().is_none());
            let ref_method = parent.and_then(ast::MethodCallExpr::cast).is_some_and(|m| {
                m.receiver().is_some_and(|r| r.syntax() == p.syntax())
                    && m.name_ref().is_some_and(|x| {
                        self.adts
                            .methods
                            .get(adt)
                            .and_then(|ms| ms.get(x.text().to_string().as_str()))
                            .is_some_and(|m| matches!(m.receiver, Some(crate::adt::Receiver::Ref)))
                    })
            });
            // Given whole to code generic over the struct's parameters (`consume<T>(g: G<T>)`,
            // `bump(&mut g)`, an `impl<T> G<T>` method), which can't write through them either:
            // the same copy. (Its own code reads `self.g` as a plain value, printing it too.)
            if !shared_ref && !ref_method && !self.opaque_whole_use(&p, adt) {
                return false;
            }
            let r = p.syntax().text_range();
            out.push((base + usize::from(r.start()), base + usize::from(r.end())));
        }
        true
    }

    /// Whether the local at `p` (a struct `adt`) is moved or `&mut`-borrowed into a function or
    /// method that only sees `adt`'s type parameters as parameters: a free function's argument
    /// written `G<T>` / `&mut G<T>` with `T` its own, a by-value or `&mut self` method of an
    /// `impl<T> G<T>`, or `drop(g)`.
    fn opaque_whole_use(&self, p: &ast::PathExpr, adt: &str) -> bool {
        let generic = |t: &Ty, params: &[String]| match t {
            Ty::Adt(a, args) => {
                a == adt && args.iter().all(|x| matches!(x, Ty::Param(n) if params.contains(n)))
            }
            _ => false,
        };
        let mut arg = p.syntax().clone();
        let parent = p.syntax().parent();
        if let Some(r) = parent.clone().and_then(ast::RefExpr::cast)
            && r.mut_token().is_some()
        {
            arg = r.syntax().clone();
        } else if let Some(m) = parent.and_then(ast::MethodCallExpr::cast)
            && m.receiver().is_some_and(|r| r.syntax() == p.syntax())
        {
            let Some(name) = m.name_ref() else { return false };
            let Some(method) = self
                .adts
                .methods
                .get(adt)
                .and_then(|ms| ms.get(name.text().to_string().as_str()))
            else {
                return false;
            };
            let params: Vec<String> = method
                .impl_args
                .iter()
                .filter_map(|t| match t {
                    Ty::Param(n) => Some(n.clone()),
                    _ => None,
                })
                .collect();
            return matches!(
                method.receiver,
                Some(crate::adt::Receiver::Value | crate::adt::Receiver::MutRef)
            ) && params.len() == method.impl_args.len();
        }
        let Some(list) = arg.parent().and_then(ast::ArgList::cast) else { return false };
        let Some(ast::Expr::CallExpr(call)) = list.syntax().parent().and_then(ast::Expr::cast)
        else {
            return false;
        };
        let Some(ast::Expr::PathExpr(callee)) = call.expr() else { return false };
        let Some(fname) = callee.path().and_then(|p| p.as_single_name_ref()) else {
            return false;
        };
        let fname = fname.text().to_string();
        if fname == "drop" && arg == *p.syntax() {
            return true;
        }
        let Some(i) = list.args().position(|a| *a.syntax() == arg) else { return false };
        let Some(sig) = self.fns.get(fname.as_str()) else { return false };
        let params: Vec<String> = sig.type_params.iter().map(|t| t.0.clone()).collect();
        sig.params.get(i).is_some_and(|t| generic(t, &params))
    }

    /// The slot shape of field `field` (its JS name) of a local from `note_generic_field_slots`.
    pub(super) fn local_field_slot(&self, e: &ast::Expr, field: &str) -> Option<SlotShape> {
        let ast::Expr::PathExpr(p) = strip_parens(e) else {
            return None;
        };
        let n = p.path()?.as_single_name_ref()?.text().to_string();
        let fields = self.slot_struct_locals.get(&n)?;
        fields.iter().find(|(js, _)| js == field || js.strip_suffix("$f") == Some(field)).map(|(_, s)| s.clone())
    }
}

/// `x` of a `Some(x)` call.
/// A field's written type that holds a tuple with slots: `(u8, &'a mut i32)`, or a `&'a mut` to
/// one (`&'a mut (usize, &'a mut i32)`, an item of a `Vec` of them): the tuple type.
pub(super) fn slot_tuple_field_type(t: ast::Type) -> Option<ast::Type> {
    match t {
        t @ ast::Type::TupleType(_) => Some(t),
        ast::Type::RefType(r) if r.mut_token().is_some() => match r.ty()? {
            t @ ast::Type::TupleType(_) => Some(t),
            _ => None,
        },
        _ => None,
    }
}

/// The values an `if` / `else`, a `match` or a plain block yields: its branches' tails (`None`
/// for any other expression, or an `if` without an `else`).
fn branch_tails(e: &ast::Expr) -> Option<Vec<ast::Expr>> {
    let tail = |b: ast::BlockExpr| b.stmt_list().and_then(|l| l.tail_expr());
    match strip_parens(e) {
        ast::Expr::IfExpr(i) => {
            let mut out = vec![tail(i.then_branch()?)?];
            match i.else_branch()? {
                ast::ElseBranch::Block(b) => out.push(tail(b)?),
                ast::ElseBranch::IfExpr(e) => out.push(ast::Expr::IfExpr(e)),
            }
            Some(out)
        }
        ast::Expr::MatchExpr(m) => m.match_arm_list()?.arms().map(|a| a.expr()).collect(),
        ast::Expr::BlockExpr(b) if b.modifier().is_none() => Some(vec![tail(b)?]),
        _ => None,
    }
}

pub(super) fn some_inner(e: &ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::CallExpr(c) = strip_parens(e) else { return None };
    if c.expr()?.syntax().text() != "Some" {
        return None;
    }
    let mut args = c.arg_list()?.args();
    let x = args.next()?;
    args.next().is_none().then_some(x)
}
