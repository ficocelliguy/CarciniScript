//! Fixed-size arrays where their length matters to the checker, which otherwise sees `[T; N]` as
//! a `Vec<T>`: `let [a, b] = arr;` is irrefutable when `arr` is known to hold two elements (its
//! annotation, an array literal, or `<[T; 2]>::try_from(..)`). A child module of `typeck`.

use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

use super::Checker;
use crate::ty::Ty;

/// `<[T; N]>::try_from`: N.
pub fn array_try_from_len(path: &ast::Path) -> Option<usize> {
    let f = path.segment()?.name_ref()?;
    if f.text() != "try_from" {
        return None;
    }
    let anchor = path.qualifier()?.segment()?.type_anchor()?;
    if anchor.path_type().is_some() {
        return None;
    }
    array_type_len(&anchor.ty()?)
}

/// The length of the array `x.try_into()` (the call `m`) converts to, where the code around it
/// writes it: a `let` annotation (`let a: [u8; 4] = s.try_into().unwrap();`, `let r:
/// Result<[u8; 4], _> = s.try_into();`), one of the file's functions' parameters or its return
/// type, a struct or variant field it fills (`S { a: s.try_into()? }`, `T(..)`,
/// `.map(|a| S { a })`), or `u32::from_le_bytes(..)` and the like, through `?`, `.unwrap()`,
/// `.expect(..)`, `.unwrap_or(..)`, `.ok()` and `.map_err(..)`, `Some(..)` / `Ok(..)`, and the
/// local it's bound to (`let a = s.try_into()?;`, then where `a` goes). A generic struct's field
/// (`G { g: s.try_into()? }` with `g: T`) takes the length from the struct's own written type
/// (`let x: G<[u8; 4]> = ..`, a return type `Result<G<[u8; 4]>, E>`).
/// `ext` gives the written parameter types of another file's function, by the name it's called by.
pub fn try_into_array_len(m: &ast::MethodCallExpr, ext: ExtParams) -> Option<TryLen> {
    PARAM_LEN.with(|p| *p.borrow_mut() = (Some(m.syntax().clone()), None));
    let n = slot_len(m.syntax().clone(), vec![0], 0, ext);
    let (_, param) = PARAM_LEN.with(|p| std::mem::take(&mut *p.borrow_mut()));
    match (n, param) {
        (Some(PARAM_SENTINEL), Some(name)) => Some(TryLen::Param(name)),
        (Some(PARAM_SENTINEL), None) | (None, _) => None,
        (Some(n), _) => Some(TryLen::Lit(n)),
    }
}

/// The length `try_into()` checks: written, or a const parameter of the function (or `impl`) the
/// call is in (`fn f<const N: usize>(..) -> [u8; N]`), read at run time.
#[derive(Clone, Debug, PartialEq)]
pub enum TryLen {
    Lit(usize),
    Param(String),
}

/// What `len_at` returns for an array whose length is a const parameter (named in `PARAM_LEN`).
const PARAM_SENTINEL: usize = usize::MAX;

thread_local! {
    /// The `try_into()` call being looked at, and the const parameter its target's length is.
    static PARAM_LEN: std::cell::RefCell<(Option<ra_ap_syntax::SyntaxNode>, Option<String>)> =
        const { std::cell::RefCell::new((None, None)) };
}

/// `[T; N]` with `N` a const parameter of a function or `impl` that holds the `try_into()` call
/// being looked at (`PARAM_LEN`): records `N`.
fn param_len(t: &ast::Type) -> Option<usize> {
    let ast::Type::ArrayType(a) = t else { return None };
    let name = a.const_arg()?.syntax().text().to_string().trim().to_string();
    let call = PARAM_LEN.with(|p| p.borrow().0.clone())?;
    let item = const_param_item(a.syntax(), &name)?;
    if !item.text_range().contains_range(call.text_range()) {
        return None;
    }
    PARAM_LEN.with(|p| p.borrow_mut().1 = Some(name));
    Some(PARAM_SENTINEL)
}

/// The function or `impl` around `at` that declares the const parameter `name`.
fn const_param_item(at: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<ra_ap_syntax::SyntaxNode> {
    use ra_ap_syntax::ast::HasGenericParams;
    let declares = |gl: Option<ast::GenericParamList>| {
        gl.into_iter().flat_map(|l| l.generic_params()).any(|g| {
            matches!(g, ast::GenericParam::ConstParam(cp)
                if ra_ap_syntax::ast::HasName::name(&cp).is_some_and(|n| n.text() == name))
        })
    };
    at.ancestors().find(|n| {
        ast::Fn::cast(n.clone()).is_some_and(|f| declares(f.generic_param_list()))
            || ast::Impl::cast(n.clone()).is_some_and(|i| declares(i.generic_param_list()))
    })
}

thread_local! {
    /// How many array levels into the type the code around it writes the length being looked
    /// for sits: 1 for the inner `from_fn` of `from_fn(|i| from_fn(|j| ..))`, else 0.
    static ARRAY_LEVEL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The value of the const parameter `param` of the file's function `f` that its call `c` takes
/// from what the code around the call writes, through `f`'s written return type:
/// `let z: [u8; 3] = zeros();` with `fn zeros<const M: usize>() -> [u8; M]` (also `Option<[T; M]>`,
/// `[[T; M]; 2]`, ..), as for `try_into()`.
pub fn const_arg_from_ret(c: &ast::CallExpr, f: &ast::Fn, param: &str, ext: ExtParams) -> Option<TryLen> {
    let ret = f.ret_type()?.ty()?;
    let (path, level) = const_param_place(&ret, param)?;
    PARAM_LEN.with(|p| *p.borrow_mut() = (Some(c.syntax().clone()), None));
    ARRAY_LEVEL.with(|l| l.set(level));
    let n = slot_len(c.syntax().clone(), path, 0, ext);
    ARRAY_LEVEL.with(|l| l.set(0));
    let (_, found) = PARAM_LEN.with(|p| std::mem::take(&mut *p.borrow_mut()));
    match (n, found) {
        (Some(PARAM_SENTINEL), Some(name)) => Some(TryLen::Param(name)),
        (Some(PARAM_SENTINEL), None) | (None, _) => None,
        (Some(n), _) => Some(TryLen::Lit(n)),
    }
}

/// Where in the type `t` an array of length `param` is: the generic arguments to take (as
/// `len_at`'s path), then how many array levels in (`Option<[[u8; 2]; M]>` → `([0], 0)`,
/// `[[u8; M]; 2]` → `([], 1)`).
fn const_param_place(t: &ast::Type, param: &str) -> Option<(Vec<usize>, usize)> {
    use ra_ap_syntax::ast::HasGenericArgs;
    match t {
        ast::Type::RefType(r) => const_param_place(&r.ty()?, param),
        ast::Type::ParenType(p) => const_param_place(&p.ty()?, param),
        ast::Type::ArrayType(a) => {
            if a.const_arg().is_some_and(|c| c.syntax().text().to_string().trim() == param) {
                return Some((Vec::new(), 0));
            }
            match const_param_place(&a.ty()?, param)? {
                (p, l) if p.is_empty() => Some((p, l + 1)),
                _ => None,
            }
        }
        ast::Type::PathType(p) => {
            let args = p.path()?.segment()?.generic_arg_list()?;
            let tys = args.generic_args().filter_map(|a| match a {
                ast::GenericArg::TypeArg(a) => a.ty(),
                _ => None,
            });
            tys.enumerate().find_map(|(i, t)| {
                let (mut p, l) = const_param_place(&t, param)?;
                p.insert(0, i);
                Some((p, l))
            })
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// `let z: [u8; 3] = zeros();`: the const arguments (`targs`, by `names`) of a call `c` of
    /// the file's function `name` that nothing else settled, from the slot it fills.
    pub(super) fn const_args_from_slot(&mut self, c: &ast::CallExpr, name: &str, names: &[String], targs: &[Ty]) {
        use ra_ap_syntax::ast::HasGenericParams;
        let unbound: Vec<(usize, &String)> = names
            .iter()
            .enumerate()
            .filter(|(i, _)| targs.get(*i).is_some_and(|t| matches!(self.shallow(t), Ty::Var(_))))
            .collect();
        if unbound.is_empty() {
            return;
        }
        // (In a re-parsed macro argument, `println!("{}", sum(zeros()))`, the whole file's.)
        let in_macro = self.base != 0;
        let f = file_fn(c.syntax(), name).or_else(|| {
            let root = in_macro.then(|| {
                self.file_root
                    .get_or_init(|| {
                        ast::SourceFile::parse(self.src, crate::macros::EDITION).tree().syntax().clone()
                    })
                    .clone()
            })?;
            file_fn(&root, name)
        });
        let Some(f) = f else { return };
        let consts: Vec<String> = f
            .generic_param_list()
            .into_iter()
            .flat_map(|l| l.generic_params())
            .filter_map(|g| match g {
                ast::GenericParam::ConstParam(cp) => {
                    Some(ra_ap_syntax::ast::HasName::name(&cp)?.text().to_string())
                }
                _ => None,
            })
            .collect();
        for (i, n) in unbound {
            if !consts.contains(n) {
                continue;
            }
            let ext = |fname: &str| {
                let sig = self.fns.get(fname).or_else(|| self.fns.get(fname.rsplit("::").next()?))?;
                (in_macro || sig.module.is_some()).then(|| sig.written_params.clone())
            };
            let v = match const_arg_from_ret(c, &f, n, &ext) {
                Some(TryLen::Lit(v)) => {
                    // (`let [a, b] = idx();` with `-> [T; M]`: the array's length, for the
                    // pattern.)
                    let outer = f.ret_type().and_then(|r| r.ty()).and_then(|t| const_param_place(&t, n));
                    if outer == Some((Vec::new(), 0)) {
                        self.std_array_dims.insert(c.syntax().text_range(), vec![v]);
                    }
                    Ty::ConstVal(v.to_string())
                }
                Some(TryLen::Param(p)) => Ty::Param(p),
                None => continue,
            };
            self.unify(&targs[i], &v);
        }
    }
}

/// The element type of an array type (through references), `levels` times.
fn array_elem_at(t: &ast::Type, levels: usize) -> Option<ast::Type> {
    let mut t = t.clone();
    for _ in 0..levels {
        loop {
            t = match t {
                ast::Type::RefType(r) => r.ty()?,
                ast::Type::ParenType(p) => p.ty()?,
                _ => break,
            };
        }
        let ast::Type::ArrayType(a) = t else { return None };
        t = a.ty()?;
    }
    Some(t)
}

/// The written parameter types of another file's function (`util::parse` / an imported `parse`).
pub type ExtParams<'a> = &'a dyn Fn(&str) -> Option<Vec<Option<String>>>;

/// The length of the array reached from the type the code around `n` writes for it, by taking in
/// turn the generic arguments `path` numbers, outermost first: `[0]` for the `Result` of a
/// `try_into()` (`Result<[u8; 4], _>`), `[]` once it's unwrapped, `[0, 0]` inside `Ok(G { .. })`.
fn slot_len(
    mut n: ra_ap_syntax::SyntaxNode,
    mut path: Vec<usize>,
    depth: u32,
    ext: ExtParams,
) -> Option<usize> {
    use ra_ap_syntax::{SyntaxKind, ast::HasLoopBody};
    if depth > 6 {
        return None;
    }
    loop {
        let p = n.parent()?;
        match p.kind() {
            SyntaxKind::PAREN_EXPR => {}
            SyntaxKind::TRY_EXPR => unwrap_step(&mut path)?,
            SyntaxKind::METHOD_CALL_EXPR => {
                let mc = ast::MethodCallExpr::cast(p.clone())?;
                if mc.receiver()?.syntax() != &n {
                    return None;
                }
                match &*mc.name_ref()?.text() {
                    "unwrap" | "expect" | "unwrap_or" | "unwrap_or_else" | "unwrap_or_default" => {
                        unwrap_step(&mut path)?
                    }
                    "ok" | "map_err" | "or_else" if path.first() == Some(&0) => {}
                    // `v.chunks(4).map(|c| c.try_into().unwrap()).collect::<Vec<[u8; 4]>>()`:
                    // the items' slot in what's collected (`Vec<X>`'s, `HashSet<X>`'s, and
                    // `Result<Vec<X>, E>`'s from items `Result<X, E>`, which is the same path).
                    "collect" if path.first() == Some(&0) && from_map(&n) => {
                        if let Some(t) = ra_ap_syntax::ast::HasGenericArgs::generic_arg_list(&mc)
                            .and_then(|l| l.generic_args().next())
                            .and_then(|a| match a {
                                ast::GenericArg::TypeArg(a) => a.ty(),
                                _ => None,
                            })
                        {
                            return collect_len(&t, &path);
                        }
                        return collect_len(&collected_type(&mc)?, &path);
                    }
                    // `.map(|a| S { a })`: where the closure's parameter goes, or its written
                    // type (`.map(|a: [u8; 4]| ..)`, `.and_then(|a: [u8; 4]| ..)`).
                    "map" | "and_then" | "inspect" | "is_ok_and" | "is_some_and"
                        if path.first() == Some(&0) =>
                    {
                        let Some(ast::Expr::ClosureExpr(c)) = mc.arg_list()?.args().next() else {
                            return None;
                        };
                        if let Some(t) = c.param_list()?.params().next()?.ty() {
                            // (`inspect`'s is a reference: `|a: &[u8; 4]|`.)
                            let t = match t {
                                ast::Type::RefType(r) => r.ty()?,
                                t => t,
                            };
                            return len_at(&t, &path[1..]);
                        }
                        if &*mc.name_ref()?.text() != "map" {
                            return None;
                        }
                        let name = single_param_name(&c)?;
                        let body = c.body()?;
                        return name_uses(body.syntax(), &name, None)
                            .find_map(|u| slot_len(u, path[1..].to_vec(), depth + 1, ext));
                    }
                    _ => return None,
                }
            }
            SyntaxKind::LET_STMT => {
                let l = ast::LetStmt::cast(p)?;
                if l.initializer()?.syntax() != &n {
                    return None;
                }
                if let Some(t) = l.ty() {
                    return len_at(&t, &path);
                }
                // `let [a, b, c] = s.try_into().unwrap();`: the pattern's element count.
                if let Some(ast::Pat::SlicePat(sp)) = l.pat().map(|p| super::strip_pat(&p)) {
                    if !path.is_empty() || ARRAY_LEVEL.with(|l| l.get()) > 0 {
                        return None;
                    }
                    let rest = sp.pats().any(|p| match p {
                        ast::Pat::RestPat(_) => true,
                        ast::Pat::IdentPat(ip) => matches!(ip.pat(), Some(ast::Pat::RestPat(_))),
                        _ => false,
                    });
                    return (!rest).then(|| sp.pats().count());
                }
                // `let a = s.try_into()?;`: where `a` goes after it.
                let ast::Pat::IdentPat(ip) = l.pat()? else { return None };
                let name = ra_ap_syntax::ast::HasName::name(&ip)?.text().to_string();
                let scope = l.syntax().parent()?;
                return name_uses(&scope, &name, Some(&l))
                    .find_map(|u| slot_len(u, path.clone(), depth + 1, ext));
            }
            SyntaxKind::ARG_LIST => {
                let i = p.children().position(|c| c == n)?;
                let call = p.parent()?;
                let (name, i) = if let Some(c) = ast::CallExpr::cast(call.clone()) {
                    let ast::Expr::PathExpr(f) = c.expr()? else {
                        return None;
                    };
                    let fpath = f.path()?;
                    let name = fpath.segment()?.name_ref()?.text().to_string();
                    // `u32::from_le_bytes(..)`: the integer's size in bytes.
                    if matches!(name.as_str(), "from_le_bytes" | "from_be_bytes" | "from_ne_bytes") {
                        if !path.is_empty() || ARRAY_LEVEL.with(|l| l.get()) > 0 {
                            return None;
                        }
                        let ty = fpath.qualifier()?.segment()?.name_ref()?.text().to_string();
                        return int_bytes(&ty);
                    }
                    // `Some(a)` / `Ok(a)` / `Err(a)`: the slot of the whole call, one level in.
                    if fpath.qualifier().is_none() && matches!(name.as_str(), "Some" | "Ok" | "Err") {
                        path.insert(0, usize::from(name == "Err"));
                        n = call;
                        continue;
                    }
                    (name, i)
                } else {
                    let mc = ast::MethodCallExpr::cast(call.clone())?;
                    let name = mc.name_ref()?.text().to_string();
                    // `v.push(s.try_into()?)` with the local or parameter `v` written
                    // `Vec<[u8; 4]>` (`VecDeque`, a set; a map's `insert` takes the value's).
                    if mc.arg_list()?.args().count() == i + 1
                        && matches!(name.as_str(), "push" | "push_back" | "push_front" | "insert")
                        && let Some(t) = place_written_type(&mc.receiver()?)
                    {
                        let coll = written_coll_name(&t)?;
                        let arg = match (coll.as_str(), name.as_str()) {
                            ("HashMap" | "BTreeMap" | "IndexMap", "insert") => 1,
                            ("Vec" | "VecDeque", "push" | "push_back" | "push_front" | "insert")
                            | ("HashSet" | "BTreeSet" | "IndexSet", "insert") => 0,
                            _ => return None,
                        };
                        path.insert(0, arg);
                        return len_at(&t, &path);
                    }
                    (name, i + 1)
                };
                // Another file's function: its parameter as written there.
                if file_fn(&p, &name).is_none()
                    && let Some(c) = ast::CallExpr::cast(call.clone())
                    && let Some(ast::Expr::PathExpr(pe)) = c.expr()
                    && let Some(written) = pe.path().and_then(|fp| ext(&fp.syntax().text().to_string()))
                {
                    let t = parse_type(written.get(i)?.as_deref()?)?;
                    return len_at(&t, &path);
                }
                // `f(s.try_into()?)` with `let f = |a: [u8; 4]| ..;`: the closure's parameter.
                if let Some(c) = ast::CallExpr::cast(call.clone())
                    && let Some(cl) = local_closure(&c, &name)
                {
                    let t = cl.param_list()?.params().nth(i)?.ty()?;
                    return len_at(&t, &path);
                }
                let Some(f) = file_fn(&p, &name) else {
                    // `T(s.try_into()?)`: a tuple struct or variant's field.
                    let c = ast::CallExpr::cast(call)?;
                    let ast::Expr::PathExpr(pe) = c.expr()? else { return None };
                    let item = item_of(&pe.path()?)?;
                    let ast::FieldList::TupleFieldList(l) = &item.0 else { return None };
                    let t = l.fields().nth(i)?.ty()?;
                    match generic_param_index(&item.1, &t) {
                        Some(j) => {
                            path.insert(0, j);
                            n = c.syntax().clone();
                            continue;
                        }
                        None => return len_at(&t, &path),
                    }
                };
                let mut params: Vec<Option<ast::Type>> = Vec::new();
                let pl = f.param_list()?;
                if pl.self_param().is_some() {
                    params.push(None);
                } else if i > 0 && ast::MethodCallExpr::can_cast(call.kind()) {
                    return None;
                }
                params.extend(pl.params().map(|p| p.ty()));
                return len_at(params.get(i)?.as_ref()?, &path);
            }
            // `S { a: s.try_into().unwrap() }`: the field's written type; for a generic struct's
            // `g: T`, the struct's own slot, `T` in.
            SyntaxKind::RECORD_EXPR_FIELD => {
                let f = ast::RecordExprField::cast(p)?;
                let field = f.field_name()?.text().to_string();
                let rec = f.syntax().ancestors().find_map(ast::RecordExpr::cast)?;
                let item = item_of(&rec.path()?)?;
                let ast::FieldList::RecordFieldList(l) = &item.0 else { return None };
                let t = l
                    .fields()
                    .find(|x| ra_ap_syntax::ast::HasName::name(x).is_some_and(|n| n.text() == field))?
                    .ty()?;
                match generic_param_index(&item.1, &t) {
                    Some(j) => {
                        path.insert(0, j);
                        n = rec.syntax().clone();
                        continue;
                    }
                    None => return len_at(&t, &path),
                }
            }
            // `a = s.try_into().unwrap();` with `let mut a: [u8; 4]`.
            SyntaxKind::BIN_EXPR => {
                let b = ast::BinExpr::cast(p.clone())?;
                if b.rhs()?.syntax() != &n
                    || !matches!(b.op_kind()?, ast::BinaryOp::Assignment { op: None })
                {
                    return None;
                }
                let lhs = b.lhs()?;
                if let Some(t) = place_written_type(&lhs) {
                    return len_at(&t, &path);
                }
                // `a = from_fn(..)` with `let mut a = [0u8; 4];`: the local's initializer.
                if !path.is_empty() {
                    return None;
                }
                return array_dims_in_file(&lhs, 0).get(ARRAY_LEVEL.with(|l| l.get())).copied();
            }
            // `match s.try_into() { Ok(b) => a = b, .. }` / `if let Ok(b) = s.try_into() { a = b }`
            // with `let mut a: [u8; 4]`: what the `Ok` binding is assigned to.
            SyntaxKind::MATCH_EXPR | SyntaxKind::LET_EXPR if path == [0] => {
                let pats: Vec<(ast::Pat, ra_ap_syntax::SyntaxNode)> =
                    if let Some(me) = ast::MatchExpr::cast(p.clone()) {
                        if me.expr()?.syntax() != &n {
                            return None;
                        }
                        me.match_arm_list()?
                            .arms()
                            .filter_map(|a| Some((a.pat()?, a.expr()?.syntax().clone())))
                            .collect()
                    } else {
                        let le = ast::LetExpr::cast(p.clone())?;
                        if le.expr()?.syntax() != &n {
                            return None;
                        }
                        // (`if let` / `while let`: the body.)
                        let body = p.ancestors().skip(1).find_map(|a| {
                            ast::IfExpr::cast(a.clone())
                                .and_then(|i| i.then_branch())
                                .map(|b| b.syntax().clone())
                                .or_else(|| {
                                    ast::WhileExpr::cast(a)
                                        .and_then(|w| w.loop_body())
                                        .map(|b| b.syntax().clone())
                                })
                        })?;
                        vec![(le.pat()?, body)]
                    };
                return pats
                    .iter()
                    .find_map(|(pat, body)| ok_binding_len(pat, body, depth, ext));
            }
            // (The closure's written return type, for a `return` inside one.)
            SyntaxKind::RETURN_EXPR => {
                let ret = p.ancestors().find_map(|a| {
                    if let Some(c) = ast::ClosureExpr::cast(a.clone()) {
                        return Some(c.ret_type());
                    }
                    ast::Fn::cast(a).map(|f| f.ret_type())
                })??;
                return len_at(&ret.ty()?, &path);
            }
            SyntaxKind::STMT_LIST => {
                let sl = ast::StmtList::cast(p.clone())?;
                if sl.tail_expr()?.syntax() != &n {
                    return None;
                }
                let block = p.parent()?;
                if let Some(f) = block.parent().and_then(ast::Fn::cast) {
                    return len_at(&f.ret_type()?.ty()?, &path);
                }
                // `|s| -> Option<[u8; 2]> { s.try_into().ok() }`: the closure's written type.
                if let Some(c) = block.parent().and_then(ast::ClosureExpr::cast)
                    && let Some(rt) = c.ret_type()
                {
                    return len_at(&rt.ty()?, &path);
                }
                n = block;
                continue;
            }
            // A branch of an `if` or a `match` arm: the slot of the whole `if` / `match`.
            SyntaxKind::IF_EXPR => {
                let i = ast::IfExpr::cast(p.clone())?;
                if i.condition().is_some_and(|c| c.syntax() == &n) {
                    return None;
                }
            }
            SyntaxKind::MATCH_ARM => {
                let arm = ast::MatchArm::cast(p.clone())?;
                if arm.expr()?.syntax() != &n {
                    return None;
                }
                n = p.ancestors().find(|a| a.kind() == SyntaxKind::MATCH_EXPR)?;
                continue;
            }
            // `.map(|a| G { g: a })`'s closure body: the `map` call's slot, one level in.
            SyntaxKind::CLOSURE_EXPR => {
                let c = ast::ClosureExpr::cast(p.clone())?;
                if c.body()?.syntax() != &n {
                    return None;
                }
                let args = p.parent().filter(|a| a.kind() == SyntaxKind::ARG_LIST)?;
                let mc = ast::MethodCallExpr::cast(args.parent()?)?;
                if &*mc.name_ref()?.text() != "map" {
                    return None;
                }
                path.insert(0, 0);
                n = mc.syntax().clone();
                continue;
            }
            _ => return None,
        }
        n = p;
    }
}

/// Whether `n` is a `.map(..)` call (whose closure's result is the item `collect()` gathers).
fn from_map(n: &ra_ap_syntax::SyntaxNode) -> bool {
    ast::MethodCallExpr::cast(n.clone())
        .and_then(|m| m.name_ref())
        .is_some_and(|m| m.text() == "map")
}

/// The written type a `collect()` without a turbofish collects into: a `let`'s annotation, or
/// the return type of the function whose tail (or `return`) it is.
fn collected_type(mc: &ast::MethodCallExpr) -> Option<ast::Type> {
    use ra_ap_syntax::SyntaxKind;
    let mut n = mc.syntax().clone();
    loop {
        let p = n.parent()?;
        match p.kind() {
            SyntaxKind::PAREN_EXPR => {}
            SyntaxKind::LET_STMT => {
                let l = ast::LetStmt::cast(p)?;
                return (l.initializer()?.syntax() == &n).then(|| l.ty()).flatten();
            }
            SyntaxKind::RETURN_EXPR => {
                return p.ancestors().find_map(ast::Fn::cast)?.ret_type()?.ty();
            }
            SyntaxKind::STMT_LIST => {
                let sl = ast::StmtList::cast(p.clone())?;
                if sl.tail_expr()?.syntax() != &n {
                    return None;
                }
                let block = p.parent()?;
                return block.parent().and_then(ast::Fn::cast)?.ret_type()?.ty();
            }
            _ => return None,
        }
        n = p;
    }
}

/// `len_at` for what `collect()` builds: a list or set of the items (or a `Result` / `Option`
/// of one, from items of that kind), not a map or a string.
fn collect_len(t: &ast::Type, path: &[usize]) -> Option<usize> {
    let name = written_coll_name(t)?;
    if !matches!(
        name.as_str(),
        "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "BinaryHeap" | "LinkedList" | "Result" | "Option"
    ) {
        return None;
    }
    len_at(t, path)
}

/// A type parsed from its text.
fn parse_type(text: &str) -> Option<ast::Type> {
    let file = ast::SourceFile::parse(&format!("type X = {text};"), crate::macros::EDITION).tree();
    file.syntax().descendants().find_map(ast::TypeAlias::cast)?.ty()
}

/// `?` / `.unwrap()` on the `Result` or `Option` the path is in: one level out.
fn unwrap_step(path: &mut Vec<usize>) -> Option<()> {
    if path.first() != Some(&0) {
        return None;
    }
    path.remove(0);
    Some(())
}

/// The length of the array that `path`'s generic arguments reach in `t`.
fn len_at(t: &ast::Type, path: &[usize]) -> Option<usize> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let mut t = t.clone();
    for &i in path {
        loop {
            t = match t {
                ast::Type::RefType(r) => r.ty()?,
                ast::Type::ParenType(p) => p.ty()?,
                _ => break,
            };
        }
        let ast::Type::PathType(p) = &t else { return None };
        let seg = p.path()?.segment()?;
        let arg = seg
            .generic_arg_list()?
            .generic_args()
            .filter_map(|a| match a {
                ast::GenericArg::TypeArg(a) => a.ty(),
                _ => None,
            })
            .nth(i)?;
        t = arg;
    }
    let t = array_elem_at(&t, ARRAY_LEVEL.with(|l| l.get()))?;
    type_len(&t).or_else(|| param_len(&t))
}

/// The uses of the local `name` (as a whole expression) in `scope`, after `after` when given,
/// up to the next `let` that binds the name again.
fn name_uses<'a>(
    scope: &ra_ap_syntax::SyntaxNode,
    name: &'a str,
    after: Option<&ast::LetStmt>,
) -> impl Iterator<Item = ra_ap_syntax::SyntaxNode> + 'a {
    use ra_ap_syntax::ast::HasName;
    let start = after.map_or(scope.text_range().start(), |l| l.syntax().text_range().end());
    let shadow = scope
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|l| l.syntax().text_range().start() >= start)
        .find(|l| matches!(l.pat(), Some(ast::Pat::IdentPat(ip)) if ip.name().is_some_and(|n| n.text() == name)))
        .map_or(scope.text_range().end(), |l| l.syntax().text_range().end());
    scope.descendants().filter(move |d| {
        let r = d.text_range();
        r.start() >= start
            && r.end() <= shadow
            && ast::PathExpr::cast(d.clone()).is_some_and(|p| {
                p.path().and_then(|p| p.as_single_name_ref()).is_some_and(|n| n.text() == name)
            })
    })
}

/// Which of `generics`' type parameters the field type `t` is, when it is one (`T` of
/// `struct G<T> { g: T }`).
fn generic_param_index(generics: &Option<ast::GenericParamList>, t: &ast::Type) -> Option<usize> {
    use ra_ap_syntax::ast::HasName;
    let ast::Type::PathType(p) = t else { return None };
    let name = p.path()?.as_single_name_ref()?.text().to_string();
    generics.as_ref()?.type_or_const_params().filter_map(|tp| match tp {
        ast::TypeOrConstParam::Type(tp) => Some(tp),
        _ => None,
    })
    .position(|tp| tp.name().is_some_and(|n| n.text() == name))
}

/// `Ok(b)` (or `Some(b)`, after `.ok()`) matched against a `try_into()`, with `body` where `b`
/// is in scope: the length of what `b` is assigned to there (`a = b` with `let mut a: [u8; 4]`).
fn ok_binding_len(
    pat: &ast::Pat,
    body: &ra_ap_syntax::SyntaxNode,
    depth: u32,
    ext: ExtParams,
) -> Option<usize> {
    use ra_ap_syntax::ast::HasName;
    let ast::Pat::TupleStructPat(tp) = pat else { return None };
    if !matches!(tp.path()?.segment()?.syntax().text().to_string().as_str(), "Ok" | "Some") {
        return None;
    }
    let ast::Pat::IdentPat(ip) = tp.fields().next()? else { return None };
    let name = ip.name()?.text().to_string();
    if let Some(n) = binding_field_len(body, &name) {
        return Some(n);
    }
    // (Where else `b` goes: `Ok(b) => v.push(b)`, a call.)
    if let Some(n) = std::iter::once(body.clone())
        .chain(body.descendants())
        .filter_map(ast::PathExpr::cast)
        .filter(|p| p.path().and_then(|p| p.as_single_name_ref()).is_some_and(|n| n.text() == name))
        .find_map(|p| slot_len(p.syntax().clone(), vec![], depth + 1, ext))
    {
        return Some(n);
    }
    // (The body may itself be the assignment: `Ok(b) => a = b`.)
    std::iter::once(body.clone())
        .chain(body.descendants())
        .filter_map(ast::BinExpr::cast)
        .filter(|b| matches!(b.op_kind(), Some(ast::BinaryOp::Assignment { op: None })))
        .filter(|b| {
            matches!(b.rhs().map(|r| super::strip_parens(&r)), Some(ast::Expr::PathExpr(p))
                if p.path().and_then(|p| p.as_single_name_ref()).is_some_and(|n| n.text() == name))
        })
        .find_map(|b| type_len(&place_written_type(&b.lhs()?)?))
}

/// A closure's one parameter, when it is a plain name (`|a|`).
fn single_param_name(c: &ast::ClosureExpr) -> Option<String> {
    use ra_ap_syntax::ast::HasName;
    let mut ps = c.param_list()?.params();
    let ast::Pat::IdentPat(ip) = ps.next()?.pat()? else { return None };
    ps.next().is_none().then(|| ip.name().map(|n| n.text().to_string()))?
}

/// The length of the array field that the local `name` fills somewhere in `body`: `S { a }`,
/// `S { a: name }`, `T(name)`.
fn binding_field_len(body: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<usize> {
    let names = |e: &ast::Expr| {
        matches!(super::strip_parens(e), ast::Expr::PathExpr(p)
            if p.path().and_then(|p| p.as_single_name_ref()).is_some_and(|n| n.text() == name))
    };
    std::iter::once(body.clone()).chain(body.descendants()).find_map(|n| {
        if let Some(f) = ast::RecordExprField::cast(n.clone()) {
            return if f.expr().is_some_and(|e| names(&e)) { record_field_len(&f) } else { None };
        }
        let c = ast::CallExpr::cast(n)?;
        let i = c.arg_list()?.args().position(|a| names(&a))?;
        let ast::Expr::PathExpr(pe) = c.expr()? else { return None };
        type_len(&tuple_field_type(&pe.path()?, i)?)
    })
}

/// The length of the array type a struct literal's field is declared with (`a` of
/// `S { a: .. }` with `struct S { a: [u8; 4] }`, or an enum variant's field).
fn record_field_len(f: &ast::RecordExprField) -> Option<usize> {
    use ra_ap_syntax::ast::HasName;
    let field = f.field_name()?.text().to_string();
    let rec = f.syntax().ancestors().find_map(ast::RecordExpr::cast)?;
    let fields = match item_fields(&rec.path()?)? {
        ast::FieldList::RecordFieldList(l) => l,
        ast::FieldList::TupleFieldList(_) => return None,
    };
    let t = fields.fields().find(|x| x.name().is_some_and(|n| n.text() == field))?.ty()?;
    type_len(&t)
}

/// The `i`th field's written type of the tuple struct or variant `path` names.
fn tuple_field_type(path: &ast::Path, i: usize) -> Option<ast::Type> {
    match item_fields(path)? {
        ast::FieldList::TupleFieldList(l) => l.fields().nth(i)?.ty(),
        ast::FieldList::RecordFieldList(_) => None,
    }
}

/// The fields of the one struct (or enum variant, for `E::V`) of the file that `path` names.
fn item_fields(path: &ast::Path) -> Option<ast::FieldList> {
    item_of(path).map(|(f, _)| f)
}

/// The fields of the one struct (or enum variant) of the file that `path` names, with the
/// struct's (or enum's) generic parameters.
fn item_of(path: &ast::Path) -> Option<(ast::FieldList, Option<ast::GenericParamList>)> {
    use ra_ap_syntax::ast::{HasGenericParams, HasName};
    let name = path.segment()?.name_ref()?.text().to_string();
    let root = path.syntax().ancestors().last()?;
    let named = |n: Option<ast::Name>| n.is_some_and(|n| n.text() == name);
    let mut found: Vec<(ast::FieldList, Option<ast::GenericParamList>)> = Vec::new();
    if let Some(q) = path.qualifier() {
        let en = q.segment()?.name_ref()?.text().to_string();
        for e in root.descendants().filter_map(ast::Enum::cast) {
            if e.name().is_some_and(|n| n.text() == en) {
                for v in e.variant_list()?.variants().filter(|v| named(v.name())) {
                    found.extend(v.field_list().map(|f| (f, e.generic_param_list())));
                }
            }
        }
    } else {
        for s in root.descendants().filter_map(ast::Struct::cast).filter(|s| named(s.name())) {
            found.extend(s.field_list().map(|f| (f, s.generic_param_list())));
        }
    }
    (found.len() == 1).then(|| found.pop())?
}

/// The written type of the local an assignment's left side names (`a` of `let mut a: [u8; 4]`,
/// or a parameter `a: &mut [u8; 4]` assigned as `*a`): the nearest `let` before it in its
/// function, else the parameter.
fn place_written_type(lhs: &ast::Expr) -> Option<ast::Type> {
    use ra_ap_syntax::ast::HasName;
    let path = match super::strip_parens(lhs) {
        ast::Expr::PathExpr(p) => p,
        // `o.out` / `self.out`: the field's written type.
        ast::Expr::FieldExpr(f) => return field_written_type(&f),
        ast::Expr::PrefixExpr(pe) if pe.op_kind() == Some(ast::UnaryOp::Deref) => {
            match super::strip_parens(&pe.expr()?) {
                ast::Expr::PathExpr(p) => p,
                _ => return None,
            }
        }
        _ => return None,
    };
    let name = path.path()?.as_single_name_ref()?.text().to_string();
    let at = lhs.syntax().text_range().start();
    let f = lhs.syntax().ancestors().find_map(ast::Fn::cast)?;
    let named = |p: Option<ast::Pat>| {
        matches!(p, Some(ast::Pat::IdentPat(ip)) if ip.name().is_some_and(|n| n.text() == name))
    };
    let local = f
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|l| l.syntax().text_range().end() <= at && named(l.pat()))
        .last();
    if let Some(l) = local {
        return l.ty();
    }
    f.param_list()?.params().find(|p| named(p.pat()))?.ty()
}

/// The written type of the field `f` reaches (`o.out` with `struct O { out: Vec<[u8; 4]> }`):
/// from the struct the receiver is (`self` in an `impl`, a local written or built as one, a
/// parameter), else the one type every struct of the file with a field of that name writes.
fn field_written_type(f: &ast::FieldExpr) -> Option<ast::Type> {
    use ra_ap_syntax::ast::HasName;
    let field = f.name_ref()?.text().to_string();
    let root = f.syntax().ancestors().last()?;
    let field_of = |s: &ast::Struct| -> Option<ast::Type> {
        match s.field_list()? {
            ast::FieldList::RecordFieldList(l) => {
                l.fields().find(|x| x.name().is_some_and(|n| n.text() == field))?.ty()
            }
            ast::FieldList::TupleFieldList(l) => l.fields().nth(field.parse().ok()?)?.ty(),
        }
    };
    let path_name = |t: &ast::Type| -> Option<String> {
        let mut t = t.clone();
        loop {
            t = match t {
                ast::Type::RefType(r) => r.ty()?,
                ast::Type::ParenType(p) => p.ty()?,
                ast::Type::PathType(p) => return Some(p.path()?.segment()?.name_ref()?.text().to_string()),
                _ => return None,
            };
        }
    };
    let recv = f.expr()?;
    let owner: Option<String> = match super::strip_parens(&recv) {
        ast::Expr::PathExpr(p) if p.path()?.as_single_name_ref().is_some() => {
            let name = p.path()?.as_single_name_ref()?.text().to_string();
            if name == "self" {
                f.syntax()
                    .ancestors()
                    .find_map(ast::Impl::cast)
                    .and_then(|i| i.self_ty())
                    .and_then(|t| path_name(&t))
            } else if let Some(t) = place_written_type(&recv) {
                path_name(&t)
            } else {
                // `let o = O { .. };` / `let o = O::new(..);`
                let at = recv.syntax().text_range().start();
                let func = recv.syntax().ancestors().find_map(ast::Fn::cast)?;
                let l = func
                    .syntax()
                    .descendants()
                    .filter_map(ast::LetStmt::cast)
                    .filter(|l| {
                        l.syntax().text_range().end() <= at
                            && matches!(l.pat(), Some(ast::Pat::IdentPat(ip)) if ip.name().is_some_and(|n| n.text() == name))
                    })
                    .last()?;
                match super::strip_parens(&l.initializer()?) {
                    ast::Expr::RecordExpr(r) => Some(r.path()?.segment()?.name_ref()?.text().to_string()),
                    ast::Expr::CallExpr(c) => match c.expr()? {
                        ast::Expr::PathExpr(pe) => {
                            let q = pe.path()?.qualifier()?;
                            let n = q.segment()?.name_ref()?.text().to_string();
                            (n != "Self").then_some(n)
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
        }
        _ => None,
    };
    let structs: Vec<ast::Struct> = root.descendants().filter_map(ast::Struct::cast).collect();
    if let Some(owner) = owner {
        let mut named = structs.iter().filter(|s| s.name().is_some_and(|n| n.text() == owner));
        let s = named.next()?;
        return if named.next().is_none() { field_of(s) } else { None };
    }
    // (Every struct with such a field writes it alike.)
    let tys: Vec<ast::Type> = structs.iter().filter_map(field_of).collect();
    let first = tys.first()?;
    let text = first.syntax().text().to_string();
    tys.iter().all(|t| t.syntax().text().to_string() == text).then(|| first.clone())
}

/// The last segment's name of a written path type, through references (`&mut Vec<[u8; 4]>` →
/// `Vec`).
fn written_coll_name(t: &ast::Type) -> Option<String> {
    match t {
        ast::Type::RefType(r) => written_coll_name(&r.ty()?),
        ast::Type::ParenType(p) => written_coll_name(&p.ty()?),
        ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
        _ => None,
    }
}

/// The length of an array type (or a reference to one) written with a literal or a `const` of
/// the file.
fn type_len(t: &ast::Type) -> Option<usize> {
    match t {
        ast::Type::RefType(r) => type_len(&r.ty()?),
        ast::Type::ParenType(p) => type_len(&p.ty()?),
        _ => array_type_dims(t).first().copied(),
    }
}

/// The size in bytes of a number type (`from_le_bytes` takes that many).
fn int_bytes(ty: &str) -> Option<usize> {
    Some(match ty {
        "u8" | "i8" => 1,
        "u16" | "i16" => 2,
        "u32" | "i32" | "f32" => 4,
        "u64" | "i64" | "f64" => 8,
        "u128" | "i128" => 16,
        "usize" | "isize" => 8,
        _ => return None,
    })
}

/// The closure a local named `name` holds where `call` calls it (`let f = |a: [u8; 4]| ..;` in
/// a block around the call, before it).
fn local_closure(call: &ast::CallExpr, name: &str) -> Option<ast::ClosureExpr> {
    use ra_ap_syntax::ast::HasName;
    let ast::Expr::PathExpr(pe) = call.expr()? else { return None };
    if pe.path()?.as_single_name_ref()?.text() != name {
        return None;
    }
    let at = call.syntax().text_range().start();
    call.syntax().ancestors().filter_map(ast::StmtList::cast).find_map(|sl| {
        sl.statements()
            .filter_map(|s| match s {
                ast::Stmt::LetStmt(l) if l.syntax().text_range().end() <= at => Some(l),
                _ => None,
            })
            .filter(|l| matches!(l.pat(), Some(ast::Pat::IdentPat(ip)) if ip.name().is_some_and(|n| n.text() == name)))
            .last()
            .map(|l| match l.initializer() {
                Some(ast::Expr::ClosureExpr(c)) => Some(c),
                _ => None,
            })
    })?
}

/// The one function (or method) named `name` in the file that holds `at`.
fn file_fn(at: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<ast::Fn> {
    use ra_ap_syntax::ast::HasName;
    let root = at.ancestors().last()?;
    let mut fs = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|f| f.name().is_some_and(|n| n.text() == name));
    let f = fs.next()?;
    fs.next().is_none().then_some(f)
}

/// The length of an array type written with a literal (`[f64; 4]`).
pub fn array_type_len(t: &ast::Type) -> Option<usize> {
    match t {
        ast::Type::ArrayType(a) => {
            let text = a.const_arg()?.syntax().text().to_string();
            text.trim()
                .trim_end_matches("usize")
                .replace('_', "")
                .parse()
                .ok()
        }
        ast::Type::RefType(r) => array_type_len(&r.ty()?),
        ast::Type::ParenType(p) => array_type_len(&p.ty()?),
        _ => None,
    }
}

/// The length of the array `e` evaluates to, when its syntax says: `[x; 3]`, `[a, b]`,
/// `<[T; 2]>::try_from(v)` (through `?`, `.unwrap()`, `.expect(..)`, `.ok()?`).
/// `vec![[1, 2], [3, 4]]` / `vec![[0; 3]; n]`: the length of its first item, an array literal.
fn vec_literal_item_len(mc: &ast::MacroCall) -> Option<usize> {
    use ra_ap_syntax::{NodeOrToken, T};
    if crate::macros::macro_name(mc).as_deref() != Some("vec") {
        return None;
    }
    let tt = mc.token_tree()?;
    let inner: Vec<_> = tt.syntax().children_with_tokens().collect();
    let inner = inner.get(1..inner.len().checked_sub(1)?)?;
    let mut text = String::new();
    for el in inner {
        match el {
            NodeOrToken::Token(t) if matches!(t.kind(), T![,] | T![;]) => break,
            NodeOrToken::Token(t) => text.push_str(t.text()),
            NodeOrToken::Node(n) => text.push_str(&n.text().to_string()),
        }
    }
    let e = ast::Expr::parse(&text, crate::macros::EDITION).ok().ok()?;
    array_expr_len(&e)
}

pub fn array_expr_len(e: &ast::Expr) -> Option<usize> {
    match e {
        ast::Expr::ParenExpr(p) => array_expr_len(&p.expr()?),
        ast::Expr::RefExpr(r) => array_expr_len(&r.expr()?),
        ast::Expr::TryExpr(t) => array_expr_len(&t.expr()?),
        ast::Expr::MethodCallExpr(m)
            if m.name_ref().is_some_and(|n| {
                matches!(n.text().to_string().as_str(), "unwrap" | "expect" | "ok")
            }) =>
        {
            array_expr_len(&m.receiver()?)
        }
        ast::Expr::ArrayExpr(a) => {
            if a.semicolon_token().is_some() {
                let mut exprs = a.exprs();
                let _ = exprs.next();
                let n = exprs.next()?;
                n.syntax()
                    .text()
                    .to_string()
                    .trim()
                    .trim_end_matches("usize")
                    .replace('_', "")
                    .parse()
                    .ok()
            } else {
                Some(a.exprs().count())
            }
        }
        ast::Expr::CallExpr(c) => {
            let ast::Expr::PathExpr(p) = c.expr()? else {
                return None;
            };
            let path = p.path()?;
            let f = path.segment()?.name_ref()?;
            if !matches!(f.text().to_string().as_str(), "try_from" | "from") {
                return None;
            }
            let anchor = path.qualifier()?.segment()?.type_anchor()?;
            array_type_len(&anchor.ty()?)
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// `<[i64; 2]>::try_from(v)`: `Result<[i64; 2], Vec<i64>>` from a `Vec`, or with a
    /// `TryFromSliceError` from a slice (`&v[..]`).
    pub(super) fn array_try_from(
        &mut self,
        c: &ast::CallExpr,
        path: &ast::Path,
        args: &[ast::Expr],
    ) -> Option<Ty> {
        array_try_from_len(path)?;
        let anchor = path.qualifier()?.segment()?.type_anchor()?.ty()?;
        let target = self.lower_type(&anchor);
        self.arg_count(c.syntax(), "function", 1, args.len());
        let Some(a) = args.first() else {
            return Some(Ty::Unknown);
        };
        self.check(a, &target);
        let err = if matches!(super::strip_parens(a), ast::Expr::RefExpr(_)) {
            Ty::Extern("TryFromSliceError".into())
        } else {
            target.clone()
        };
        Some(Ty::Result(Box::new(target), Box::new(err)))
    }

    /// `let [a, b, ..] = arr;` when `arr` has a length the pattern always matches.
    pub(super) fn array_pat_fits(&self, l: &ast::LetStmt, pat: &ast::Pat) -> bool {
        let ast::Pat::SlicePat(sp) = super::strip_pat(pat) else {
            return false;
        };
        let len = l
            .ty()
            .and_then(|t| array_type_len(&t))
            .or_else(|| l.initializer().and_then(|e| self.expr_dims(&e).first().copied()));
        let Some(len) = len else {
            return false;
        };
        let pats: Vec<ast::Pat> = sp.pats().collect();
        // `..` or `rest @ ..`
        let is_rest = |p: &ast::Pat| match p {
            ast::Pat::RestPat(_) => true,
            ast::Pat::IdentPat(ip) => matches!(ip.pat(), Some(ast::Pat::RestPat(_))),
            _ => false,
        };
        let rest = pats.iter().any(is_rest);
        let fixed: Vec<&ast::Pat> = pats.iter().filter(|p| !is_rest(p)).collect();
        let count_ok = if rest {
            fixed.len() <= len
        } else {
            fixed.len() == len
        };
        count_ok && fixed.iter().all(|p| self.irrefutable_pat(p))
    }

    /// `let [x, y] = a;` with `a` an array of another length: rustc's E0527 (or E0528 with a
    /// `..` that still asks for too many), as its message.
    pub(super) fn array_pat_len_error(&self, l: &ast::LetStmt, pat: &ast::Pat) -> Option<String> {
        let ast::Pat::SlicePat(sp) = super::strip_pat(pat) else {
            return None;
        };
        let len = l
            .ty()
            .and_then(|t| array_type_len(&t))
            .or_else(|| l.initializer().and_then(|e| self.expr_dims(&e).first().copied()))?;
        let is_rest = |p: &ast::Pat| match p {
            ast::Pat::RestPat(_) => true,
            ast::Pat::IdentPat(ip) => matches!(ip.pat(), Some(ast::Pat::RestPat(_))),
            _ => false,
        };
        let pats: Vec<ast::Pat> = sp.pats().collect();
        let rest = pats.iter().any(is_rest);
        let fixed = pats.iter().filter(|p| !is_rest(p)).count();
        if rest && fixed > len {
            Some(format!("pattern requires at least {fixed} elements but array has {len}"))
        } else if !rest && fixed != len {
            Some(format!("pattern requires {fixed} elements but array has {len}"))
        } else {
            None
        }
    }

    /// The dimensions of the array a `let` binds (`[[u8; 2]; 3]` → `[3, 2]`): from its type,
    /// else its initializer.
    pub(super) fn let_dims(&self, l: &ast::LetStmt) -> Vec<usize> {
        let dims = l.ty().map(|t| array_type_dims(&t)).unwrap_or_default();
        if !dims.is_empty() {
            return dims;
        }
        l.initializer().map(|e| self.expr_dims(&e)).unwrap_or_default()
    }

    /// `array_dims_in_file`, or the length of the array a std method returned there
    /// (`x.to_le_bytes()`).
    fn expr_dims(&self, e: &ast::Expr) -> Vec<usize> {
        let inner = super::strip_parens(e);
        if let Some(d) = self.std_array_dims.get(&inner.syntax().text_range()) {
            return d.clone();
        }
        array_dims_in_file(e, 0)
    }

    /// The dimensions of the items a `for` loop takes from `iterable` (`for [k, v] in pairs`,
    /// `pairs.iter()`, `&pairs`): the array's, less the outermost.
    pub(super) fn item_dims(&self, iterable: &ast::Expr) -> Vec<usize> {
        let inner = match super::strip_parens(iterable) {
            ast::Expr::MethodCallExpr(m)
                if m.name_ref().is_some_and(|n| {
                    matches!(
                        n.text().to_string().as_str(),
                        "iter" | "iter_mut" | "into_iter"
                    )
                }) =>
            {
                m.receiver()
            }
            other => Some(other),
        };
        let Some(inner) = inner else {
            return Vec::new();
        };
        // (`&rows` / `&mut rows`: the local itself.)
        let inner = match super::strip_parens(&inner) {
            ast::Expr::RefExpr(r) => r.expr().unwrap_or(inner),
            _ => inner,
        };
        let dims = self.expr_dims(&inner);
        if !dims.is_empty() {
            return dims[1..].to_vec();
        }
        // `rows: Vec<[i32; 2]>` (or `&[[i32; 2]]`, `VecDeque<..>`): the element type's.
        let elem = |t: Option<ast::Type>| t.and_then(|t| elem_type(&t)).map(|t| array_type_dims(&t));
        match decl_of(&inner) {
            Some(Decl::Let(ty, _)) | Some(Decl::Param(ty)) => elem(ty).unwrap_or_default(),
            None => Vec::new(),
        }
    }

    /// `flat_map(|x| [x, x + 1])` / `.map(|x| [x; 2]).flatten()` / `rows.iter().flatten()` of
    /// fixed-size arrays: the length every inner array has.
    pub(super) fn flat_fixed_len(&self, m: &ast::MethodCallExpr) -> Option<usize> {
        let closure_len = |a: &ast::Expr| -> Option<usize> {
            let ast::Expr::ClosureExpr(c) = super::strip_parens(a) else {
                return None;
            };
            let mut body = c.body()?;
            while let ast::Expr::BlockExpr(b) = &body {
                body = b.tail_expr()?;
            }
            array_dims_in_file(&body, 0).first().copied()
        };
        match m.name_ref()?.text().to_string().as_str() {
            "flat_map" => closure_len(&m.arg_list()?.args().next()?),
            "flatten" => {
                let recv = m.receiver()?;
                if let ast::Expr::MethodCallExpr(r) = super::strip_parens(&recv)
                    && r.name_ref().is_some_and(|n| n.text() == "map")
                {
                    return closure_len(&r.arg_list()?.args().next()?);
                }
                if let Some(&n) = self.item_dims(&recv).first() {
                    return Some(n);
                }
                // `rows.iter().flatten()` with `let rows = vec![[1, 2], [3, 4]];`.
                let mut root = super::strip_parens(&recv);
                loop {
                    root = match &root {
                        ast::Expr::MethodCallExpr(r)
                            if r.name_ref().is_some_and(|n| {
                                matches!(
                                    n.text().to_string().as_str(),
                                    "iter" | "into_iter" | "copied" | "cloned"
                                )
                            }) =>
                        {
                            super::strip_parens(&r.receiver()?)
                        }
                        ast::Expr::RefExpr(r) => super::strip_parens(&r.expr()?),
                        _ => break,
                    };
                }
                let Some(Decl::Let(None, Some(ast::Expr::MacroExpr(me)))) = decl_of(&root) else {
                    return None;
                };
                vec_literal_item_len(&me.macro_call()?)
            }
            _ => None,
        }
    }

    /// `ty` as the exhaustiveness check sees an array of dimensions `dims`: its length known at
    /// each level (see `Coll::FixedArray`).
    pub(super) fn with_dims(&self, ty: &Ty, dims: &[usize]) -> Ty {
        let Some((&n, inner)) = dims.split_first() else {
            return self.zonk(ty);
        };
        match self.zonk(ty) {
            Ty::Vec(e) => Ty::Coll(
                crate::ty::Coll::FixedArray(n),
                Box::new(Ty::Vec(Box::new(self.with_dims(&e, inner)))),
            ),
            other => other,
        }
    }

    /// Whether `pat` matches every value of `ty`, an array of dimensions `dims`
    /// (`let [a, [b, _]] = grid;`, `for [k, v] in pairs`).
    pub(super) fn array_pat_covers(&self, pat: &ast::Pat, ty: &Ty, dims: &[usize]) -> bool {
        let has_slice = pat
            .syntax()
            .descendants()
            .any(|n| ast::SlicePat::can_cast(n.kind()));
        if dims.is_empty() || !has_slice {
            return false;
        }
        let rows: Vec<Vec<super::Ap>> = self
            .abstract_pat(pat)
            .into_iter()
            .map(|ap| vec![ap])
            .collect();
        self.missing_steps.set(0);
        self.missing(&rows, &[self.with_dims(ty, dims)]).is_none()
    }

    /// What a `let` binds, as far as array lengths go: a tuple's fields from its annotation or
    /// a tuple expression, else the array's dimensions (`let_dims`).
    pub(super) fn let_shape(&self, l: &ast::LetStmt) -> PatShape {
        if let Some(t @ ast::Type::TupleType(_)) = l.ty() {
            return type_shape(&t);
        }
        if let Some(e @ ast::Expr::TupleExpr(_)) = l.initializer().map(|e| super::strip_parens(&e)) {
            return expr_shape(&e);
        }
        // `let ([a, b], c) = t;`: the tuple local's own `let` or parameter type.
        let mut init = l.initializer().map(|e| super::strip_parens(&e));
        for _ in 0..4 {
            let Some(e @ ast::Expr::PathExpr(_)) = &init else { break };
            match decl_of(e) {
                Some(Decl::Let(Some(t @ ast::Type::TupleType(_)), _))
                | Some(Decl::Param(Some(t @ ast::Type::TupleType(_)))) => return type_shape(&t),
                Some(Decl::Let(None, Some(i))) => match super::strip_parens(&i) {
                    e @ ast::Expr::TupleExpr(_) => return expr_shape(&e),
                    e => init = Some(e),
                },
                _ => break,
            }
        }
        dims_shape(self.let_dims(l))
    }

    /// The items a `for` loop takes from `iterable`: `enumerate()` and `zip(..)` pair them up,
    /// else the array's dimensions less the outermost (`item_dims`).
    pub(super) fn item_shape(&self, iterable: &ast::Expr) -> PatShape {
        if let ast::Expr::MethodCallExpr(m) = super::strip_parens(iterable)
            && let Some(recv) = m.receiver()
        {
            let arg = m.arg_list().and_then(|l| l.args().next());
            match m.name_ref().map(|n| n.text().to_string()).as_deref() {
                Some("enumerate") => {
                    return PatShape::Tuple(vec![PatShape::Unknown, self.item_shape(&recv)]);
                }
                Some("zip") => {
                    if let Some(a) = arg {
                        return PatShape::Tuple(vec![self.item_shape(&recv), self.item_shape(&a)]);
                    }
                }
                _ => {}
            }
        }
        dims_shape(self.item_dims(iterable))
    }

    /// Whether `pat` matches every value of `shape`: `let ([x, ..], y) = ([7, 8], 9);`,
    /// `for (i, [first, rest @ ..]) in rows.iter().enumerate()` over `[[u8; 3]; 2]`.
    pub(super) fn pat_fits(&self, pat: &ast::Pat, shape: &PatShape) -> bool {
        let pat = super::strip_pat(pat);
        let is_rest = |p: &ast::Pat| match p {
            ast::Pat::RestPat(_) => true,
            ast::Pat::IdentPat(ip) => matches!(ip.pat(), Some(ast::Pat::RestPat(_))),
            _ => false,
        };
        match (&pat, shape) {
            (ast::Pat::TuplePat(tp), PatShape::Tuple(fields)) => {
                let pats: Vec<ast::Pat> = tp.fields().collect();
                let rest = pats.iter().position(|p| matches!(p, ast::Pat::RestPat(_)));
                pats.iter().enumerate().all(|(i, p)| {
                    let at = match rest {
                        Some(r) if i == r => return true,
                        Some(r) if i > r => (fields.len() + i).checked_sub(pats.len()),
                        _ => Some(i),
                    };
                    let field = at.and_then(|k| fields.get(k)).unwrap_or(&PatShape::Unknown);
                    self.pat_fits(p, field)
                })
            }
            (ast::Pat::SlicePat(sp), PatShape::Array(dims)) => {
                let Some((&len, inner)) = dims.split_first() else {
                    return false;
                };
                let pats: Vec<ast::Pat> = sp.pats().collect();
                let fixed: Vec<&ast::Pat> = pats.iter().filter(|p| !is_rest(p)).collect();
                let count_ok = if fixed.len() < pats.len() {
                    fixed.len() <= len
                } else {
                    fixed.len() == len
                };
                let inner = dims_shape(inner.to_vec());
                count_ok && fixed.iter().all(|p| self.pat_fits(p, &inner))
            }
            (ast::Pat::IdentPat(ip), _) if ip.pat().is_some() && !is_rest(&pat) => {
                ip.pat().is_some_and(|sub| self.pat_fits(&sub, shape))
            }
            _ => self.irrefutable_pat(&pat),
        }
    }
}

/// The nested lengths of an array type (`[[u8; 2]; 3]` → `[3, 2]`), as far as they're written
/// with literals or a `const` of the file set to one.
pub fn array_type_dims(t: &ast::Type) -> Vec<usize> {
    match t {
        ast::Type::ArrayType(a) => {
            let Some(n) = array_type_len(t).or_else(|| const_len(a)) else {
                return Vec::new();
            };
            let mut dims = vec![n];
            if let Some(inner) = a.ty() {
                dims.extend(array_type_dims(&inner));
            }
            dims
        }
        ast::Type::RefType(r) => r.ty().map(|t| array_type_dims(&t)).unwrap_or_default(),
        ast::Type::ParenType(p) => p.ty().map(|t| array_type_dims(&t)).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// `[T; N]` with `const N: usize = 4;` in the file: 4.
fn const_len(a: &ast::ArrayType) -> Option<usize> {
    let name = a.const_arg()?.syntax().text().to_string();
    named_const_len(a.syntax(), name.trim())
}

/// The value of the `const name: usize` of the file that holds `at`, when it's a literal.
fn named_const_len(at: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<usize> {
    let root = at.ancestors().last()?;
    let body = file_items(&root, |i| i.consts.get(name).cloned())?.body()?;
    body.syntax()
        .text()
        .to_string()
        .trim()
        .trim_end_matches("usize")
        .replace('_', "")
        .parse()
        .ok()
}

/// `array_expr_len`, also through what the file declares (a local's `let`, a parameter's type,
/// a function's or method's return type, a field's type, a `const`), with the lengths of nested
/// arrays too (`[[1, 2], [3, 4]]` → `[2, 2]`).
pub fn array_dims_in_file(e: &ast::Expr, depth: usize) -> Vec<usize> {
    if depth > 4 {
        return array_expr_len(e).into_iter().collect();
    }
    if let Some(n) = array_expr_len(e) {
        let mut dims = vec![n];
        // (The elements' own lengths: the first element's, or the repeated one's.)
        if let ast::Expr::ArrayExpr(a) = strip_wrappers(e)
            && let Some(first) = a.exprs().next()
        {
            dims.extend(array_dims_in_file(&first, depth + 1));
        }
        return dims;
    }
    let Some(root) = e.syntax().ancestors().last() else {
        return Vec::new();
    };
    let type_dims = |t: Option<ast::Type>| t.map(|t| array_type_dims(&t)).unwrap_or_default();
    match super::strip_parens(e) {
        ast::Expr::PathExpr(p) => {
            let Some(name) = p
                .path()
                .and_then(|p| p.as_single_name_ref())
                .map(|n| n.text().to_string())
            else {
                return Vec::new();
            };
            match decl_of(e) {
                Some(Decl::Let(ty, init)) => {
                    let dims = type_dims(ty);
                    if !dims.is_empty() {
                        return dims;
                    }
                    return init
                        .map(|i| array_dims_in_file(&i, depth + 1))
                        .unwrap_or_default();
                }
                Some(Decl::Param(ty)) => return type_dims(ty),
                None => {}
            }
            // `const ARR: [T; N] = ..`
            type_dims(file_items(&root, |i| i.consts.get(&name).and_then(|c| c.ty())))
        }
        ast::Expr::CallExpr(c) => match c.expr() {
            Some(ast::Expr::PathExpr(p)) => p
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .map(|f| fn_ret_dims(&root, f.text()))
                .unwrap_or_default(),
            _ => Vec::new(),
        },
        ast::Expr::MethodCallExpr(m) => {
            let Some(name) = m.name_ref() else {
                return Vec::new();
            };
            let dims = fn_ret_dims(&root, name.text());
            if !dims.is_empty() {
                return dims;
            }
            // `arr.map(f)` keeps the length (not the elements'); `arr.clone()` keeps it all.
            let recv = || m.receiver().map(|r| array_dims_in_file(&r, depth + 1)).unwrap_or_default();
            match &*name.text() {
                "map" => recv().into_iter().take(1).collect(),
                "clone" => recv(),
                _ => Vec::new(),
            }
        }
        ast::Expr::FieldExpr(fe) => {
            let Some(field) = fe.name_ref().map(|n| n.text().to_string()) else {
                return Vec::new();
            };
            let tys = file_items(&root, |i| i.fields.get(&field).cloned()).unwrap_or_default();
            agreed(tys.into_iter().map(type_dims).collect())
        }
        _ => Vec::new(),
    }
}

/// Where the local a path expression names is declared.
pub enum Decl {
    /// `let name: ty = init;`
    Let(Option<ast::Type>, Option<ast::Expr>),
    /// A parameter `name: ty`.
    Param(Option<ast::Type>),
}

/// The nearest `let name ..` before `e` in a block around it, else a parameter `name` of a
/// function around it.
pub fn decl_of(e: &ast::Expr) -> Option<Decl> {
    let root = e.syntax().ancestors().last()?;
    decl_at(&root, e, e.syntax().text_range().start())
}

/// `decl_of` for `e` found at `at` in the file `root` (`e` may be a macro argument parsed on
/// its own).
pub fn decl_at(
    root: &ra_ap_syntax::SyntaxNode,
    e: &ast::Expr,
    at: ra_ap_syntax::TextSize,
) -> Option<Decl> {
    use ast::HasName;
    let ast::Expr::PathExpr(p) = super::strip_parens(e) else {
        return None;
    };
    let name = p.path()?.as_single_name_ref()?.text().to_string();
    let name_of = |n: Option<ast::Name>| n.map(|n| n.text().to_string());
    let here = root.token_at_offset(at).right_biased()?.parent()?;
    let mut best: Option<ast::LetStmt> = None;
    // (Only `let`s in a block around `e` count: those of its outermost one.)
    let outer = here.ancestors().filter(|a| ast::BlockExpr::can_cast(a.kind())).last();
    for l in outer.iter().flat_map(|b| b.descendants()).filter_map(ast::LetStmt::cast) {
        if l.syntax().text_range().end() > at {
            continue;
        }
        if let Some(ast::Pat::IdentPat(ip)) = l.pat()
            && name_of(ip.name()).as_deref() == Some(name.as_str())
            && here.ancestors().any(|a| {
                a.text_range().contains_range(l.syntax().text_range())
                    && ast::BlockExpr::can_cast(a.kind())
            })
        {
            best = Some(l);
        }
    }
    if let Some(l) = best {
        return Some(Decl::Let(l.ty(), l.initializer()));
    }
    for f in here.ancestors().filter_map(ast::Fn::cast) {
        for prm in f.param_list().into_iter().flat_map(|pl| pl.params()) {
            if let Some(ast::Pat::IdentPat(ip)) = prm.pat()
                && name_of(ip.name()).as_deref() == Some(name.as_str())
            {
                return Some(Decl::Param(prm.ty()));
            }
        }
    }
    None
}

/// `e` without the wrappers `array_expr_len` looks through.
fn strip_wrappers(e: &ast::Expr) -> ast::Expr {
    match e {
        ast::Expr::ParenExpr(p) => p.expr().map(|i| strip_wrappers(&i)),
        ast::Expr::RefExpr(r) => r.expr().map(|i| strip_wrappers(&i)),
        ast::Expr::TryExpr(t) => t.expr().map(|i| strip_wrappers(&i)),
        ast::Expr::MethodCallExpr(m)
            if m.name_ref().is_some_and(|n| {
                matches!(n.text().to_string().as_str(), "unwrap" | "expect" | "ok")
            }) =>
        {
            m.receiver().map(|i| strip_wrappers(&i))
        }
        _ => None,
    }
    .unwrap_or_else(|| e.clone())
}

/// The dimensions all of `all` share, or none when they differ (or one is unknown).
fn agreed(all: Vec<Vec<usize>>) -> Vec<usize> {
    match all.split_first() {
        Some((first, rest)) if !first.is_empty() && rest.iter().all(|d| d == first) => {
            first.clone()
        }
        _ => Vec::new(),
    }
}

/// The array dimensions every function named `name` in the file returns, if they agree.
fn fn_ret_dims(root: &ra_ap_syntax::SyntaxNode, name: &str) -> Vec<usize> {
    let tys = file_items(root, |i| i.fns.get(name).cloned()).unwrap_or_default();
    agreed(
        tys.into_iter()
            .map(|t| t.map(|t| array_type_dims(&t)).unwrap_or_default())
            .collect(),
    )
}

/// The file's items by name, for the lookups above (each would otherwise search the file).
#[derive(Default)]
struct FileItems {
    /// Every function's and method's return type.
    fns: std::collections::HashMap<String, Vec<Option<ast::Type>>>,
    /// The first `const` of each name.
    consts: std::collections::HashMap<String, ast::Const>,
    /// Every named struct or variant field's type.
    fields: std::collections::HashMap<String, Vec<Option<ast::Type>>>,
}

/// `f` of the items of the file `root`, indexed once per tree (the last one kept).
fn file_items<R>(root: &ra_ap_syntax::SyntaxNode, f: impl FnOnce(&FileItems) -> R) -> R {
    use ast::HasName;
    thread_local! {
        static ITEMS: std::cell::RefCell<Option<(ra_ap_syntax::SyntaxNode, std::rc::Rc<FileItems>)>> =
            const { std::cell::RefCell::new(None) };
    }
    let kept = ITEMS.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|(r, _)| r == root)
            .map(|(_, i)| i.clone())
    });
    let items = kept.unwrap_or_else(|| {
        let mut items = FileItems::default();
        let name = |n: Option<ast::Name>| n.map(|n| n.text().to_string());
        for n in root.descendants() {
            if let Some(x) = ast::Fn::cast(n.clone()) {
                if let Some(k) = name(x.name()) {
                    let ret = x.ret_type().and_then(|r| r.ty());
                    items.fns.entry(k).or_default().push(ret);
                }
            } else if let Some(x) = ast::Const::cast(n.clone()) {
                if let Some(k) = name(x.name()) {
                    items.consts.entry(k).or_insert(x);
                }
            } else if let Some(x) = ast::RecordField::cast(n)
                && let Some(k) = name(x.name())
            {
                items.fields.entry(k).or_default().push(x.ty());
            }
        }
        let items = std::rc::Rc::new(items);
        ITEMS.with(|c| *c.borrow_mut() = Some((root.clone(), items.clone())));
        items
    });
    f(&items)
}

/// What's known of a value's array lengths, for a pattern over it (`Checker::pat_fits`).
pub enum PatShape {
    /// An array's nested lengths (`[[u8; 3]; 2]` → `[2, 3]`).
    Array(Vec<usize>),
    Tuple(Vec<PatShape>),
    Unknown,
}

fn dims_shape(dims: Vec<usize>) -> PatShape {
    if dims.is_empty() {
        PatShape::Unknown
    } else {
        PatShape::Array(dims)
    }
}

fn type_shape(t: &ast::Type) -> PatShape {
    match t {
        ast::Type::TupleType(tt) => PatShape::Tuple(tt.fields().map(|f| type_shape(&f)).collect()),
        ast::Type::ParenType(p) => p.ty().map(|t| type_shape(&t)).unwrap_or(PatShape::Unknown),
        t => dims_shape(array_type_dims(t)),
    }
}

fn expr_shape(e: &ast::Expr) -> PatShape {
    match super::strip_parens(e) {
        ast::Expr::TupleExpr(te) => PatShape::Tuple(te.fields().map(|f| expr_shape(&f)).collect()),
        e => dims_shape(array_dims_in_file(&e, 0)),
    }
}


/// The element type of a sequence type: `Vec<T>`, `VecDeque<T>`, `Box<[T]>`, `[T]`, `[T; N]`,
/// through references.
fn elem_type(t: &ast::Type) -> Option<ast::Type> {
    use ra_ap_syntax::ast::HasGenericArgs;
    match t {
        ast::Type::RefType(r) => elem_type(&r.ty()?),
        ast::Type::ParenType(p) => elem_type(&p.ty()?),
        ast::Type::SliceType(s) => s.ty(),
        ast::Type::ArrayType(a) => a.ty(),
        ast::Type::PathType(p) => {
            let seg = p.path()?.segment()?;
            let arg = match seg.generic_arg_list()?.generic_args().next()? {
                ast::GenericArg::TypeArg(a) => a.ty()?,
                _ => return None,
            };
            match &*seg.name_ref()?.text() {
                "Vec" | "VecDeque" => Some(arg),
                "Box" | "Rc" | "Arc" => elem_type(&arg),
                _ => None,
            }
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// `ty` as the exhaustiveness check sees the value `e`: arrays inside an `Option`, a
    /// `Result` or a tuple get their lengths from the type the file declares for `e` (`self.0`
    /// with `struct E<T>(Option<[T; 2]>)`) or from `<[T; N]>::try_from(..)`.
    pub(super) fn with_decl_dims(&self, ty: &Ty, e: &ast::Expr) -> Ty {
        if let ast::Expr::CallExpr(c) = super::strip_parens(e)
            && let Some(ast::Expr::PathExpr(p)) = c.expr()
            && let Some(n) = p.path().and_then(|p| array_try_from_len(&p))
            && let Ty::Result(t, err) = self.zonk(ty)
        {
            return Ty::Result(Box::new(self.with_dims(&t, &[n])), err);
        }
        // `v.get_disjoint_mut([i, j])`: `Result<[&mut T; 2], _>`.
        if let ast::Expr::MethodCallExpr(m) = super::strip_parens(e)
            && let Some(dims) = self.std_array_dims.get(&m.syntax().text_range())
            && let Ty::Result(t, err) = self.zonk(ty)
        {
            return Ty::Result(Box::new(self.with_dims(&t, dims)), err);
        }
        let adt_of = |r: &ast::Expr| match self.raw.get(&self.range(r.syntax())).map(|t| self.zonk(t)) {
            Some(Ty::Adt(n, _)) => Some(n),
            _ => None,
        };
        match expr_decl_type(e, &adt_of) {
            Some(aty) => self.with_type_dims(ty, &aty),
            None => self.zonk(ty),
        }
    }

    /// `ty` with the array lengths written in `aty`, its declared type.
    fn with_type_dims(&self, ty: &Ty, aty: &ast::Type) -> Ty {
        use ra_ap_syntax::ast::HasGenericArgs;
        let ty = self.zonk(ty);
        let args = |p: &ast::PathType| -> Option<(String, Vec<ast::Type>)> {
            let seg = p.path()?.segment()?;
            let name = seg.name_ref()?.text().to_string();
            let args = seg
                .generic_arg_list()
                .into_iter()
                .flat_map(|l| l.generic_args())
                .filter_map(|a| match a {
                    ast::GenericArg::TypeArg(t) => t.ty(),
                    _ => None,
                })
                .collect();
            Some((name, args))
        };
        match (aty, ty) {
            (ast::Type::RefType(r), ty) => match r.ty() {
                Some(t) => self.with_type_dims(&ty, &t),
                None => ty,
            },
            (ast::Type::ParenType(p), ty) => match p.ty() {
                Some(t) => self.with_type_dims(&ty, &t),
                None => ty,
            },
            (ast::Type::ArrayType(a), Ty::Vec(e)) => {
                match array_type_dims(aty).first() {
                    Some(&n) => {
                        let inner = match a.ty() {
                            Some(t) => self.with_type_dims(&e, &t),
                            None => *e,
                        };
                        Ty::Coll(
                            crate::ty::Coll::FixedArray(n),
                            Box::new(Ty::Vec(Box::new(inner))),
                        )
                    }
                    None => Ty::Vec(e),
                }
            }
            (ast::Type::TupleType(tt), Ty::Tuple(es)) => {
                let fields: Vec<ast::Type> = tt.fields().collect();
                if fields.len() != es.len() {
                    return Ty::Tuple(es);
                }
                Ty::Tuple(
                    es.iter()
                        .zip(&fields)
                        .map(|(e, f)| self.with_type_dims(e, f))
                        .collect(),
                )
            }
            (ast::Type::PathType(p), Ty::Option(i)) => match args(p) {
                Some((n, a)) if n == "Option" && a.len() == 1 => {
                    Ty::Option(Box::new(self.with_type_dims(&i, &a[0])))
                }
                _ => Ty::Option(i),
            },
            (ast::Type::PathType(p), Ty::Result(t, e)) => match args(p) {
                Some((n, a)) if n == "Result" && a.len() == 2 => Ty::Result(
                    Box::new(self.with_type_dims(&t, &a[0])),
                    Box::new(self.with_type_dims(&e, &a[1])),
                ),
                _ => Ty::Result(t, e),
            },
            (_, ty) => ty,
        }
    }
}

/// The type the file declares for `e`: a local's or parameter's annotation, or a field's type
/// in the struct its receiver's declared type (or `self`'s impl) names.
fn expr_decl_type(
    e: &ast::Expr,
    adt_of: &dyn Fn(&ast::Expr) -> Option<String>,
) -> Option<ast::Type> {
    use ast::HasName;
    match super::strip_parens(e) {
        ast::Expr::PathExpr(p) => {
            let path = p.path()?;
            if path.as_single_segment().is_some_and(|s| s.self_token().is_some()) {
                let imp = e.syntax().ancestors().find_map(ast::Impl::cast)?;
                return imp.self_ty();
            }
            match decl_of(e)? {
                Decl::Let(ty, _) | Decl::Param(ty) => ty,
            }
        }
        ast::Expr::RefExpr(r) => expr_decl_type(&r.expr()?, adt_of),
        ast::Expr::FieldExpr(fe) => {
            let recv = fe.expr()?;
            let name = match expr_decl_type(&recv, adt_of).and_then(|t| struct_name(&t)) {
                Some(n) => n,
                None => adt_of(&recv)?,
            };
            let root = e.syntax().ancestors().last()?;
            let st = root
                .descendants()
                .filter_map(ast::Struct::cast)
                .find(|s| s.name().is_some_and(|n| n.text() == name.as_str()))?;
            let field = fe.name_ref()?.text().to_string();
            match st.field_list()? {
                ast::FieldList::RecordFieldList(l) => l
                    .fields()
                    .find(|f| f.name().is_some_and(|n| n.text() == field.as_str()))?
                    .ty(),
                ast::FieldList::TupleFieldList(l) => {
                    l.fields().nth(field.parse::<usize>().ok()?)?.ty()
                }
            }
        }
        _ => None,
    }
}

/// The name a struct type is written with (`&E<T>` → `E`).
fn struct_name(t: &ast::Type) -> Option<String> {
    match t {
        ast::Type::RefType(r) => struct_name(&r.ty()?),
        ast::Type::ParenType(p) => struct_name(&p.ty()?),
        ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
        _ => None,
    }
}

/// The length of the array `std::array::from_fn(f)` (the call `c`) makes: its turbofish
/// (`from_fn::<u8, 3, _>`, `from_fn::<_, N, _>` with a `const N` of the file or a const
/// parameter), else what the code around it writes, as for `try_into()`. An inner `from_fn` in
/// the closure of an outer one (`from_fn(|i| from_fn(|j| ..))`) takes its length from one level
/// into the outer one's slot (`let c: [[i32; 2]; 3]`, a struct field, a parameter, ..).
pub fn array_from_fn_len(c: &ast::CallExpr, ext: ExtParams) -> Option<TryLen> {
    use ra_ap_syntax::ast::HasGenericArgs;
    use ra_ap_syntax::SyntaxKind;
    let turbofish = |c: &ast::CallExpr| -> Option<TryLen> {
        let ast::Expr::PathExpr(pe) = c.expr()? else { return None };
        let gl = pe.path()?.segment()?.generic_arg_list()?;
        let n = gl.generic_args().nth(1)?;
        let text = n.syntax().text().to_string().trim().to_string();
        if let Ok(n) = text.trim_end_matches("usize").replace('_', "").parse() {
            return Some(TryLen::Lit(n));
        }
        if let Some(n) = named_const_len(c.syntax(), &text) {
            return Some(TryLen::Lit(n));
        }
        const_param_item(c.syntax(), &text).map(|_| TryLen::Param(text))
    };
    if let Some(n) = turbofish(c) {
        return Some(n);
    }
    let is_from_fn = |c: &ast::CallExpr| {
        matches!(c.expr(), Some(ast::Expr::PathExpr(pe)) if pe.path().is_some_and(|p| {
            let t = p.syntax().text().to_string();
            let t = t.split("::<").next().unwrap_or("").to_string();
            t == "from_fn" || t.ends_with("array::from_fn")
        }))
    };
    let mut level = 0;
    let mut call = c.clone();
    loop {
        let mut n = call.syntax().clone();
        // (`|i| { from_fn(..) }`: the block's tail.)
        while let Some(p) = n.parent()
            && matches!(p.kind(), SyntaxKind::STMT_LIST | SyntaxKind::BLOCK_EXPR | SyntaxKind::PAREN_EXPR)
        {
            if p.kind() == SyntaxKind::STMT_LIST
                && ast::StmtList::cast(p.clone()).and_then(|s| s.tail_expr()).is_none_or(|t| t.syntax() != &n)
            {
                break;
            }
            n = p;
        }
        let Some(outer) = n
            .parent()
            .filter(|p| p.kind() == SyntaxKind::CLOSURE_EXPR)
            .and_then(|p| p.parent())
            .filter(|p| p.kind() == SyntaxKind::ARG_LIST)
            .and_then(|p| p.parent())
            .and_then(ast::CallExpr::cast)
            .filter(|o| is_from_fn(o))
        else {
            break;
        };
        level += 1;
        call = outer;
    }
    // (An outer call's turbofish gives only its own length.)
    if level > 0 && turbofish(&call).is_some() {
        return None;
    }
    PARAM_LEN.with(|p| *p.borrow_mut() = (Some(c.syntax().clone()), None));
    ARRAY_LEVEL.with(|l| l.set(level));
    let n = slot_len(call.syntax().clone(), vec![], 0, ext);
    ARRAY_LEVEL.with(|l| l.set(0));
    let (_, param) = PARAM_LEN.with(|p| std::mem::take(&mut *p.borrow_mut()));
    match (n, param) {
        (Some(PARAM_SENTINEL), Some(name)) => Some(TryLen::Param(name)),
        (Some(PARAM_SENTINEL), None) | (None, _) => None,
        (Some(n), _) => Some(TryLen::Lit(n)),
    }
}
