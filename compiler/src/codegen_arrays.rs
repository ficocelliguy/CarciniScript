//! Fixed-size arrays where their length matters, which the types (`[T; N]` is a `Vec<T>`) don't
//! carry: `Default` of `[T; N]` is N default elements, read from the written type (a field of a
//! `#[derive(Default)]` struct, or a `let` annotation). A child module of `codegen`.

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};

use super::{Codegen, Frag, default_value};
use crate::ty::Ty;

impl Codegen<'_> {
    /// The default of an array type with a known length (`[u32; 4]`, `[[u8; 2]; SIZE]`): N
    /// default elements, each made fresh. `resolved` is its type (a `Vec`). None for other types.
    pub(super) fn array_default(&mut self, t: &ast::Type, resolved: &Ty) -> Option<String> {
        let ast::Type::ArrayType(a) = t else {
            return None;
        };
        let len_text = a.const_arg()?.syntax().text().to_string();
        let len_text = len_text.trim();
        let len = match len_text
            .trim_end_matches("usize")
            .replace('_', "")
            .parse::<usize>()
        {
            Ok(n) => n.to_string(),
            // A `const` item.
            Err(_) => self.consts.get(len_text)?.clone(),
        };
        let elem_ty = a.ty()?;
        let elem_resolved = match resolved {
            Ty::Vec(e) => (**e).clone(),
            _ => Ty::Unknown,
        };
        let elem = match self.array_default(&elem_ty, &elem_resolved) {
            Some(e) => e,
            None => default_value(&elem_resolved)?,
        };
        Some(format!("Array.from({{ length: {len} }}, () => {elem})"))
    }

    /// The default of each field of a struct with a `[T; N]` field, by the written types
    /// (None for a field that isn't such an array).
    pub(super) fn field_array_defaults(
        &mut self,
        node: &ra_ap_syntax::SyntaxNode,
        resolved: &[Ty],
    ) -> Vec<Option<String>> {
        let types: Vec<Option<ast::Type>> =
            match ast::Struct::cast(node.clone()).and_then(|s| s.field_list()) {
                Some(ast::FieldList::RecordFieldList(l)) => l.fields().map(|f| f.ty()).collect(),
                Some(ast::FieldList::TupleFieldList(l)) => l.fields().map(|f| f.ty()).collect(),
                None => Vec::new(),
            };
        types
            .iter()
            .zip(resolved)
            .map(|(t, r)| t.as_ref().and_then(|t| self.array_default(t, r)))
            .collect()
    }

    /// `<[i64; 2]>::try_from(v)`: `Ok` of `v` (a copy of a slice) when it has 2 elements, else
    /// `Err` of `v` (a `TryFromSliceError` for a slice).
    pub(super) fn emit_array_try_from(
        &mut self,
        c: &ast::CallExpr,
        path: &ast::Path,
    ) -> Option<(Frag, Ty)> {
        let n = crate::typeck::array_try_from_len(path)?;
        let a = c.arg_list()?.args().next()?;
        let slice = matches!(crate::typeck::strip_parens(&a), ast::Expr::RefExpr(_));
        let (v, t) = self.emit_expr(&a, None);
        let v = self.by_value(&a, v, &t);
        let mut f = Frag::mapped(self.off(c.syntax()), "κσ.$arrayTryFrom(");
        f.append(v).push(format!(", {n}, {slice})"));
        Some((f, self.ty_of(c.syntax()).unwrap_or(Ty::Unknown)))
    }

    /// `Default::default()` where the code around it writes an array type, or a tuple holding one:
    /// a `let` annotation (`let x: [u8; 2] = ..`), the function's return type (its tail or a
    /// `return`), or a field of one of the file's structs (`S { a: Default::default() }`).
    pub(super) fn let_array_default(&mut self, c: &ast::CallExpr) -> Option<String> {
        let t = written_type_at(c.syntax())?;
        let t = self_assoc_type(c.syntax(), &t).unwrap_or(t);
        let resolved = self.ty_of(c.syntax()).unwrap_or(Ty::Unknown);
        self.tuple_array_default(&t, &resolved)
    }

    /// `Default::default()` where the code around it writes `Self::W` in a trait's default
    /// method: the implementing class's `type W` makes it.
    pub(super) fn self_assoc_default(&mut self, c: &ast::CallExpr) -> Option<String> {
        if !self.in_trait_default || self.ext_class.is_some() {
            return None;
        }
        let ast::Type::PathType(p) = written_type_at(c.syntax())? else { return None };
        let p = p.path()?;
        if p.qualifier()?.syntax().text() != "Self" {
            return None;
        }
        let a = p.segment()?.name_ref()?.text().to_string();
        let cls = if self.lookup("self").is_some() { "this.constructor" } else { "this" };
        Some(format!("{cls}.$at${a}.default()"))
    }

    /// `array_default`, also inside a tuple type (`([u8; 2], String)`); None when no array is
    /// in it.
    fn tuple_array_default(&mut self, t: &ast::Type, resolved: &Ty) -> Option<String> {
        match (t, resolved) {
            (ast::Type::ParenType(p), _) => self.tuple_array_default(&p.ty()?, resolved),
            (ast::Type::TupleType(tt), Ty::Tuple(rs)) => {
                let fields: Vec<ast::Type> = tt.fields().collect();
                if fields.len() != rs.len() {
                    return None;
                }
                let mut any = false;
                let mut out = Vec::new();
                for (f, r) in fields.iter().zip(rs) {
                    match self.tuple_array_default(f, r) {
                        Some(d) => {
                            any = true;
                            out.push(d);
                        }
                        None => out.push(default_value(r)?),
                    }
                }
                any.then(|| format!("[{}]", out.join(", ")))
            }
            _ => self.array_default(t, resolved),
        }
    }
}

/// `Self::W` inside an `impl` that writes `type W = [u8; 3];`: that type.
fn self_assoc_type(at: &ra_ap_syntax::SyntaxNode, t: &ast::Type) -> Option<ast::Type> {
    use ra_ap_syntax::ast::HasName;
    let ast::Type::PathType(p) = t else { return None };
    let p = p.path()?;
    if p.qualifier()?.syntax().text() != "Self" {
        return None;
    }
    let name = p.segment()?.name_ref()?.text().to_string();
    let imp = at.ancestors().find_map(ast::Impl::cast)?;
    imp.assoc_item_list()?.assoc_items().find_map(|i| match i {
        ast::AssocItem::TypeAlias(ta) if ta.name().is_some_and(|n| n.text() == name.as_str()) => ta.ty(),
        _ => None,
    })
}

/// The type the code around `n` writes for its value: a `let` annotation, the enclosing
/// function's return type (from its tail, through blocks, or a `return`), or the written type
/// of a struct field it fills.
fn written_type_at(n: &ra_ap_syntax::SyntaxNode) -> Option<ast::Type> {
    use ra_ap_syntax::SyntaxKind;
    let mut n = n.clone();
    loop {
        let p = n.parent()?;
        match p.kind() {
            SyntaxKind::PAREN_EXPR => {}
            SyntaxKind::LET_STMT => {
                let l = ast::LetStmt::cast(p)?;
                if l.initializer()?.syntax() != &n {
                    return None;
                }
                return l.ty();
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
                // (A closure's body, or a labeled / unsafe block: not the function's.)
                if let Some(f) = block.parent().and_then(ast::Fn::cast) {
                    return f.ret_type()?.ty();
                }
                if ast::BlockExpr::cast(block.clone())?.modifier().is_some() {
                    return None;
                }
                n = block;
                continue;
            }
            SyntaxKind::RECORD_EXPR_FIELD => {
                use ra_ap_syntax::ast::{HasGenericParams, HasName};
                let f = ast::RecordExprField::cast(p)?;
                let field = f.field_name()?.text().to_string();
                let rec = f.syntax().ancestors().find_map(ast::RecordExpr::cast)?;
                let name = rec.path()?.segment()?.name_ref()?.text().to_string();
                let root = rec.syntax().ancestors().last()?;
                let mut found = root
                    .descendants()
                    .filter_map(ast::Struct::cast)
                    .filter(|s| s.name().is_some_and(|x| x.text() == name.as_str()));
                let s = found.next()?;
                if found.next().is_some() || s.generic_param_list().is_some() {
                    return None;
                }
                let Some(ast::FieldList::RecordFieldList(l)) = s.field_list() else {
                    return None;
                };
                return l
                    .fields()
                    .find(|x| x.name().is_some_and(|x| x.text() == field.as_str()))?
                    .ty();
            }
            _ => return None,
        }
        n = p;
    }
}
