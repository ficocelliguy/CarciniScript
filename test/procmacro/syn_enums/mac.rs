// syn's `Type` and `Expr` matched as enums: `Type::Path` with its segments' generic arguments
// (`Option<T>`, `Vec<T>`), `Type::Reference`, `Type::Tuple`, `Type::Array` / `Slice`, and
// `Expr::Lit` / `Expr::Path` / `Expr::Binary` / `Expr::Call` / `Expr::MethodCall` in an attribute.
use proc_macro::TokenStream;
use quote::quote;
use syn::{
    BinOp, Data, DeriveInput, Expr, ExprLit, Fields, GenericArgument, Lit, PathArguments, Type,
    TypePath, TypeReference, parse_macro_input,
};

/// The type inside `Option<..>`, if `ty` is one.
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(TypePath { qself: None, path }) = ty else {
        return None;
    };
    let seg = path.segments.last()?;
    if seg.ident != "Option" {
        return None;
    }
    match &seg.arguments {
        PathArguments::AngleBracketed(args) => match args.args.first()? {
            GenericArgument::Type(t) => Some(t),
            _ => None,
        },
        _ => None,
    }
}

fn kind(ty: &Type) -> String {
    if let Some(inner) = option_inner(ty) {
        return format!("optional {}", kind(inner));
    }
    match ty {
        Type::Path(p) => {
            let seg = p.path.segments.last().unwrap();
            let n = match &seg.arguments {
                PathArguments::AngleBracketed(a) => a.args.len(),
                _ => 0,
            };
            format!("path {} ({} args, {} segments)", seg.ident, n, p.path.segments.len())
        }
        Type::Reference(TypeReference { mutability, elem, .. }) => {
            format!("{} {}", if mutability.is_some() { "mut ref to" } else { "ref to" }, kind(elem))
        }
        Type::Tuple(t) => format!("tuple of {}", t.elems.iter().map(kind).collect::<Vec<_>>().join(", ")),
        Type::Array(a) => format!("array of {}", kind(&a.elem)),
        Type::Slice(s) => format!("slice of {}", kind(&s.elem)),
        Type::Never(_) => "never".to_string(),
        _ => "other".to_string(),
    }
}

fn describe_expr(e: &Expr) -> String {
    match e {
        Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) => format!("int {}", i.base10_digits()),
        Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) => format!("str {:?}", s.value()),
        Expr::Lit(_) => "other literal".to_string(),
        Expr::Path(p) => format!("path {}", p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::")),
        Expr::Binary(b) => {
            let op = match b.op {
                BinOp::Add(_) => "+",
                BinOp::Mul(_) => "*",
                BinOp::Sub(_) => "-",
                _ => "?",
            };
            format!("({} {} {})", describe_expr(&b.left), op, describe_expr(&b.right))
        }
        Expr::Call(c) => format!("call {} with {} args", describe_expr(&c.func), c.args.len()),
        Expr::MethodCall(m) => format!("method {} on {}", m.method, describe_expr(&m.receiver)),
        Expr::Unary(u) => format!("unary {}", describe_expr(&u.expr)),
        _ => "other".to_string(),
    }
}

/// `#[derive(Shapes)]` with `#[default(expr)]` on fields: `T::shapes()` lists each field's type
/// shape and its default's expression shape.
#[proc_macro_derive(Shapes, attributes(default))]
pub fn shapes(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let Data::Struct(s) = &input.data else { panic!("structs only") };
    let Fields::Named(f) = &s.fields else { panic!("named fields only") };
    let mut lines = Vec::new();
    for field in f.named.iter() {
        let mut line = format!("{}: {}", field.ident.as_ref().unwrap(), kind(&field.ty));
        for attr in &field.attrs {
            if attr.path().is_ident("default") {
                let e: Expr = attr.parse_args().unwrap();
                line.push_str(&format!(" = {}", describe_expr(&e)));
            }
        }
        lines.push(line);
    }
    quote! {
        impl #name {
            pub fn shapes() -> Vec<&'static str> {
                vec![#(#lines),*]
            }
        }
    }
    .into()
}
