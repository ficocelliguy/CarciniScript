//! Raw pointers: `*const T` / `*mut T` are references that can be `null`. A pointer to a struct,
//! enum, Vec, .. is the object itself; a pointer to a number, string, bool or Option is a cell
//! (`[value]`), like a `&mut` to one, so writes through it reach the place. `ptr::null()` is
//! `null`, `ptr::eq` compares identity, and `transmute` reinterprets same-size numbers. Pointer
//! arithmetic and casts between pointers and integers are rejected: values have no memory layout.
//! A child module of `typeck`.

use std::collections::{HashMap, HashSet};

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericArgs},
};

use super::{Checker, VarKind, simple_place, strip_parens};
use crate::ty::{IntKind, Ty};

/// What the type checker found out about raw pointers, for codegen.
#[derive(Default)]
pub struct Ptrs {
    /// Locals and parameters holding a raw pointer, by declaration range.
    pub locals: HashSet<(usize, usize)>,
    /// Names of struct fields declared with a raw pointer type.
    pub fields: HashSet<String>,
    /// `let` bindings of pointers to cells (numbers, strings, bools, Options): the variable holds
    /// the cell (or `null`), by name range.
    pub cells: HashSet<(usize, usize)>,
    /// Pointer method calls (`p.is_null()`, `p.as_ref()`, ..), by the call's range: whether the
    /// pointee lives in a cell.
    pub methods: HashMap<(usize, usize), bool>,
    /// Assignments `p = q` to a pointer that holds a cell: they re-point it, by the `=`'s range.
    pub repoints: HashSet<(usize, usize)>,
    /// Struct fields holding a pointer to a number, string or bool: a slot over the place, or
    /// null (also in `mut_ref_fields`).
    pub cell_fields: HashSet<String>,
    /// Functions and methods declared `-> *mut T` / `-> *const T`, by name.
    pub ret_fns: HashSet<String>,
    /// `v.as_ptr()` / `v.as_mut_ptr()` of a Vec, array or slice of numbers, strings or bools, by
    /// the call's range: a pointer at element 0 that `add` / `sub` / `offset` can move.
    pub bufs: HashSet<(usize, usize)>,
    /// `p == q` / `p < end` between raw pointers, by the comparison's range: by where they
    /// point.
    pub cmps: HashSet<(usize, usize)>,
    /// `&mut v[i] as *mut T` of a Vec, array or slice, by the `&`'s range: a pointer at element
    /// `i` that can move (`κσ.$placeSlot`).
    pub elems: HashSet<(usize, usize)>,
    /// `c.get()` of the unsafe-cell prelude's `UnsafeCell<T>`, by the call's range: a pointer to
    /// its value, which is a cell over the field when `T` is a number, string, bool or Option.
    pub cell_gets: HashMap<(usize, usize), bool>,
    /// `*e` of a pointer to a number, string, bool or Option that only its type shows (`*v[0]` of a
    /// `Vec<*mut i32>`, `*p` of a `for &p in ..` binding), by the deref's range: the cell's `[0]`.
    pub typed_derefs: HashSet<(usize, usize)>,
    /// Closure parameters declared with a raw pointer type (`|p: *mut i64|`), by declaration
    /// range: a pointer by its type, not a reference to one.
    pub typed_locals: HashSet<(usize, usize)>,
    /// Pointer casts (`p.cast::<U>()`, `p as *const U`) that change what the pointer points at,
    /// by the cast's range: into a wrapper's field, out to the wrapper, an array to its first
    /// element, or elements gathered into an array.
    pub casts: HashMap<(usize, usize), PtrCast>,
    /// `s.as_ptr()` of a string, by range: a pointer into its UTF-8 bytes.
    pub str_ptrs: HashSet<(usize, usize)>,
}

/// Whether a type is a raw pointer (`*const T` / `*mut T`).
pub fn is_ptr_type(t: &ast::Type) -> bool {
    match t {
        ast::Type::PtrType(_) => true,
        ast::Type::ParenType(p) => p.ty().is_some_and(|t| is_ptr_type(&t)),
        _ => false,
    }
}

/// The value an `unsafe { .. }` block (or parentheses) around `e` evaluates to.
pub fn unsafe_tail(e: &ast::Expr) -> ast::Expr {
    match strip_parens(e) {
        ast::Expr::BlockExpr(b)
            if matches!(b.modifier(), Some(ast::BlockModifier::Unsafe(_)))
                && b.stmt_list()
                    .is_some_and(|s| s.statements().next().is_none()) =>
        {
            match b.stmt_list().and_then(|s| s.tail_expr()) {
                Some(t) => unsafe_tail(&t),
                None => strip_parens(e),
            }
        }
        other => other,
    }
}

/// Values JS can't point at (they need a cell), once the type is known.
pub fn cellable(t: &Ty) -> bool {
    matches!(
        t.pointee(),
        Ty::Int(_) | Ty::IntLit | Ty::Float { .. } | Ty::Bool | Ty::Char | Ty::Str | Ty::Option(_)
    )
}

/// `ptr::null()`, `std::ptr::null_mut::<T>()`, `Box::into_raw(b)`: the std function a call names.
fn ptr_fn(c: &ast::CallExpr) -> Option<String> {
    let ast::Expr::PathExpr(p) = c.expr()? else {
        return None;
    };
    let segs: Vec<String> = p
        .path()?
        .segments()
        .filter_map(|s| s.name_ref())
        .map(|n| n.text().to_string())
        .collect();
    let segs: Vec<&str> = segs.iter().map(String::as_str).collect();
    let tail = match segs.as_slice() {
        ["std" | "core", rest @ ..] => rest,
        all => all,
    };
    match tail {
        ["ptr", f @ ("null" | "null_mut")] | [f @ ("null" | "null_mut")] => Some(f.to_string()),
        ["Box", "into_raw"] => Some("into_raw".into()),
        _ => None,
    }
}

/// What a pointer cast between pointees `from` and `to` (both resolved) means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PtrCast {
    /// The same pointee (`cast_mut`, `cast::<T>()` to its own type): the pointer itself.
    Same,
    /// From a transparent wrapper (`MaybeUninit<T>`, `ManuallyDrop<T>`, `UnsafeCell<T>`, a
    /// `#[repr(transparent)]` struct) to what it wraps: the pointer reads and writes that field
    /// (its JS name), and still steps by whole wrappers.
    Project(String),
    /// Back from the wrapped value to its wrapper: the pointer without that field.
    Unproject(String),
    /// `*const [T; N]` to `*const T`: a pointer at the array's first element.
    Decay,
    /// `*const T` to `*const [T; N]`: `N` elements from the pointer on, read as an array.
    Gather,
    /// Anything else needs a memory layout to reinterpret (`*const u8` to `*const u16`).
    Layout,
}

/// The cast from a pointer to `from` to a pointer to `to`.
pub fn cast_kind(from: &Ty, to: &Ty) -> PtrCast {
    let same = match (from, to) {
        (Ty::Var(_) | Ty::Unknown, _) | (_, Ty::Var(_) | Ty::Unknown) => true,
        (Ty::IntLit, Ty::Int(_)) | (Ty::Int(_), Ty::IntLit) => true,
        _ => from == to,
    };
    if same { PtrCast::Same } else { PtrCast::Layout }
}

/// `read_volatile` / `read_unaligned` are `read`, and `write_volatile` / `write_unaligned` are
/// `write`: JS has no caches or alignment to bypass.
pub fn ptr_method_alias(method: &str) -> &str {
    match method {
        "read_volatile" | "read_unaligned" => "read",
        "write_volatile" | "write_unaligned" => "write",
        m => m,
    }
}

/// `&e` / `&mut e` where `e` is not a place (`ptr::read_volatile(&(x + 1.0))`): `e`, whose value
/// a read of the pointer gives.
pub fn ref_of_value(a: &ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::RefExpr(r) = unsafe_tail(a) else {
        return None;
    };
    let inner = r.expr()?;
    match strip_parens(&inner) {
        ast::Expr::PathExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::PrefixExpr(_) => None,
        _ => Some(inner),
    }
}

/// `mem::zeroed()` / `std::mem::zeroed::<T>()`.
fn zeroed_call(c: &ast::CallExpr) -> bool {
    let Some(ast::Expr::PathExpr(p)) = c.expr() else {
        return false;
    };
    p.path().is_some_and(|p| {
        p.segment()
            .and_then(|s| s.name_ref())
            .is_some_and(|n| n.text() == "zeroed")
            && p.qualifier().is_none_or(|q| q.syntax().text().to_string().ends_with("mem"))
    })
}

/// The size in bytes of a type `transmute` can reinterpret, and its runtime name.
fn layout(t: &Ty) -> Option<(u32, &'static str)> {
    Some(match t {
        Ty::Int(k) => match k {
            IntKind::I8 => (1, "i8"),
            IntKind::U8 => (1, "u8"),
            IntKind::I16 => (2, "i16"),
            IntKind::U16 => (2, "u16"),
            IntKind::I32 => (4, "i32"),
            IntKind::U32 => (4, "u32"),
            IntKind::I64 | IntKind::Isize => (8, "i64"),
            IntKind::U64 | IntKind::Usize => (8, "u64"),
            IntKind::I128 => (16, "i128"),
            IntKind::U128 => (16, "u128"),
        },
        Ty::Float { f32: true } => (4, "f32"),
        Ty::Float { f32: false } => (8, "f64"),
        Ty::Char => (4, "char"),
        Ty::Bool => (1, "bool"),
        _ => return None,
    })
}

/// The runtime name of a type `transmute` handles (`"f32"`, `"u64"`, ..).
pub fn transmute_name(t: &Ty) -> Option<&'static str> {
    layout(t).map(|l| l.1)
}

impl Checker<'_> {
    /// Whether `e` is a raw pointer: a pointer local or field, a cast to a pointer type,
    /// `ptr::null()`, `Box::into_raw(..)`.
    pub(super) fn is_ptr(&self, e: &ast::Expr) -> bool {
        self.is_ptr_syntax(e) || self.typed_ptr(e)
    }

    /// Whether `e`, already checked, has a raw pointer type (`v[0]` of a `Vec<*mut i32>`, `pair.0`
    /// of a `(*mut u8, usize)`).
    pub(super) fn typed_ptr(&self, e: &ast::Expr) -> bool {
        let e = unsafe_tail(e);
        self.raw
            .get(&self.range(e.syntax()))
            .is_some_and(|t| matches!(self.shallow(t), Ty::Ptr { .. }))
    }

    /// `is_ptr` by the expression's shape.
    pub(super) fn is_ptr_syntax(&self, e: &ast::Expr) -> bool {
        match unsafe_tail(e) {
            ast::Expr::PathExpr(p) => p
                .path()
                .and_then(|p| p.as_single_name_ref())
                .and_then(|n| self.lookup(n.text().to_string().as_str()))
                .and_then(|l| l.decl)
                .is_some_and(|d| self.ptrs.locals.contains(&d)),
            ast::Expr::CastExpr(c) => c.ty().is_some_and(|t| is_ptr_type(&t)),
            ast::Expr::FieldExpr(f) => f
                .name_ref()
                .is_some_and(|n| self.ptrs.fields.contains(n.text().to_string().as_str())),
            ast::Expr::CallExpr(c) => ptr_fn(&c).is_some() || self.ptr_ret_call(&c),
            ast::Expr::MethodCallExpr(m) => {
                self.ptr_made(&m)
                    || self.ptrs.cell_gets.contains_key(&self.range(m.syntax()))
                    || (m.name_ref().is_some_and(|n| {
                        matches!(n.text().as_ref(), "cast" | "cast_mut" | "cast_const")
                    }) && self.ptrs.methods.contains_key(&self.range(m.syntax())))
                    || m.name_ref()
                        .is_some_and(|n| self.ptrs.ret_fns.contains(n.text().to_string().as_str()))
            }
            _ => false,
        }
    }

    /// A method call that makes a pointer into a buffer: `v.as_ptr()`, or `p.add(n)` / `sub` /
    /// `offset` of one (checked already).
    pub(super) fn ptr_made(&self, m: &ast::MethodCallExpr) -> bool {
        let r = self.range(m.syntax());
        if self.ptrs.bufs.contains(&r) || self.ptrs.cell_gets.get(&r) == Some(&true) {
            return true;
        }
        m.name_ref().is_some_and(|n| {
            matches!(
                n.text().to_string().as_str(),
                "add" | "sub" | "offset" | "wrapping_add" | "wrapping_sub" | "wrapping_offset" | "cast"
                    | "cast_mut" | "cast_const"
            )
        }) && self.ptrs.methods.contains_key(&r)
    }

    /// `v.as_ptr()` / `v.as_mut_ptr()` of a Vec, array or slice: a pointer at its first element, `e`.
    pub(super) fn buf_ptr(&mut self, m: &ast::MethodCallExpr, e: Ty) -> Option<Ty> {
        let r = self.range(m.syntax());
        self.ptrs.bufs.insert(r);
        let mutable = m.name_ref().is_some_and(|n| n.text() == "as_mut_ptr");
        Some(Ty::ptr(mutable, e))
    }

    /// `c.get()` of an `UnsafeCell<T>`: a pointer to the value (a cell for a number, string, bool
    /// or Option).
    pub(super) fn unsafe_cell_get(&mut self, m: &ast::MethodCallExpr, t: Ty) -> Ty {
        let r = self.range(m.syntax());
        let in_cell = self.cellable(&t);
        self.ptrs.cell_gets.insert(r, in_cell);
        Ty::ptr(true, t)
    }

    /// The value of a raw pointer field holding a number, string or bool (`Counter { p: &mut x
    /// }`, `p: &s`, `p: q`, `p: ptr::null()`, `p: Box::into_raw(..)`): kept as a slot over the
    /// place, as for a `&mut i32` field (`&s` too, and a pointer local's cell).
    pub(super) fn keep_ptr_slot(&mut self, e: &ast::Expr) {
        let e = unsafe_tail(e);
        let e = match &e {
            ast::Expr::CastExpr(c) => match c.expr() {
                Some(x) => unsafe_tail(&x),
                None => return,
            },
            _ => e,
        };
        if let ast::Expr::CallExpr(c) = &e
            && ptr_fn(c).is_some()
        {
            return;
        }
        self.shared_slot_ok = true;
        self.keep_slot(&e);
        self.shared_slot_ok = false;
    }

    /// A call of one of your functions declared `-> *mut T` / `-> *const T` (by its last path
    /// segment: `f()`, `S::f()`).
    fn ptr_ret_call(&self, c: &ast::CallExpr) -> bool {
        let Some(ast::Expr::PathExpr(p)) = c.expr() else {
            return false;
        };
        p.path()
            .and_then(|p| p.segment())
            .and_then(|s| s.name_ref())
            .is_some_and(|n| self.ptrs.ret_fns.contains(n.text().to_string().as_str()))
    }

    /// `e`, a pointer to a number, string, bool or Option, is passed around as its cell: mark
    /// what it points at to live in one.
    pub(super) fn ptr_cell(&mut self, e: &ast::Expr) {
        // A pointer only its type shows (`v[0]` of a `Vec<*mut i32>`, `*p` of a `&*mut i32`): it
        // holds the cell already.
        if !matches!(strip_parens(e), ast::Expr::RefExpr(_) | ast::Expr::CastExpr(_))
            && !self.is_ptr_syntax(e)
            && self.typed_ptr(e)
        {
            return;
        }
        match strip_parens(e) {
            ast::Expr::RefExpr(r) => {
                let Some(inner) = r.expr() else { return };
                match strip_parens(&inner) {
                    ast::Expr::PathExpr(p) => {
                        let local = p
                            .path()
                            .and_then(|p| p.as_single_name_ref())
                            .and_then(|n| self.lookup(n.text().to_string().as_str()).cloned());
                        match local {
                            // `&*p` / `&r` with `r` a reference: the cell it holds.
                            Some(l) if l.reference.is_some() => {
                                let rr = self.range(p.syntax());
                                self.cell_args.insert(rr);
                            }
                            Some(_) => self.box_if_needed(&inner),
                            None => self.error(
                                inner.syntax(),
                                "a raw pointer to a `static` or `const` isn't supported yet",
                            ),
                        }
                    }
                    // `&mut *q`: q's cell.
                    ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(ast::UnaryOp::Deref) => {
                        if let Some(inner) = pe.expr() {
                            self.ptr_cell(&inner);
                        }
                    }
                    // `&mut v[i] as *mut i32`: a getter/setter cell over the slot.
                    // (`addr_of_mut!((*p.add(2)).id)`: a field behind any pointer.)
                    other @ (ast::Expr::FieldExpr(_) | ast::Expr::IndexExpr(_))
                        if simple_place(&other)
                            || matches!(&other, ast::Expr::FieldExpr(f) if f.expr().is_some_and(|x| {
                                matches!(strip_parens(&x), ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(ast::UnaryOp::Deref))
                            })) =>
                    {
                        let rr = self.range(r.syntax());
                        self.slot_args.insert(rr);
                        if let ast::Expr::IndexExpr(ix) = &other
                            && let Some(base) = ix.base()
                            && let Some(t) = self.raw.get(&self.range(base.syntax())).cloned()
                            && matches!(self.zonk(&t), Ty::Vec(_))
                        {
                            self.ptrs.elems.insert(rr);
                        }
                    }
                    other => self.error(
                        other.syntax(),
                        "a raw pointer to a number, string or bool here isn't supported yet (point at a local variable)",
                    ),
                }
            }
            ast::Expr::PathExpr(p) => {
                if let Some(l) = p
                    .path()
                    .and_then(|p| p.as_single_name_ref())
                    .and_then(|n| self.lookup(n.text().to_string().as_str()).cloned())
                    && l.reference.is_some()
                {
                    let rr = self.range(p.syntax());
                    self.cell_args.insert(rr);
                }
            }
            ast::Expr::CastExpr(c) => {
                if let Some(inner) = c.expr() {
                    self.ptr_cell(&inner);
                }
            }
            ast::Expr::CallExpr(c) if ptr_fn(&c).is_some() => {}
            // `let p: *const i32 = mem::zeroed();`: null.
            ast::Expr::CallExpr(c) if zeroed_call(&c) => {}
            // `v.as_ptr()`, `p.add(n)`: a pointer into a buffer, already a cell.
            ast::Expr::MethodCallExpr(m) if self.ptr_made(&m) => {}
            // A call of your `-> *mut i32` (it returns the slot), a pointer field (it holds one).
            ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) | ast::Expr::FieldExpr(_)
                if self.is_ptr(e) =>
            {
                // (A pointer field holds its slot: passed on, not read through `[1]`.)
                if !self.keep_slot(e) && matches!(strip_parens(e), ast::Expr::FieldExpr(_)) {
                    let r = self.range(strip_parens(e).syntax());
                    self.slot_keeps.insert(r);
                }
            }
            // `unsafe { &mut *q }`
            ast::Expr::BlockExpr(b) => {
                if let Some(tail) = b.stmt_list().and_then(|s| s.tail_expr()) {
                    self.ptr_cell(&tail);
                }
            }
            other => self.error(
                other.syntax(),
                "a raw pointer to a number, string or bool from here isn't supported yet (point at a local variable)",
            ),
        }
    }

    /// A `let` binding a raw pointer: remember it, and (for a cell's pointer) how its value is
    /// passed.
    pub(super) fn ptr_let(&mut self, l: &ast::LetStmt, name: &ast::Name, ty: &Ty) -> bool {
        let declared = l.ty().is_some_and(|t| is_ptr_type(&t));
        let init = l.initializer();
        // `let p: *mut i32 = &x;`: a shared reference doesn't coerce to a `*mut`.
        if let Some(ast::Type::PtrType(pt)) = l.ty()
            && pt.mut_token().is_some()
            && let Some(ast::Expr::RefExpr(r)) = init.as_ref().map(strip_parens)
            && r.mut_token().is_none()
            && r.raw_token().is_none()
        {
            let found = r
                .expr()
                .and_then(|x| self.raw.get(&self.range(x.syntax())).cloned())
                .unwrap_or(Ty::Unknown);
            let msg = format!(
                "mismatched types: expected raw pointer `{}`, found reference `&{}` (types differ in mutability)",
                self.describe(ty),
                self.describe(&found)
            );
            self.error(r.syntax(), msg);
        }
        // `let r = unsafe { &mut *p };`: `r` holds p's cell too.
        let reborrow = init.as_ref().is_some_and(|i| match unsafe_tail(i) {
            ast::Expr::RefExpr(r) => match r.expr().map(|e| strip_parens(&e)) {
                Some(ast::Expr::PrefixExpr(pe)) => {
                    pe.op_kind() == Some(ast::UnaryOp::Deref)
                        && pe.expr().is_some_and(|x| self.is_ptr(&x))
                }
                _ => false,
            },
            _ => false,
        });
        if !declared && !reborrow && !init.as_ref().is_some_and(|i| self.is_ptr(i)) {
            return false;
        }
        let d = self.range(name.syntax());
        self.ptrs.locals.insert(d);
        if self.cellable(ty) {
            self.ptrs.cells.insert(d);
            // (`let q = h.count_ptr();`: the slot it returns is the cell, read through `[0]`.)
            self.slot_bindings.remove(&d);
            if let Some(init) = &init {
                self.ptr_cell(init);
            }
        }
        true
    }

    /// `c.p = &mut y` with `p: *mut i32`: the field takes the new slot (after both sides are
    /// checked).
    pub(super) fn ptr_assign_field(&mut self, b: &ast::BinExpr) {
        if let (Some(ast::Expr::FieldExpr(f)), Some(rhs)) = (b.lhs(), b.rhs())
            && f
                .name_ref()
                .is_some_and(|n| self.ptrs.cell_fields.contains(n.text().to_string().as_str()))
        {
            let r = self.range(f.syntax());
            self.slot_keeps.insert(r);
            self.keep_ptr_slot(&rhs);
        }
    }

    /// `p = q` with `p` a pointer local holding a cell: re-point it.
    pub(super) fn ptr_assign(&mut self, b: &ast::BinExpr) {
        let (Some(ast::Expr::PathExpr(p)), Some(rhs)) = (b.lhs(), b.rhs()) else {
            return;
        };
        let Some(local) = p
            .path()
            .and_then(|p| p.as_single_name_ref())
            .and_then(|n| self.lookup(n.text().to_string().as_str()).cloned())
        else {
            return;
        };
        // (A pointer parameter of a number holds its cell too: `p = p.add(1)` moves it.)
        if local.decl.is_some_and(|d| {
            self.ptrs.cells.contains(&d) || self.ptrs.locals.contains(&d) && self.cellable(&local.ty)
        }) {
            let r = self.range(b.syntax());
            self.ptrs.repoints.insert(r);
            self.ptr_cell(&rhs);
        }
    }

    /// `p == q` / `p < end` between raw pointers (both checked, `t` the pointee): compared by
    /// where they point, so each side is passed as its cell.
    pub(super) fn ptr_cmp(&mut self, b: &ast::BinExpr, lhs: &ast::Expr, rhs: &ast::Expr, t: &Ty) {
        if self.cellable(t) {
            self.ptr_cell(lhs);
            self.ptr_cell(rhs);
        }
        let r = self.range(b.syntax());
        self.ptrs.cmps.insert(r);
    }

    /// `p.is_null()`, `p.as_ref()`, `p.as_mut()` on a raw pointer; `None` for other methods.
    pub(super) fn ptr_method(
        &mut self,
        m: &ast::MethodCallExpr,
        recv: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<Ty> {
        if !self.is_ptr(recv) {
            return None;
        }
        let t = self.infer(recv, None);
        self.ptr_method_on(m, recv, method, args, t)
    }

    /// The same, with the pointer's type known: `v.as_ptr().add(1)` (only a checked receiver
    /// shows it makes a pointer).
    pub(super) fn ptr_method_on(
        &mut self,
        m: &ast::MethodCallExpr,
        recv: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
        t: Ty,
    ) -> Option<Ty> {
        let method = ptr_method_alias(method);
        // (The pointer's type, and what it points at.)
        let ptr_t = match self.shallow(&t) {
            p @ Ty::Ptr { .. } => p,
            other => Ty::ptr(true, other),
        };
        let t = ptr_t.pointee().clone();
        let in_cell = self.cellable(&t);
        let out = match method {
            "is_null" => Ty::Bool,
            "as_ref" | "as_mut" => {
                if matches!(self.zonk(&t), Ty::Option(_)) {
                    self.error(
                        m.syntax(),
                        "`as_ref()` on a pointer to an `Option` isn't supported (`Option<Option<T>>` has no JS representation)",
                    );
                }
                // `if let Some(n) = p.as_mut()` of a number, string or bool: `n` binds a slot
                // over the place (`κσ.$ptrSlot`), so writes through `*n` reach it.
                if method == "as_mut" && in_cell {
                    let r = self.range(m.syntax());
                    self.slot_calls.insert(r);
                }
                // (A `NonNull`'s are never `None`: `&T` itself.)
                if matches!(ptr_t, Ty::Ptr { nonnull: true, .. }) {
                    t.clone()
                } else {
                    Ty::Option(Box::new(t.clone()))
                }
            }
            // `nn.as_ptr()`: the `*mut T` it holds.
            "as_ptr" if matches!(ptr_t, Ty::Ptr { nonnull: true, .. }) => {
                self.arg_count(m.syntax(), "method", 0, args.len());
                Ty::ptr(true, t.clone())
            }
            "read" => t,
            "write" => {
                if let Some(a) = args.first() {
                    self.check(a, &t);
                }
                Ty::Unit
            }
            // Within one buffer (`v.as_ptr()`): the slot at another index, or the distance.
            "add" | "sub" | "offset" | "wrapping_add" | "wrapping_sub" | "wrapping_offset" =>             {
                let n = if matches!(method, "offset" | "wrapping_offset") {
                    Ty::Int(IntKind::Isize)
                } else {
                    Ty::Int(IntKind::Usize)
                };
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &n);
                }
                ptr_t.clone()
            }
            "offset_from" => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &ptr_t);
                    if in_cell {
                        self.ptr_cell(a);
                    }
                }
                Ty::Int(IntKind::Isize)
            }
            // `p.replace(v)`: the old value, `v` in its place; `p.swap(q)`: the two places
            // exchange values.
            // `src.copy_to(dst, n)` / `dst.copy_from(src, n)` (and `_nonoverlapping`).
            "copy_to" | "copy_to_nonoverlapping" | "copy_from" | "copy_from_nonoverlapping" => {
                self.arg_count(m.syntax(), "method", 2, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &ptr_t);
                    if in_cell {
                        self.ptr_cell(a);
                    }
                }
                if let Some(n) = args.get(1) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                Ty::Unit
            }
            "write_bytes" => {
                self.arg_count(m.syntax(), "method", 2, args.len());
                if let Some(b) = args.first() {
                    self.check(b, &Ty::Int(IntKind::U8));
                }
                if let Some(n) = args.get(1) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                self.check_write_bytes(m.syntax(), &ptr_t, args.first());
                Ty::Unit
            }
            "len" if matches!(t, Ty::Vec(_)) => {
                self.arg_count(m.syntax(), "method", 0, args.len());
                Ty::Int(IntKind::Usize)
            }
            "replace" => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &t);
                }
                t.clone()
            }
            "swap" => {
                self.arg_count(m.syntax(), "method", 1, args.len());
                if let Some(a) = args.first() {
                    self.check(a, &ptr_t);
                    if in_cell {
                        self.ptr_cell(a);
                    }
                }
                Ty::Unit
            }
            "cast_mut" | "cast_const" => {
                self.arg_count(m.syntax(), "method", 0, args.len());
                match &ptr_t {
                    Ty::Ptr { nonnull, inner, .. } => Ty::Ptr {
                        mutable: method == "cast_mut",
                        nonnull: *nonnull,
                        inner: inner.clone(),
                    },
                    p => p.clone(),
                }
            }
            "cast" => {
                self.arg_count(m.syntax(), "method", 0, args.len());
                let to = m
                    .generic_arg_list()
                    .and_then(|l| l.generic_args().next())
                    .and_then(|g| match g {
                        ast::GenericArg::TypeArg(ta) => ta.ty(),
                        _ => None,
                    })
                    .map(|ty| self.lower_type(&ty));
                // (`p.cast()` with the target left to inference: settled at the end of the
                // function, once the pointer it makes is known.)
                let z = match to {
                    Some(to) => {
                        if !self.settle_cast(m.syntax(), &t, &to) {
                            return Some(Ty::Unknown);
                        }
                        self.zonk(&to)
                    }
                    None => {
                        let to = self.fresh(VarKind::General);
                        self.pending_casts.push((m.syntax().clone(), t.clone(), to.clone()));
                        to
                    }
                };
                match &ptr_t {
                    Ty::Ptr { mutable, nonnull, .. } => Ty::Ptr {
                        mutable: *mutable,
                        nonnull: *nonnull,
                        inner: Box::new(z),
                    },
                    p => p.clone(),
                }
            }
            "byte_add" | "byte_sub" | "addr" => {
                let msg = format!(
                    "`{method}()` on a raw pointer isn't supported: values have no memory layout to point into (use indices into the Vec)"
                );
                self.error(m.syntax(), msg);
                for a in args {
                    self.infer(a, None);
                }
                return Some(Ty::Unknown);
            }
            _ => return None,
        };
        if in_cell {
            self.ptr_cell(recv);
        }
        let r = self.range(m.syntax());
        self.ptrs.methods.insert(r, in_cell);
        Some(out)
    }

    /// The field a transparent wrapper type wraps (its JS name) and that field's type:
    /// `MaybeUninit<T>`, `ManuallyDrop<T>`, `UnsafeCell<T>` (their preludes' `value`), or a
    /// `#[repr(transparent)]` struct of the file.
    pub(super) fn transparent_field(&mut self, t: &Ty) -> Option<(String, Ty)> {
        let Ty::Adt(name, targs) = self.shallow(t) else {
            return None;
        };
        let field = if matches!(name.as_str(), "MaybeUninit" | "ManuallyDrop" | "UnsafeCell") {
            "value".to_string()
        } else {
            let src = self.src;
            let root = self
                .file_root
                .get_or_init(|| ast::SourceFile::parse(src, crate::macros::EDITION).tree().syntax().clone())
                .clone();
            crate::layout::is_transparent_wrapper(&name, &root)?
        };
        if !self.adts.defs.get(&name).is_some_and(|d| !d.is_enum) {
            return None;
        }
        let v = self.variant_inst(&name, 0, &targs);
        let (_, f) = v.field(&field)?;
        Some((f.js.clone(), f.ty.clone()))
    }

    /// `p.cast::<U>()` (the call `node`) of a pointer to `from`: how the pointer is converted,
    /// recorded for codegen; false (after an error) when it needs a memory layout.
    fn settle_cast(&mut self, node: &ra_ap_syntax::SyntaxNode, from: &Ty, to: &Ty) -> bool {
        let (f, z) = (self.zonk(from), self.zonk(to));
        let kind = self.ptr_cast(&f, &z);
        if kind != PtrCast::Same {
            let r = self.range(node);
            self.ptrs.casts.insert(r, kind.clone());
        }
        if kind == PtrCast::Layout {
            let msg = format!(
                "`cast()` from a pointer to `{}` to a pointer to `{}` isn't supported: values have no memory layout to reinterpret",
                self.describe(&f),
                self.describe(&z)
            );
            self.error(node, msg);
            return false;
        }
        if kind == PtrCast::Same {
            self.unify(&f, &z);
        }
        true
    }

    /// The `p.cast()` calls whose target type was left to inference (`pending_casts`).
    pub(super) fn resolve_casts(&mut self) {
        for (node, from, to) in std::mem::take(&mut self.pending_casts) {
            self.settle_cast(&node, &from, &to);
        }
    }

    /// What a cast from a pointer to `from` to a pointer to `to` does (see `PtrCast`), unifying
    /// the pointees it relates.
    pub(super) fn ptr_cast(&mut self, from: &Ty, to: &Ty) -> PtrCast {
        let (from, to) = (self.zonk(from), self.zonk(to));
        if cast_kind(&from, &to) == PtrCast::Same {
            return PtrCast::Same;
        }
        if let Some((f, inner)) = self.transparent_field(&from)
            && cast_kind(&self.zonk(&inner), &to) == PtrCast::Same
        {
            self.unify(&inner, &to);
            return PtrCast::Project(f);
        }
        if let Some((f, inner)) = self.transparent_field(&to)
            && cast_kind(&from, &self.zonk(&inner)) == PtrCast::Same
        {
            self.unify(&from, &inner);
            return PtrCast::Unproject(f);
        }
        if let Ty::Vec(e) = &from
            && cast_kind(e, &to) == PtrCast::Same
        {
            self.unify(e, &to);
            return PtrCast::Decay;
        }
        if let Ty::Vec(e) = &to
            && cast_kind(&from, e) == PtrCast::Same
        {
            self.unify(&from, e);
            return PtrCast::Gather;
        }
        PtrCast::Layout
    }

    /// `write_bytes(p, b, n)` on a `*mut T`: zeroing works for any `T`; another byte only for a
    /// `u8` / `i8` buffer (anything else needs a memory layout).
    fn check_write_bytes(&mut self, n: &ra_ap_syntax::SyntaxNode, p: &Ty, byte: Option<&ast::Expr>) {
        let zero = byte.is_some_and(|b| {
            matches!(strip_parens(b), ast::Expr::Literal(l) if l.syntax().text().to_string().trim_end_matches("u8") == "0")
        });
        let elem = self.zonk(self.shallow(p).pointee());
        if !zero && !matches!(elem, Ty::Int(IntKind::U8 | IntKind::I8) | Ty::Unknown) {
            let msg = format!(
                "`write_bytes` of a non-zero byte into `{}` values isn't supported: values have no memory layout to fill (only zeroing, or `u8` / `i8` buffers)",
                self.describe(&elem)
            );
            self.error(n, msg);
        }
    }

    /// `ptr::null()`, `ptr::eq(a, b)`, `Box::into_raw(b)`, `Box::from_raw(p)`,
    /// `mem::transmute(x)`.
    pub(super) fn ptr_call(
        &mut self,
        c: &ast::CallExpr,
        tail: &[&str],
        args: &[ast::Expr],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let count = |c2: &mut Self, n: usize| c2.arg_count(c.syntax(), "function", n, args.len());
        let turbofish: Vec<ast::Type> = match c.expr() {
            Some(ast::Expr::PathExpr(p)) => p
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.generic_arg_list())
                .map(|l| {
                    l.generic_args()
                        .filter_map(|g| match g {
                            ast::GenericArg::TypeArg(ta) => ta.ty(),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        Some(match tail {
            // `mem::zeroed::<T>()`: the type's all-zeros value, built at the call from the type;
            // the maybe-uninit prelude's `mem::__uninit()`: an empty slot (`undefined`).
            ["mem", "zeroed" | "__uninit"] | ["zeroed"] => {
                count(self, 0);
                match (turbofish.first(), expected) {
                    (Some(t), _) => self.lower_type(t),
                    (None, Some(t)) => t.clone(),
                    (None, None) => self.fresh(VarKind::General),
                }
            }
            ["ptr", f @ ("null" | "null_mut")] => {
                count(self, 0);
                let mutable = *f == "null_mut";
                match turbofish.first() {
                    Some(t) => {
                        let t = self.lower_type(t);
                        Ty::ptr(mutable, t)
                    }
                    None => match expected {
                        Some(t) => t.clone(),
                        None => {
                            let v = self.fresh(VarKind::General);
                            Ty::ptr(mutable, v)
                        }
                    },
                }
            }
            // `NonNull::new(p)`: `p`, which is `None` when null; `new_unchecked(p)`: `p`.
            ["NonNull", f @ ("new" | "new_unchecked")] => {
                count(self, 1);
                let t = match (args.first(), turbofish.first()) {
                    (Some(a), Some(t)) => {
                        let t = self.lower_type(t);
                        let p = Ty::ptr(true, t);
                        self.check(a, &p)
                    }
                    (Some(a), None) => self.infer(a, None),
                    (None, _) => Ty::Unknown,
                };
                let nn = Ty::Ptr {
                    mutable: true,
                    nonnull: true,
                    inner: Box::new(self.shallow(&t).pointee().clone()),
                };
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                if *f == "new" { Ty::Option(Box::new(nn)) } else { nn }
            }
            // `NonNull::from(&mut x)`: a pointer to `x`, as `&mut x as *mut T` is.
            ["NonNull", "from"] => {
                count(self, 1);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                Ty::Ptr {
                    mutable: true,
                    nonnull: true,
                    inner: Box::new(t),
                }
            }
            // `NonNull::dangling()`: a pointer nothing may be read through.
            ["NonNull", "dangling"] => {
                count(self, 0);
                let inner = match (turbofish.first(), expected.map(|e| self.shallow(e))) {
                    (Some(t), _) => self.lower_type(t),
                    (None, Some(Ty::Ptr { inner, .. })) => *inner,
                    _ => self.fresh(VarKind::General),
                };
                Ty::Ptr {
                    mutable: true,
                    nonnull: true,
                    inner: Box::new(inner),
                }
            }
            // `slice::from_raw_parts(p, n)`: the `n` elements from `p` on, a view of the buffer.
            ["slice", "from_raw_parts" | "from_raw_parts_mut"]
            | ["from_raw_parts" | "from_raw_parts_mut"] => {
                count(self, 2);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(n) = args.get(1) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                let elem = self.shallow(&t).pointee().clone();
                if let Some(a) = args.first()
                    && self.cellable(&elem)
                {
                    self.ptr_cell(a);
                }
                Ty::Vec(Box::new(elem))
            }
            // `ptr::slice_from_raw_parts(p, n)`: a pointer to that slice.
            ["ptr", f @ ("slice_from_raw_parts" | "slice_from_raw_parts_mut")] => {
                count(self, 2);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(n) = args.get(1) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                let elem = self.shallow(&t).pointee().clone();
                if let Some(a) = args.first()
                    && self.cellable(&elem)
                {
                    self.ptr_cell(a);
                }
                Ty::ptr(f.ends_with("_mut"), Ty::Vec(Box::new(elem)))
            }
            // `ptr::copy(src, dst, n)` (memmove) / `copy_nonoverlapping`.
            ["ptr", "copy" | "copy_nonoverlapping"] => {
                count(self, 3);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(d) = args.get(1) {
                    self.check(d, &t);
                }
                if let Some(n) = args.get(2) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                if self.cellable(&t) {
                    for a in args.iter().take(2) {
                        self.ptr_cell(a);
                    }
                }
                Ty::Unit
            }
            // `ptr::write_bytes(p, 0, n)`: `n` all-zero values.
            ["ptr", "write_bytes"] => {
                count(self, 3);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(b) = args.get(1) {
                    self.check(b, &Ty::Int(IntKind::U8));
                }
                if let Some(n) = args.get(2) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                self.check_write_bytes(c.syntax(), &t, args.get(1));
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                Ty::Unit
            }
            // `Vec::from_raw_parts(p, len, cap)`: the Vec `p` points into the start of.
            ["Vec", "from_raw_parts"] => {
                count(self, 3);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                for n in args.iter().skip(1).take(2) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                Ty::Vec(Box::new(self.shallow(&t).pointee().clone()))
            }
            ["ptr", "eq" | "addr_eq"] => {
                count(self, 2);
                let t = self.fresh(VarKind::General);
                for a in args.iter().take(2) {
                    self.check(a, &t);
                }
                if self.cellable(&t) {
                    for a in args.iter().take(2) {
                        self.ptr_cell(a);
                    }
                }
                Ty::Bool
            }
            ["ptr", "read" | "read_volatile" | "read_unaligned"] => {
                count(self, 1);
                // `ptr::read_volatile(&e)` (libm's `force_eval!`): the value of `e`.
                if let Some(inner) = args.first().and_then(ref_of_value) {
                    return Some(self.infer(&inner, None));
                }
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                let t = self.shallow(&t);
                t.pointee().clone()
            }
            ["ptr", "write" | "write_volatile" | "write_unaligned"] => {
                count(self, 2);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                let t = self.shallow(&t).pointee().clone();
                if let Some(v) = args.get(1) {
                    self.check(v, &t);
                }
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                Ty::Unit
            }
            ["ptr", "swap" | "swap_nonoverlapping"] => {
                count(self, 2 + usize::from(tail[1] == "swap_nonoverlapping"));
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if let Some(b) = args.get(1) {
                    self.check(b, &t);
                }
                if let Some(n) = args.get(2) {
                    self.check(n, &Ty::Int(IntKind::Usize));
                }
                if self.cellable(&t) {
                    for a in args.iter().take(2) {
                        self.ptr_cell(a);
                    }
                }
                Ty::Unit
            }
            ["ptr", "replace"] => {
                count(self, 2);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                let t = self.shallow(&t).pointee().clone();
                if let Some(v) = args.get(1) {
                    self.check(v, &t);
                }
                if let Some(a) = args.first()
                    && self.cellable(&t)
                {
                    self.ptr_cell(a);
                }
                t
            }
            ["Box", f @ ("into_raw" | "leak")] => {
                count(self, 1);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                if *f == "into_raw" { Ty::ptr(true, t) } else { t }
            }
            ["Box", "from_raw"] => {
                count(self, 1);
                let t = match args.first() {
                    Some(a) => self.infer(a, None),
                    None => Ty::Unknown,
                };
                self.shallow(&t).pointee().clone()
            }
            ["mem", "transmute"] => {
                count(self, 1);
                let from = match (args.first(), turbofish.first()) {
                    (Some(a), Some(t)) => {
                        let t = self.lower_type(t);
                        self.check(a, &t)
                    }
                    (Some(a), None) => self.infer(a, None),
                    (None, _) => Ty::Unknown,
                };
                let to = match (turbofish.get(1), expected) {
                    (Some(t), _) => self.lower_type(t),
                    (None, Some(t)) => t.clone(),
                    (None, None) => self.fresh(VarKind::General),
                };
                let (f, t) = (self.zonk(&from).default_lit(), self.zonk(&to));
                if matches!(t, Ty::Var(_)) {
                    self.error(
                        c.syntax(),
                        "type annotations needed: `transmute`'s target type (annotate the binding)",
                    );
                    return Some(to);
                }
                match (layout(&f), layout(&t)) {
                    (Some((a, _)), Some((b, _))) if a == b => {}
                    (Some((a, _)), Some((b, _))) => {
                        let msg = format!(
                            "cannot transmute between types of different sizes, or dependently-sized types (`{}` is {} bits, `{}` is {} bits)",
                            self.describe(&f),
                            a * 8,
                            self.describe(&t),
                            b * 8
                        );
                        self.error(c.syntax(), msg);
                    }
                    _ => {
                        let msg = format!(
                            "`transmute` from `{}` to `{}` isn't supported: values have no memory layout to reinterpret (only numbers, `char` and `bool` of the same size)",
                            self.describe(&f),
                            self.describe(&t)
                        );
                        self.error(c.syntax(), msg);
                    }
                }
                to
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_kind_same_pointee_only() {
        let u8t = Ty::Int(IntKind::U8);
        assert_eq!(cast_kind(&u8t, &u8t), PtrCast::Same);
        assert_eq!(cast_kind(&Ty::IntLit, &u8t), PtrCast::Same);
        assert_eq!(cast_kind(&u8t, &Ty::Unknown), PtrCast::Same);
        assert_eq!(cast_kind(&u8t, &Ty::Int(IntKind::U16)), PtrCast::Layout);
        assert_eq!(cast_kind(&Ty::Adt("A".into(), vec![]), &Ty::Adt("B".into(), vec![])), PtrCast::Layout);
        assert_eq!(cast_kind(&Ty::Float { f32: false }, &Ty::Int(IntKind::U64)), PtrCast::Layout);
    }
}

#[cfg(test)]
mod display_tests {
    use crate::ty::{IntKind, Ty};

    #[test]
    fn pointer_types_display_like_rustc() {
        let i = Ty::Int(IntKind::I32);
        assert_eq!(Ty::ptr(true, i.clone()).describe(), "*mut i32");
        assert_eq!(Ty::ptr(false, i.clone()).describe(), "*const i32");
        let nn = Ty::Ptr { mutable: true, nonnull: true, inner: Box::new(Ty::Adt("Node".into(), vec![])) };
        assert_eq!(nn.describe(), "NonNull<Node>");
        assert_eq!(Ty::Vec(Box::new(Ty::ptr(true, i.clone()))).describe(), "Vec<*mut i32>");
        assert_eq!(Ty::ptr(true, i.clone()).pointee(), &i);
    }
}
