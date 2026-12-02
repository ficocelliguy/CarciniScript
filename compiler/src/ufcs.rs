//! Path-call syntax for methods of built-in types, as a pre-pass over the source tokens (so it
//! reaches macro arguments too): `u64::pow(2, 40)` is written as `(2u64).pow(40)`, `str::len(&s)`
//! as `(s).len()`, and a method named as a value (`.fold(0, i32::max)`, `.map(str::trim)`)
//! becomes a closure, `(|a, b| a.max(b))`. The same for some methods of `Vec`, `Option` and std
//! traits (`.map(Vec::len)`, `.map(Into::into)`, `std::error::Error::source(&e)`). An `OffsetMap`
//! keeps positions pointing at the original text.

use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxToken,
    ast::{self, HasName},
};

use crate::mbe::OffsetMap;

const PRIMS: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "char", "bool", "str", "String",
];

/// Other types and std traits whose methods are named by path (`Vec::len`,
/// `std::error::Error::source`); their receivers' types aren't written into the closures.
const OTHERS: &[&str] = &[
    "Vec", "Option", "Result", "Into", "From", "Clone", "ToString", "Error", "Deref", "DerefMut",
    "AsRef", "AsMut", "Borrow", "BorrowMut", "TryFrom", "Hash",
];

/// The std conversion traits of `OTHERS` whose argument may be written on the trait
/// (`AsRef::<str>::as_ref(&n)`, `Borrow::<str>::borrow(&w)`): it's dropped, and the receiver's
/// method (`(n).as_ref()`) settles by the expected type, as a method call does.
const CONV_TRAITS: &[&str] = &["AsRef", "AsMut", "Borrow", "BorrowMut"];

/// The `std::ops` / `std::cmp` traits whose methods are an operator: `Add::add(a, b)`,
/// `<V as Add>::add(a, b)` and `i32::add(1, 2)` are `((a) + (b))`, and `.fold(0, Add::add)` takes
/// `(|a, b| a + b)`. With the operator, and whether it's unary.
const OP_TRAITS: &[(&str, &str, &str, bool)] = &[
    ("Add", "add", "+", false),
    ("Sub", "sub", "-", false),
    ("Mul", "mul", "*", false),
    ("Div", "div", "/", false),
    ("Rem", "rem", "%", false),
    ("BitAnd", "bitand", "&", false),
    ("BitOr", "bitor", "|", false),
    ("BitXor", "bitxor", "^", false),
    ("Shl", "shl", "<<", false),
    ("Shr", "shr", ">>", false),
    ("Neg", "neg", "-", true),
    ("Not", "not", "!", true),
    ("PartialEq", "eq", "==", false),
    ("PartialEq", "ne", "!=", false),
    ("PartialOrd", "lt", "<", false),
    ("PartialOrd", "le", "<=", false),
    ("PartialOrd", "gt", ">", false),
    ("PartialOrd", "ge", ">=", false),
];

/// The methods (taking `self`) these types have, with how many more arguments they take.
fn arity(prim: &str, method: &str) -> Option<usize> {
    match (prim, method) {
        (
            "Vec",
            "len" | "is_empty" | "iter" | "first" | "last" | "to_vec" | "into_iter" | "clone"
            | "as_slice" | "as_mut_slice",
        ) => return Some(0),
        ("Vec", "contains") => return Some(1),
        ("Option", "is_some" | "is_none" | "unwrap" | "unwrap_or_default" | "flatten") => {
            return Some(0);
        }
        ("Option", "expect" | "unwrap_or" | "ok_or") => return Some(1),
        (
            "Result",
            "is_ok" | "is_err" | "ok" | "err" | "unwrap" | "unwrap_err" | "unwrap_or_default",
        ) => return Some(0),
        ("Result", "expect" | "expect_err" | "unwrap_or") => return Some(1),
        // (`From::from(x)` is `x.into()`, see `emitted`.)
        ("From", "from") => return Some(0),
        // (`TryFrom::try_from(x)` is `x.try_into()`; `Hash::hash(&x, &mut h)` is `x.hash(&mut h)`.)
        ("TryFrom", "try_from") => return Some(0),
        ("Hash", "hash") => return Some(1),
        ("Into", "into") | ("Clone", "clone") | ("ToString", "to_string") => return Some(0),
        ("Error", "source" | "description") => return Some(0),
        ("Deref", "deref") | ("DerefMut", "deref_mut") => return Some(0),
        ("AsRef", "as_ref") | ("AsMut", "as_mut") | ("Borrow", "borrow") | ("BorrowMut", "borrow_mut") => {
            return Some(0);
        }
        ("Vec" | "Option" | "Result" | "Into" | "From" | "Clone" | "ToString" | "Error" | "Deref" | "DerefMut"
        | "AsRef" | "AsMut" | "Borrow" | "BorrowMut" | "TryFrom" | "Hash", _) => {
            return None;
        }
        // `u64::from_str(s)` is `s.parse::<u64>()`, see `emitted`.
        (p, "from_str") if p != "str" => return Some(0),
        _ => {}
    }
    let numeric = !matches!(prim, "char" | "bool" | "str" | "String");
    let float = matches!(prim, "f32" | "f64");
    if numeric {
        if method.starts_with("checked_")
            || method.starts_with("wrapping_")
            || method.starts_with("saturating_")
            || method.starts_with("overflowing_")
        {
            let unary = method.ends_with("_neg")
                || method.ends_with("_abs")
                || matches!(method, "checked_next_power_of_two" | "checked_ilog2" | "checked_ilog10");
            return Some(if unary { 0 } else { 1 });
        }
        return Some(match method {
            "abs" | "signum" | "to_string" | "count_ones" | "count_zeros" | "leading_zeros"
            | "trailing_zeros" | "is_power_of_two" | "ilog2" | "ilog10" | "isqrt"
            | "is_positive" | "is_negative" | "next_power_of_two" | "to_le_bytes" | "to_be_bytes"
            | "to_ne_bytes" | "to_le" | "to_be" | "from_le" | "from_be" | "swap_bytes" | "reverse_bits"
            | "cast_signed" | "cast_unsigned" | "unsigned_abs" | "leading_ones"
            | "trailing_ones" => 0,
            // (`u8`'s ASCII methods: `.all(u8::is_ascii_digit)`, `.map(u8::to_ascii_lowercase)`.)
            m if !float && (m.starts_with("is_ascii") || m.starts_with("to_ascii_")) => 0,
            "pow" | "min" | "max" | "rem_euclid" | "div_euclid" | "abs_diff" | "cmp"
            | "partial_cmp" | "rotate_left" | "rotate_right" | "div_ceil" | "next_multiple_of"
            | "eq_ignore_ascii_case" | "midpoint" | "ilog" => 1,
            "clamp" => 2,
            _ if float => match method {
                "sqrt" | "cbrt" | "floor" | "ceil" | "round" | "trunc" | "fract" | "exp"
                | "exp2" | "exp_m1" | "ln" | "ln_1p" | "log10" | "log2" | "sin" | "cos" | "tan"
                | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "asinh" | "acosh"
                | "atanh" | "recip" | "to_radians" | "to_degrees" | "is_nan" | "is_finite"
                | "is_infinite" | "is_sign_negative" | "is_sign_positive" | "to_bits" | "classify" | "next_up" | "next_down" | "round_ties_even" => 0,
                "powi" | "powf" | "atan2" | "hypot" | "copysign" | "log" | "total_cmp" => 1,
                "mul_add" => 2,
                _ => return None,
            },
            _ => return None,
        });
    }
    Some(match (prim, method) {
        ("char", m) => match m {
            "to_digit" => 1,
            m if m.starts_with("is_") || m.starts_with("to_") || m == "len_utf8" => 0,
            _ => return None,
        },
        ("bool", "then_some") => 1,
        ("bool", "then") => 1,
        ("str" | "String", m) => match m {
            "len" | "is_empty" | "trim" | "trim_start" | "trim_end" | "to_uppercase"
            | "to_lowercase" | "to_ascii_uppercase" | "to_ascii_lowercase" | "chars" | "bytes"
            | "lines" | "split_whitespace" | "to_string" | "to_owned" | "as_str"
            | "char_indices" => 0,
            "contains"
            | "starts_with"
            | "ends_with"
            | "split"
            | "find"
            | "repeat"
            | "push_str"
            | "push"
            | "strip_prefix"
            | "strip_suffix"
            | "eq_ignore_ascii_case" => 1,
            "replace" => 2,
            _ => return None,
        },
        _ => return None,
    })
}

/// The method call written for `prim::method`: `u64::from_str(s)` is `s.parse::<u64>()` and
/// `From::from(x)` is `x.into()`.
fn emitted(prim: &str, method: &str) -> String {
    match (prim, method) {
        ("From", "from") => "into".to_string(),
        ("TryFrom", "try_from") => "try_into".to_string(),
        (p, "from_str") => format!("parse::<{p}>"),
        _ => method.to_string(),
    }
}

/// An operator trait's method named by path at `toks[i]`: `Add::add`, `std::ops::Add::add`,
/// `<V as Add>::add`, `<i32 as std::ops::Add<i32>>::add` or `i32::add`. The index of the path's
/// first token and of the method's, the operator, whether it's unary, and the primitive type that
/// names it (for literal suffixes). Not a trait of the file's own (`traits`). Also `V::add` for a
/// type of the file's with that operator (`op_types`, (type, trait) pairs).
fn op_path(
    toks: &[SyntaxToken],
    i: usize,
    traits: &[String],
    op_types: &[(String, String)],
) -> Option<(usize, usize, &'static str, bool, Option<String>)> {
    let at = |k: usize| {
        toks.get(k)
            .map(|t| t.text().to_string())
            .unwrap_or_default()
    };
    let ident = |k: usize| toks.get(k).is_some_and(|t| t.kind() == SyntaxKind::IDENT);
    // (`::` is one token in a path, two `:` in a macro's tokens.)
    let sep = |k: usize| -> Option<usize> {
        if at(k) == "::" {
            Some(k + 1)
        } else if at(k) == ":" && at(k + 1) == ":" {
            Some(k + 2)
        } else {
            None
        }
    };
    let sep_before = |k: usize| -> Option<usize> {
        if k >= 1 && at(k - 1) == "::" {
            Some(k - 1)
        } else if k >= 2 && at(k - 1) == ":" && at(k - 2) == ":" {
            Some(k - 2)
        } else {
            None
        }
    };
    let op = |tr: &str, m: &str| {
        OP_TRAITS
            .iter()
            .find(|(t, n, _, _)| (tr.is_empty() || *t == tr) && *n == m)
            .filter(|(t, ..)| !traits.iter().any(|u| u == t))
            .map(|(_, _, o, u)| (*o, *u))
    };
    if at(i) == "<" {
        // `<X as [path::]Trait[<..>]>::method`
        let mut depth = 0i32;
        let mut k = i;
        let mut as_at = None;
        loop {
            let t = at(k);
            if t.is_empty() || matches!(t.as_str(), ";" | "{" | "}" | "(" | ")") {
                return None;
            }
            if t == "as" && depth == 1 {
                as_at = Some(k);
            }
            depth += t.chars().filter(|c| *c == '<').count() as i32;
            depth -= t.chars().filter(|c| *c == '>').count() as i32;
            if depth <= 0 {
                break;
            }
            k += 1;
        }
        let (close, as_at) = (k, as_at?);
        // The trait's name: the last segment before its generic arguments.
        let mut tr = as_at + 1;
        let mut j = as_at + 1;
        while j < close && at(j) != "<" {
            if ident(j) {
                tr = j;
            }
            j += 1;
        }
        let m = sep(close + 1)?;
        if !ident(m) {
            return None;
        }
        let (o, u) = op(&at(tr), &at(m))?;
        let prim = (as_at == i + 2 && PRIMS.contains(&at(i + 1).as_str())).then(|| at(i + 1));
        return Some((i, m, o, u, prim));
    }
    if !ident(i) {
        return None;
    }
    let name = at(i);
    let m = sep(i + 1)?;
    if !ident(m) {
        return None;
    }
    let prim = PRIMS.contains(&name.as_str()) && !matches!(name.as_str(), "str" | "String");
    let (o, u) = if prim {
        op("", &at(m))?
    } else if let Some((_, tr)) = op_types.iter().find(|(t, tr)| {
        *t == name && OP_TRAITS.iter().any(|(x, n, ..)| x == tr && *n == at(m))
    }) {
        op(tr, &at(m))?
    } else {
        op(&name, &at(m))?
    };
    // `std::ops::` before the trait.
    let mut first = i;
    if !prim {
        while let Some(s) = sep_before(first)
            && s >= 1
            && matches!(at(s - 1).as_str(), "std" | "core" | "ops" | "cmp")
        {
            first = s - 1;
        }
    }
    if sep_before(first).is_some()
        || (first >= 1 && matches!(at(first - 1).as_str(), "." | "<" | "as" | "impl" | "for"))
    {
        return None;
    }
    Some((first, m, o, u, prim.then_some(name)))
}

/// The file's structs and enums that derive `Clone` and have no inherent `fn clone`.
fn derived_clone_types(file: &ast::SourceFile) -> Vec<String> {
    use ra_ap_syntax::ast::{HasAttrs, HasName};
    let derives = |attrs: ast::AstChildren<ast::Attr>| {
        attrs.into_iter().any(|a| {
            let t = a.syntax().text().to_string();
            t.contains("derive") && t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "Clone")
        })
    };
    let inherent_clone: Vec<String> = file
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .filter(|i| i.trait_().is_none())
        .filter(|i| {
            i.assoc_item_list().is_some_and(|l| {
                l.assoc_items().any(|a| matches!(a, ast::AssocItem::Fn(f) if f.name().is_some_and(|n| n.text() == "clone")))
            })
        })
        .filter_map(|i| match i.self_ty()? {
            ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
            _ => None,
        })
        .collect();
    file.syntax()
        .descendants()
        .filter_map(|n| match ast::Adt::cast(n)? {
            ast::Adt::Struct(s) if derives(s.attrs()) => Some(s.name()?.text().to_string()),
            ast::Adt::Enum(e) if derives(e.attrs()) => Some(e.name()?.text().to_string()),
            _ => None,
        })
        .filter(|n| !inherent_clone.contains(n))
        .collect()
}

/// The (type, trait) pairs of the file's `impl Add for V`s (`std::ops::Add<V>`, `impl<T> Add for
/// V<T>`), where `V` has no inherent method of the trait's (which `V::add` would call).
fn op_impl_types(file: &ast::SourceFile, traits: &[String]) -> Vec<(String, String)> {
    let last = |p: Option<ast::Path>| {
        p.and_then(|p| p.segment())
            .and_then(|s| s.name_ref())
            .map(|n| n.text().to_string())
    };
    let self_name = |i: &ast::Impl| match i.self_ty() {
        Some(ast::Type::PathType(p)) => last(p.path()),
        _ => None,
    };
    let impls: Vec<ast::Impl> = file.syntax().descendants().filter_map(ast::Impl::cast).collect();
    let inherent: Vec<(String, String)> = impls
        .iter()
        .filter(|i| i.trait_().is_none())
        .filter_map(|i| Some((self_name(i)?, i.assoc_item_list()?)))
        .flat_map(|(t, l)| {
            l.assoc_items().filter_map(move |a| match a {
                ast::AssocItem::Fn(f) => Some((t.clone(), f.name()?.text().to_string())),
                _ => None,
            })
        })
        .collect();
    impls
        .iter()
        .filter_map(|i| {
            let tr = match i.trait_()? {
                ast::Type::PathType(p) => last(p.path())?,
                _ => return None,
            };
            let ty = self_name(i)?;
            let (_, m, ..) = OP_TRAITS.iter().find(|(t, ..)| *t == tr)?;
            let shadowed = inherent.iter().any(|(t, n)| *t == ty && n == m);
            (!shadowed && !traits.contains(&tr)).then_some((ty, tr))
        })
        .collect()
}

pub fn has_prim_paths(text: &str) -> bool {
    PRIMS
        .iter()
        .chain(OTHERS)
        .any(|p| text.contains(&format!("{p}::")))
        // (`Result::Ok(1)`, `HashMap::from_iter(..)`, see `expand`.)
        || text.contains("Result::")
        // (`.map(NonZeroUsize::get)`.)
        || (text.contains("NonZero") && text.contains("::get"))
        || text.contains("from_iter")
        || text.contains("::from)")
        || text.contains("::from,")
        // (`.map(Box::new)`, `.unwrap_or_else(Vec::new)`, `.map(Rc::clone)`, see `std_value_path`.)
        || [")", ","].iter().any(|c| {
            ["::new", "::default", "::reverse", "::clone", "::as_ref", "::as_mut"]
                .iter()
                .any(|m| text.contains(&format!("{m}{c}")))
        })
        || text.contains("Ordering::is_")
        // (`T::clone(x)` on a type parameter.)
        || text.contains("::clone(")
        || OP_TRAITS.iter().any(|(t, ..)| {
            text.contains(&format!("{t}::"))
                || text.contains(&format!("as {t}"))
                || text.contains(&format!("ops::{t}"))
        })
}

/// Rewrite path calls and method values of built-in types in `text`, recording the edits in
/// `map`. Whether anything changed.
pub fn expand(text: &mut String, map: &mut OffsetMap) -> bool {
    let file = crate::macros::parse_tree(text);
    let toks: Vec<SyntaxToken> = file
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| !t.kind().is_trivia())
        .collect();
    let at = |i: usize| {
        toks.get(i)
            .map(|t| t.text().to_string())
            .unwrap_or_default()
    };
    let start = |i: usize| usize::from(toks[i].text_range().start());
    let end = |i: usize| usize::from(toks[i].text_range().end());
    // How deep `toks[j]` leaves a scan in turbofish brackets (`Ok::<i32, ()>(1)` is one argument).
    let turbofish = |j: usize, angle: &mut usize| {
        let colons =
            j >= 1 && (at(j - 1) == "::" || (j >= 2 && at(j - 1) == ":" && at(j - 2) == ":"));
        match at(j).as_str() {
            "<" if *angle > 0 || colons => *angle += 1,
            ">" => *angle = angle.saturating_sub(1),
            ">>" => *angle = angle.saturating_sub(2),
            _ => {}
        }
    };
    // Don't touch `macro_rules!` bodies or `use` items.
    let skip = |t: &SyntaxToken| {
        t.parent_ancestors().any(|a| {
            matches!(
                a.kind(),
                SyntaxKind::MACRO_RULES | SyntaxKind::USE | SyntaxKind::ATTR
            )
        })
    };
    // The file's own traits (a `trait Add` isn't `std::ops::Add`).
    let traits: Vec<String> = (1..toks.len())
        .filter(|&k| toks[k - 1].kind() == SyntaxKind::TRAIT_KW)
        .map(at)
        .collect();
    let op_types = op_impl_types(&file, &traits);
    // The file's types with a derived `Clone` and no inherent `clone`: `Bx::clone(&b)` is
    // `(b).clone()`.
    let clone_types = derived_clone_types(&file);
    // The file's own types (a `struct Cell` isn't `std::cell::Cell`).
    let own_types: Vec<String> = (1..toks.len())
        .filter(|&k| matches!(toks[k - 1].kind(), SyntaxKind::STRUCT_KW | SyntaxKind::ENUM_KW | SyntaxKind::TYPE_KW | SyntaxKind::UNION_KW))
        .map(at)
        .collect();
    // The file's own functions: with a `fn Ok` (anyhow has one), `Result::Ok(..)` stays written
    // out, as a bare `Ok(..)` would call it.
    let own_fns: Vec<String> = (1..toks.len())
        .filter(|&k| toks[k - 1].kind() == SyntaxKind::FN_KW)
        .map(at)
        .collect();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i + 3 < toks.len() {
        // `Option::Some(3)`, `std::option::Option::None`, `Result::<i32, String>::Ok(1)` (also as
        // patterns): the variant alone, as the prelude names it (a turbofish moves onto it).
        // type settles it).
        if let Some((first, variant, generics)) = variant_path(&toks, i)
            && !skip(&toks[i])
            && !own_fns.contains(&at(variant))
        {
            match generics {
                // `Result::<A, B>::Ok(1)` is `Ok::<A, B>(1)`.
                Some((lt, gt)) => {
                    edits.push((start(first), start(lt), format!("{}::", at(variant))));
                    edits.push((end(gt), end(variant), String::new()));
                }
                None => edits.push((start(first), start(variant), String::new())),
            }
            i = variant + 1;
            continue;
        }
        // `Add::add(a, b)` is `((a) + (b))`, `Add::add` as a value `(|a, b| a + b)`.
        if let Some((first, m, op, unary, prim)) = op_path(&toks, i, &traits, &op_types)
            && !skip(&toks[i])
        {
            let n = if unary { 1 } else { 2 };
            if at(m + 1) == "(" {
                // The arguments' separating commas and the closing `)`.
                let open = m + 1;
                let mut commas = Vec::new();
                let mut depth = 0;
                let mut angle = 0;
                let mut j = open + 1;
                while j < toks.len() {
                    turbofish(j, &mut angle);
                    match at(j).as_str() {
                        "(" | "[" | "{" => depth += 1,
                        ")" if depth == 0 => break,
                        ")" | "]" | "}" => depth -= 1,
                        "," if depth == 0 && angle == 0 => commas.push(j),
                        _ => {}
                    }
                    j += 1;
                }
                // (A trailing comma.)
                if commas.last().is_some_and(|&c| c + 1 == j) {
                    commas.pop();
                }
                if j >= toks.len() || commas.len() + 1 != n || j == open + 1 {
                    i += 1;
                    continue;
                }
                // `u8::add(200, 100)`: the literal gets the type's suffix.
                let suffix = prim
                    .filter(|p| {
                        let lit = if at(open + 1) == "-" {
                            open + 2
                        } else {
                            open + 1
                        };
                        let kind = toks[lit].kind();
                        let float = matches!(p.as_str(), "f32" | "f64");
                        lit + 1 == commas.first().copied().unwrap_or(j)
                            && !PRIMS.iter().any(|q| at(lit).ends_with(q))
                            && !matches!(p.as_str(), "char" | "bool")
                            && ((kind == SyntaxKind::INT_NUMBER && !float)
                                || (kind == SyntaxKind::FLOAT_NUMBER && float))
                    })
                    .unwrap_or_default();
                let last = if at(j - 1) == "," { j - 2 } else { j - 1 };
                if unary {
                    edits.push((start(first), end(open), format!("({op}(")));
                    edits.push((end(last), end(j), "))".to_string()));
                } else {
                    let c = commas[0];
                    edits.push((start(first), end(open), "((".to_string()));
                    edits.push((end(c - 1), start(c + 1), format!("{suffix}) {op} (")));
                    edits.push((end(last), end(j), "))".to_string()));
                }
                i = j + 1;
                continue;
            }
            if !matches!(at(m + 1).as_str(), "::" | ":" | "!") {
                let ty = prim.map(|p| format!(": {p}")).unwrap_or_default();
                let closure = if n == 1 {
                    format!("(|__ufcs0{ty}| {op}__ufcs0)")
                } else {
                    format!("(|__ufcs0{ty}, __ufcs1| __ufcs0 {op} __ufcs1)")
                };
                edits.push((start(first), end(m), closure));
                i = m + 1;
                continue;
            }
        }
        // `Vec::from_iter(it)`, `HashMap::<K, V>::from_iter(it)`, `FromIterator::from_iter(it)`:
        // `(it).into_iter().collect::<Vec<_>>()`.
        // As a value (`.map(Vec::from_iter)`, `let f = Vec::from_iter;`): a closure doing that.
        if let Some((first, name, ty)) = from_iter_path(&toks, i)
            && !skip(&toks[i])
            && matches!(at(name + 1).as_str(), "," | ")" | ";")
        {
            // (`let g = Vec::<i32>::from_iter;`: a generic fn, since a closure's parameter would
            // have no type there.)
            let closure = match ty.as_deref().and_then(from_iter_item) {
                Some(item) if at(name + 1) == ";" => {
                    let t = ty.unwrap_or_default();
                    format!(
                        "{{ fn __from_iter{i}<I: IntoIterator<Item = {item}>>(it: I) -> {t} {{ it.into_iter().collect() }} __from_iter{i} }}"
                    )
                }
                // (`let g = Vec::from_iter;`: generic over the items too.)
                _ if at(name + 1) == ";"
                    && let Some(f) = ty.as_deref().and_then(|t| from_iter_generic_fn(t, i)) =>
                {
                    f
                }
                _ => {
                    let fish = ty.map(|t| format!("::<{t}>")).unwrap_or_default();
                    format!("(|__ufcs0| (__ufcs0).into_iter().collect{fish}())")
                }
            };
            edits.push((start(first), end(name), closure));
            i = name + 1;
            continue;
        }
        if let Some((first, name, ty)) = from_iter_path(&toks, i)
            && !skip(&toks[i])
            && at(name + 1) == "("
        {
            let open = name + 1;
            let mut j = open + 1;
            let mut depth = 0;
            while j < toks.len() {
                match at(j).as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" if depth == 0 => break,
                    ")" | "]" | "}" => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            if j < toks.len() && j > open + 1 {
                // (`Vec::from_iter(it,)`: not a tuple.)
                let close = if at(j - 1) == "," { start(j - 1) } else { start(j) };
                let fish = ty.map(|t| format!("::<{t}>")).unwrap_or_default();
                edits.push((start(first), end(open), "(".to_string()));
                edits.push((close, end(j), format!(").into_iter().collect{fish}()")));
                i = open + 1;
                continue;
            }
        }
        // `.map(Box::new)`, `.unwrap_or_else(Vec::new)`, `.map(Ordering::reverse)`: a closure.
        if let Some((first, m, kind)) = std_value_path(&toks, i, &own_types)
            && !skip(&toks[i])
        {
            match kind {
                StdValue::Ctor1 => {
                    edits.push((start(first), start(first), "(|__ufcs0| ".to_string()));
                    edits.push((end(m), end(m), "(__ufcs0))".to_string()));
                }
                StdValue::Ctor0 => {
                    edits.push((start(first), start(first), "(|| ".to_string()));
                    edits.push((end(m), end(m), "())".to_string()));
                }
                StdValue::Method(name) => {
                    edits.push((start(first), end(m), format!("(|__ufcs0| __ufcs0.{name}())")));
                }
                StdValue::Body(body) => edits.push((start(first), end(m), body)),
            }
            i = m + 1;
            continue;
        }
        // `.map(PathBuf::from)`, `.map(Id::from)`, `.map(f64::from)`: a closure calling it.
        if let Some((first, m)) = from_value_path(&toks, i)
            && !skip(&toks[i])
        {
            edits.push((start(first), start(first), "(|__ufcs0| ".to_string()));
            edits.push((end(m), end(m), "(__ufcs0))".to_string()));
            i = m + 1;
            continue;
        }
        // `T::clone(x)` with `T` a type parameter in scope: `Clone::clone(x)`, that is `(x).clone()`.
        // (Through a `let` of a `&T`, which an `x: &Bx<T>` reaches by `Deref`.)
        let clone_of = (at(i + 1) == "::"
            && at(i + 2) == "clone"
            && at(i + 3) == "("
            && toks[i].kind() == SyntaxKind::IDENT
            && (i == 0 || !matches!(at(i - 1).as_str(), "::" | "." | "<" | "as"))
            && type_param_in_scope(&toks[i]))
        .then(|| at(i));
        let clone_type = clone_of.is_none()
            && at(i + 1) == "::"
            && at(i + 2) == "clone"
            && at(i + 3) == "("
            && (i == 0 || !matches!(at(i - 1).as_str(), "::" | "." | "<" | "as"))
            && clone_types.contains(&at(i));
        let prim = if clone_of.is_some() || clone_type {
            "Clone".to_string()
        } else {
            at(i)
        };
        // `u64` `:` `:` `pow` (a `::` is one token in paths but two in token trees)
        let (sep_len, ok) = if at(i + 1) == "::" {
            (1, true)
        } else if at(i + 1) == ":" && at(i + 2) == ":" && end(i + 1) == start(i + 2) {
            (2, true)
        } else {
            (0, false)
        };
        let mut m = i + 1 + sep_len;
        let conv = CONV_TRAITS.contains(&prim.as_str());
        // (A trait of the file's own named `Borrow` isn't std's.)
        if conv && traits.contains(&prim) {
            i += 1;
            continue;
        }
        // `AsRef::<str>::as_ref`: past the trait's arguments to the method.
        if ok && conv && at(m) == "<" {
            let mut depth = 0usize;
            let mut g = m;
            while g < toks.len() {
                match at(g).as_str() {
                    "<" => depth += 1,
                    ">" => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    ">>" if depth >= 2 => {
                        depth -= 2;
                        if depth == 0 {
                            break;
                        }
                    }
                    ";" | "{" | "}" | "(" | ")" => break,
                    _ => {}
                }
                g += 1;
            }
            if depth == 0 && g < toks.len() {
                if at(g + 1) == "::" {
                    m = g + 2;
                } else if at(g + 1) == ":" && at(g + 2) == ":" {
                    m = g + 3;
                }
            }
            if m >= toks.len() {
                i += 1;
                continue;
            }
        }
        let prev = if i > 0 { at(i - 1) } else { String::new() };
        let other = OTHERS.contains(&prim.as_str());
        // `std::error::Error::source`, `std::vec::Vec::len`: from the path's start.
        let mut first_tok = i;
        if other {
            let seg = |k: usize| {
                toks[k].kind() == SyntaxKind::IDENT
                    && matches!(
                        at(k).as_str(),
                        "std"
                            | "core"
                            | "alloc"
                            | "error"
                            | "vec"
                            | "option"
                            | "convert"
                            | "clone"
                            | "string"
                            | "result"
                            | "ops"
                            | "borrow"
                            | "hash"
                    )
            };
            loop {
                // (`::` is one token in a path, two `:` in a macro's tokens.)
                if first_tok >= 2 && at(first_tok - 1) == "::" && seg(first_tok - 2) {
                    first_tok -= 2;
                } else if first_tok >= 3
                    && at(first_tok - 1) == ":"
                    && at(first_tok - 2) == ":"
                    && seg(first_tok - 3)
                {
                    first_tok -= 3;
                } else {
                    break;
                }
            }
        }
        // `.map(NonZeroUsize::get)`: the integer's `get` (a `NonZero*` is its integer here, or
        // the nonzero prelude's struct with its own `get`; the closure suits both).
        let nonzero = crate::stdgaps::nonzero_int(&prim).is_some() && at(m) == "get";
        let prev = if first_tok != i {
            if first_tok > 0 {
                at(first_tok - 1)
            } else {
                String::new()
            }
        } else {
            prev
        };
        if !ok
            || !(PRIMS.contains(&prim.as_str()) || other || nonzero)
            // (A trait of the file's own named `Hash` / `TryFrom` isn't std's.)
            || (matches!(prim.as_str(), "TryFrom" | "Hash") && traits.contains(&prim))
            || matches!(prev.as_str(), "::" | ":" | "." | "<" | "as")
            || toks[m].kind() != SyntaxKind::IDENT
            || skip(&toks[i])
        {
            i += 1;
            continue;
        }
        let method = at(m);
        // `usize::max_value()` / `i128::min_value()`: the constants.
        if PRIMS.contains(&prim.as_str())
            && matches!(method.as_str(), "max_value" | "min_value")
            && at(m + 1) == "("
            && at(m + 2) == ")"
        {
            let c = if method == "max_value" { "MAX" } else { "MIN" };
            edits.push((start(m), end(m + 2), c.to_string()));
            i = m + 3;
            continue;
        }
        let Some(n_args) = (if nonzero { Some(0) } else { arity(&prim, &method) }) else {
            i += 1;
            continue;
        };
        if at(m + 1) == "(" {
            // A call: find the first argument's extent.
            let open = m + 1;
            let mut j = open + 1;
            let mut depth = 0;
            let mut angle = 0;
            while j < toks.len() {
                turbofish(j, &mut angle);
                let t = at(j);
                match t.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" if depth > 0 => depth -= 1,
                    ")" if depth == 0 => break,
                    "," if depth == 0 && angle == 0 => break,
                    _ => {}
                }
                j += 1;
            }
            if j >= toks.len() || j == open + 1 {
                i += 1;
                continue;
            }
            // `str::len(&s)` → `(s).len()`
            let mut first = open + 1;
            let mut drop_to = None;
            // (`Borrow::borrow(&cell)` keeps its `&`: `(&cell).borrow()` is the blanket
            // `impl<T> Borrow<T> for T` where a `&RefCell<T>` is expected, see `Checker::method`.)
            let keep_ref = matches!((prim.as_str(), method.as_str()), ("Borrow", "borrow") | ("BorrowMut", "borrow_mut"));
            if !keep_ref && (at(first) == "&" || at(first) == "&&") {
                first += 1;
                if at(first) == "mut" {
                    first += 1;
                }
                drop_to = Some(start(first));
            }
            // `u64::pow(2, 40)`: the literal gets the type's suffix.
            let suffix = {
                let lit = if at(first) == "-" { first + 1 } else { first };
                let numeric = !matches!(prim.as_str(), "char" | "bool" | "str" | "String");
                let float = matches!(prim.as_str(), "f32" | "f64");
                let kind = toks.get(lit).map(|t| t.kind());
                let plain = |t: &str| !PRIMS.iter().any(|p| t.ends_with(p));
                if numeric
                    && lit + 1 == j
                    && plain(&at(lit))
                    && ((kind == Some(SyntaxKind::INT_NUMBER) && !float)
                        || (kind == Some(SyntaxKind::FLOAT_NUMBER) && float))
                {
                    prim.clone()
                } else {
                    String::new()
                }
            };
            // (Unfinished code: a `,` at the very end.)
            if at(j) == "," && j + 1 >= toks.len() {
                i += 1;
                continue;
            }
            let last = j - 1;
            // (`T::clone(x)` / `T::clone(&x)`: through the `let`, so `Deref` applies to an
            // `x: Bx<T>`.)
            if let Some(t) = &clone_of
                && at(j) == ")"
            {
                edits.push((
                    start(first_tok),
                    end(open),
                    format!("({{ let __ufcs_r: &{t} = "),
                ));
                edits.push((end(last), end(last), "; __ufcs_r }).clone(".to_string()));
                i = j;
                continue;
            }
            edits.push((start(first_tok), end(open), "(".to_string()));
            if let Some(to) = drop_to {
                edits.push((end(open), to, String::new()));
            }
            if at(j) == "," {
                // (up to the next argument, or the `)` after a trailing comma)
                edits.push((
                    end(last),
                    start(j + 1),
                    format!("{suffix}).{}(", emitted(&prim, &method)),
                ));
            } else {
                edits.push((
                    end(last),
                    end(last),
                    format!("{suffix}).{}(", emitted(&prim, &method)),
                ));
            }
            i = j;
            continue;
        }
        // A method named as a value: a closure over its arguments.
        if !matches!(at(m + 1).as_str(), "::" | ":" | "!") {
            let params: Vec<String> = (0..=n_args).map(|k| format!("__ufcs{k}")).collect();
            // The receiver's type, as rustc knows it from the path (`i32::abs` takes an `i32`).
            let typed =
                if matches!(prim.as_str(), "str" | "String") || other || method == "from_str" {
                    params.join(", ")
                } else {
                    let mut all = params.clone();
                    all[0] = format!("{}: {prim}", params[0]);
                    all.join(", ")
                };
            let closure = format!(
                "(|{typed}| {}.{}({}))",
                params[0],
                emitted(&prim, &method),
                params[1..].join(", ")
            );
            edits.push((start(first_tok), end(m), closure));
            i = m + 1;
            continue;
        }
        i += 1;
    }
    let changed = !edits.is_empty();
    edits.sort_by_key(|e| std::cmp::Reverse((e.0, e.1)));
    let mut last_start = usize::MAX;
    for (a, b, new) in edits {
        if b > last_start {
            continue;
        }
        text.replace_range(a..b, &new);
        map.replace(a, b, new.len());
        last_start = a;
    }
    changed
}

/// Whether `text` may have a qualified type path without a trait (`<u8>::MAX`).
pub fn has_type_anchors(text: &str) -> bool {
    text.contains(">::") || text.contains("> ::")
}

/// Qualified type paths without a trait, `<u8>::MAX`, `<Vec<u8>>::new()`, `<T>::f()` (also in
/// macro arguments and `macro_rules!` expansions, `<$t>::MAX`), written as plain paths: `u8::MAX`,
/// `Vec::<u8>::new()`. Types that aren't paths (`<[u8]>::len`, `<&str>::..`) stay. Whether
/// anything changed.
pub fn expand_type_anchors(text: &mut String, map: &mut OffsetMap) -> bool {
    let file = crate::macros::parse_tree(text);
    let clone_types = derived_clone_types(&file);
    let toks: Vec<SyntaxToken> = file
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| !t.kind().is_trivia())
        .collect();
    let at = |i: usize| {
        toks.get(i)
            .map(|t| t.text())
            .unwrap_or_default()
    };
    let start = |i: usize| usize::from(toks[i].text_range().start());
    let end = |i: usize| usize::from(toks[i].text_range().end());
    let in_rules = |t: &SyntaxToken| {
        t.parent_ancestors()
            .any(|a| matches!(a.kind(), SyntaxKind::MACRO_RULES | SyntaxKind::ATTR))
    };
    // `::` is one token in a path, two `:` in a macro's tokens.
    let colons =
        |i: usize| at(i) == "::" || (at(i) == ":" && at(i + 1) == ":" && end(i) == start(i + 1));
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        // `Bx::<T>::clone(x)` of a type with a derived `Clone`: `Clone::clone(x)`.
        if clone_types.iter().any(|t| t == at(i))
            && colons(i + 1)
            && !in_rules(&toks[i])
            && (i == 0 || !matches!(at(i - 1), "::" | ":" | "." | "<" | "as"))
        {
            let open = if at(i + 1) == "::" { i + 2 } else { i + 3 };
            if at(open) == "<" {
                let mut depth = 0usize;
                let mut g = open;
                while g < toks.len() {
                    match at(g) {
                        "<" => depth += 1,
                        ">" => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        ";" | "{" | "}" | "(" | ")" => break,
                        _ => {}
                    }
                    g += 1;
                }
                let kc = if at(g + 1) == "::" { g + 2 } else { g + 3 };
                if depth == 0 && at(g) == ">" && colons(g + 1) && at(kc) == "clone" && at(kc + 1) == "(" {
                    edits.push((start(i), end(g), "Clone".to_string()));
                    i = g + 1;
                    continue;
                }
            }
        }
        if at(i) != "<" || in_rules(&toks[i]) {
            i += 1;
            continue;
        }
        // Not generic arguments (`Vec<..>`, `f::<..>`) nor a comparison (`a < b`).
        if i > 0 {
            let p = &toks[i - 1];
            let prev = at(i - 1);
            let value_end = matches!(
                p.kind(),
                SyntaxKind::IDENT
                    | SyntaxKind::INT_NUMBER
                    | SyntaxKind::FLOAT_NUMBER
                    | SyntaxKind::STRING
                    | SyntaxKind::CHAR
                    | SyntaxKind::SELF_KW
                    | SyntaxKind::SELF_TYPE_KW
                    | SyntaxKind::SUPER_KW
                    | SyntaxKind::CRATE_KW
                    | SyntaxKind::LIFETIME_IDENT
                    | SyntaxKind::TRUE_KW
                    | SyntaxKind::FALSE_KW
            ) || matches!(
                prev,
                "::" | ":"
                    | ")"
                    | "]"
                    | ">"
                    | "?"
                    | "$"
                    | "impl"
                    | "fn"
                    | "for"
                    | "struct"
                    | "enum"
                    | "union"
                    | "type"
                    | "trait"
            );
            if value_end {
                i += 1;
                continue;
            }
        }
        // The matching `>`, with no `as` (`<T as Tr>::f` is another pass's) at the top level, but
        // for an associated const (`<P as Tr>::ZERO`, as `P::ZERO`).
        let mut depth = 0usize;
        let mut j = i + 1;
        let mut close = None;
        let mut nested_opens = Vec::new();
        let mut as_at = None;
        while j < toks.len() {
            let t = at(j);
            match t {
                "<" => {
                    if depth == 0 && !colons(j - 1) && !(at(j - 1) == ":" && colons(j - 2)) {
                        nested_opens.push(j);
                    }
                    depth += 1;
                }
                ">" if depth == 0 => {
                    close = Some(j);
                    break;
                }
                ">" => depth -= 1,
                "as" if depth == 0 && as_at.is_none() && j > i + 1 => as_at = Some(j),
                ">>" | "->" | "=>" | ";" | "{" | "}" | "=" | "as" | "<<" | "<=" | ">=" => break,
                _ => {}
            }
            j += 1;
        }
        let Some(c) = close else {
            i += 1;
            continue;
        };
        if let Some(a) = as_at {
            // (In a macro's tokens `::` is two `:`.)
            let kc = if at(c + 1) == "::" { c + 2 } else { c + 3 };
            // `<W as Clone>::clone(&w)`, `<W as Deref>::deref(&w)`: a std trait whose methods are
            // the receiver's (`expand` writes `Clone::clone(&w)` as `(w).clone()`), so the path
            // from the trait on.
            let tr = (a + 1..c).filter(|&k| toks[k].kind() == SyntaxKind::IDENT).last();
            if let Some(t) = tr
                && matches!(at(t), "Clone" | "ToString" | "Deref" | "DerefMut")
                && t + 1 == c
                && (a + 1..t).all(|k| matches!(at(k), "std" | "core" | "alloc" | "ops" | "clone" | "string" | "::" | ":"))
                && colons(c + 1)
                && toks.get(kc).is_some_and(|t| t.kind() == SyntaxKind::IDENT)
                && at(kc + 1) == "("
            {
                edits.push((start(i), end(a), String::new()));
                edits.push((start(c), end(c), String::new()));
                i = c + 1;
                continue;
            }
            // `<f64 as From<u8>>::from(x)` / `<u32 as TryFrom<i64>>::try_from(x)` of a primitive:
            // `f64::from(x)`, which picks the conversion by the argument as rustc does.
            let conv_tr = (a + 1..c).find(|&k| {
                toks[k].kind() == SyntaxKind::IDENT && !matches!(at(k), "std" | "core" | "convert")
            });
            if a == i + 2
                && PRIMS.contains(&at(i + 1))
                && let Some(t) = conv_tr
                && matches!(at(t), "From" | "TryFrom")
                && (a + 1..t).all(|k| matches!(at(k), "std" | "core" | "convert" | "::" | ":"))
                && (t + 1 == c || at(t + 1) == "<")
                && colons(c + 1)
                && matches!(at(kc), "from" | "try_from")
            {
                edits.push((start(i), end(i), String::new()));
                edits.push((end(i + 1), end(c), String::new()));
                i = c + 1;
                continue;
            }
            // `<Name as AsRef<str>>::as_ref(&n)`, `<W as Borrow<str>>::borrow(&w)`: as
            // `AsRef::as_ref(&n)` (the trait's argument dropped, as `expand` does).
            let tr = (a + 1..c).find(|&k| {
                toks[k].kind() == SyntaxKind::IDENT
                    && !matches!(at(k), "std" | "core" | "alloc" | "convert" | "borrow")
            });
            if let Some(t) = tr
                && CONV_TRAITS.contains(&at(t))
                && (a + 1..t).all(|k| matches!(at(k), "std" | "core" | "alloc" | "convert" | "borrow" | "::" | ":"))
                && (t + 1 == c || at(t + 1) == "<")
                && colons(c + 1)
                && toks.get(kc).is_some_and(|t| t.kind() == SyntaxKind::IDENT)
                && at(kc + 1) == "("
            {
                edits.push((start(i), end(a), String::new()));
                edits.push((end(t), end(c), String::new()));
                i = c + 1;
                continue;
            }
            let konst = at(kc);
            let const_like = colons(c + 1)
                && toks.get(kc).is_some_and(|t| t.kind() == SyntaxKind::IDENT)
                && konst.chars().any(|ch| ch.is_ascii_uppercase())
                && konst.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
                && !matches!(at(kc + 1), "(" | "::" | "!" | ":");
            // (`<Self as Tr>::ID` too: the trait's const, as `Self::ID` reads it.)
            let path_like = (toks[i + 1].kind() == SyntaxKind::IDENT
                || (at(i + 1) == "Self" && a == i + 2))
                && !(i + 1..a).any(|k| matches!(at(k), "!" | "(" | "[" | "&"));
            if !const_like || !path_like {
                i += 1;
                continue;
            }
            edits.push((start(i), end(i), String::new()));
            for o in nested_opens.into_iter().filter(|&o| o < a) {
                edits.push((start(o), start(o), "::".to_string()));
            }
            edits.push((end(a - 1), end(c), String::new()));
            i = c + 1;
            continue;
        }
        // `<Bx<P>>::clone(&b)` of a type with a derived `Clone`: `Clone::clone(&b)`, which
        // `expand` writes as `(b).clone()`.
        let kc = if at(c + 1) == "::" { c + 2 } else { c + 3 };
        if clone_types.iter().any(|t| t == at(i + 1))
            && colons(c + 1)
            && at(kc) == "clone"
            && at(kc + 1) == "("
        {
            edits.push((start(i), end(c), "Clone".to_string()));
            i = c + 1;
            continue;
        }
        let first = at(i + 1);
        // `<(Comma)>::default()` (what `<Token![,]>` expands to): one parenthesized path, not a
        // tuple, is that path.
        if first == "("
            && c > i + 3
            && at(c - 1) == ")"
            && toks[i + 2].kind() == SyntaxKind::IDENT
            && colons(c + 1)
            && !(i + 2..c - 1).any(|k| matches!(at(k), "," | "(" | ")"))
        {
            edits.push((start(i), end(i + 1), String::new()));
            for o in nested_opens {
                edits.push((start(o), start(o), "::".to_string()));
            }
            edits.push((start(c - 1), end(c), String::new()));
            i = c + 1;
            continue;
        }
        // (Not a macro's type: `<Token![,]>::default()` stays as it is.)
        let path_like = c > i + 1
            && !(i + 1..c).any(|k| at(k) == "!")
            && (toks[i + 1].kind() == SyntaxKind::IDENT
                || matches!(first, "Self" | "crate" | "self" | "super" | "$")
                || first == "::");
        if !path_like || !colons(c + 1) {
            i += 1;
            continue;
        }
        edits.push((start(i), end(i), String::new()));
        for o in nested_opens {
            edits.push((start(o), start(o), "::".to_string()));
        }
        edits.push((start(c), end(c), String::new()));
        i = c + 1;
    }
    let changed = !edits.is_empty();
    edits.sort_by_key(|e| std::cmp::Reverse((e.0, e.1)));
    for (a, b, new) in edits {
        text.replace_range(a..b, &new);
        map.replace(a, b, new.len());
    }
    changed
}

/// Whether `tok` names a generic type parameter of a fn, impl or trait around it.
fn type_param_in_scope(tok: &SyntaxToken) -> bool {
    use ra_ap_syntax::ast::HasGenericParams;
    let name = tok.text();
    tok.parent_ancestors().any(|a| {
        let list = if let Some(f) = ast::Fn::cast(a.clone()) {
            f.generic_param_list()
        } else if let Some(i) = ast::Impl::cast(a.clone()) {
            i.generic_param_list()
        } else if let Some(t) = ast::Trait::cast(a) {
            t.generic_param_list()
        } else {
            None
        };
        list.is_some_and(|l| {
            l.type_or_const_params().any(|p| match p {
                ast::TypeOrConstParam::Type(tp) => tp.name().is_some_and(|n| n.text() == name),
                ast::TypeOrConstParam::Const(_) => false,
            })
        })
    })
}

/// `Option::Some` / `Result::Err` at `toks[i]`, with an optional `std::option::` / `core::result::`
/// prefix before it and a turbofish after the type (`Result::<A, B>::Ok`): the index of the
/// path's first token and of the variant's, and the turbofish's `<` and `>` tokens when there is one.
fn variant_path(toks: &[SyntaxToken], i: usize) -> Option<(usize, usize, Option<(usize, usize)>)> {
    let at = |k: usize| toks.get(k).map(|t| t.text().to_string()).unwrap_or_default();
    let ident = |k: usize| toks.get(k).is_some_and(|t| t.kind() == SyntaxKind::IDENT);
    // (`::` is one token in a path, two `:` in a macro's tokens.)
    let sep = |k: usize| -> Option<usize> {
        if at(k) == "::" {
            Some(k + 1)
        } else if at(k) == ":" && at(k + 1) == ":" {
            Some(k + 2)
        } else {
            None
        }
    };
    let sep_before = |k: usize| -> Option<usize> {
        if k >= 1 && at(k - 1) == "::" {
            Some(k - 1)
        } else if k >= 2 && at(k - 1) == ":" && at(k - 2) == ":" {
            Some(k - 2)
        } else {
            None
        }
    };
    let ty = at(i);
    let (module, variants): (&str, &[&str]) = match ty.as_str() {
        "Option" => ("option", &["Some", "None"]),
        "Result" => ("result", &["Ok", "Err"]),
        _ => return None,
    };
    if !ident(i) {
        return None;
    }
    let mut k = sep(i + 1)?;
    let mut generics = None;
    if at(k) == "<" {
        let lt = k;
        // (`>>` closes two levels in a token tree.)
        let mut depth = 0i32;
        loop {
            let t = at(k);
            if t.is_empty() {
                return None;
            }
            depth += t.chars().filter(|c| *c == '<').count() as i32;
            depth -= t.chars().filter(|c| *c == '>').count() as i32;
            k += 1;
            if depth <= 0 {
                break;
            }
        }
        generics = Some((lt, k - 1));
        k = sep(k)?;
    }
    if !ident(k) || !variants.contains(&at(k).as_str()) {
        return None;
    }
    // `std::option::` before the type.
    let mut first = i;
    if let Some(s) = sep_before(first)
        && s >= 1
        && at(s - 1) == module
        && ident(s - 1)
    {
        first = s - 1;
        if let Some(s) = sep_before(first)
            && s >= 1
            && matches!(at(s - 1).as_str(), "std" | "core" | "alloc")
        {
            first = s - 1;
        }
    }
    // (`m::Option::Some`, `x.Option`: another `Option`.)
    if sep_before(first).is_some()
        || (first >= 1 && matches!(at(first - 1).as_str(), "." | "<" | "as"))
    {
        return None;
    }
    Some((first, k, generics))
}

/// The std collections `X::from_iter(..)` builds, with how many type parameters each has.
const FROM_ITER_TYPES: &[(&str, usize)] = &[
    ("Vec", 1),
    ("VecDeque", 1),
    ("LinkedList", 1),
    ("BinaryHeap", 1),
    ("HashSet", 1),
    ("BTreeSet", 1),
    ("HashMap", 2),
    ("BTreeMap", 2),
    ("String", 0),
    ("FromIterator", 0),
];

/// `Vec::from_iter`, `std::collections::HashMap::<K, V>::from_iter` or
/// `FromIterator::from_iter` at `toks[i]`: the index of the path's first token and of `from_iter`,
/// and the type to collect into (`Vec<_>`, `HashMap<K, V>`; none for `FromIterator`). Not a
/// type of the file's own (`toks` has its `struct` / `enum` names).
fn from_iter_path(toks: &[SyntaxToken], i: usize) -> Option<(usize, usize, Option<String>)> {
    let at = |k: usize| toks.get(k).map(|t| t.text().to_string()).unwrap_or_default();
    // A `::` at `toks[k]` (one token in a path, two `:` in a macro's tokens): its length.
    let sep = |k: usize| {
        if at(k) == "::" {
            Some(1)
        } else if at(k) == ":" && at(k + 1) == ":" {
            Some(2)
        } else {
            None
        }
    };
    let name = at(i);
    let &(_, n_params) = FROM_ITER_TYPES.iter().find(|(t, _)| *t == name)?;
    // `std::collections::` / `std::iter::` before it.
    let mut first = i;
    loop {
        let back = if first >= 2 && at(first - 1) == "::" {
            2
        } else if first >= 3 && at(first - 1) == ":" && at(first - 2) == ":" {
            3
        } else {
            break;
        };
        let seg = at(first - back);
        let std_seg = matches!(
            seg.as_str(),
            "std" | "core" | "alloc" | "collections" | "vec" | "string" | "iter" | "hash_map"
                | "hash_set" | "btree_map" | "btree_set" | "vec_deque" | "linked_list"
                | "binary_heap"
        );
        if !std_seg {
            break;
        }
        first -= back;
    }
    if first > 0 && matches!(at(first - 1).as_str(), "::" | ":" | "." | "<" | "as") {
        return None;
    }
    let mut k = i + 1 + sep(i + 1)?;
    // A turbofish: `Vec::<u8>::from_iter`.
    let mut ty = (name != "FromIterator").then(|| match n_params {
        0 => name.clone(),
        n => format!("{name}<{}>", vec!["_"; n].join(", ")),
    });
    if at(k) == "<" {
        let open = k;
        let mut angle = 0;
        while k < toks.len() {
            match at(k).as_str() {
                "<" => angle += 1,
                ">" => angle -= 1,
                ">>" => angle -= 2,
                _ => {}
            }
            k += 1;
            if angle <= 0 {
                break;
            }
        }
        if angle != 0 {
            return None;
        }
        let inner: Vec<String> = (open + 1..k - 1).map(at).collect();
        // (`Vec::<Vec<u8>>::from_iter`: the `>>` closes both.)
        let mut inner = inner.join(" ");
        if at(k - 1) == ">>" {
            inner.push('>');
        }
        ty = Some(format!("{name}<{inner}>"));
        k += sep(k)?;
    }
    if at(k) != "from_iter" {
        return None;
    }
    // (Not the file's own type of that name. Checked last: it reads the whole file.)
    if toks.iter().zip(toks.iter().skip(1)).any(|(kw, n)| {
        matches!(kw.kind(), SyntaxKind::STRUCT_KW | SyntaxKind::ENUM_KW | SyntaxKind::TRAIT_KW)
            && n.text() == name
    }) {
        return None;
    }
    Some((first, k, ty))
}

/// `let g = Vec::from_iter;` with no type argument written (`ty` is `Vec<_>`): a generic fn over
/// the items, with the bounds the collection's `FromIterator` impl has. (Not `HashMap` /
/// `HashSet`: their hasher would be unknown, rustc's E0283.)
fn from_iter_generic_fn(ty: &str, i: usize) -> Option<String> {
    let (name, args) = ty.split_once('<')?;
    if args.split(',').any(|a| a.trim().trim_end_matches('>') != "_") {
        return None;
    }
    let collect = "{ it.into_iter().collect() }";
    let (params, ret, bound) = match name {
        "Vec" => ("I: IntoIterator", "Vec<I::Item>".to_string(), ""),
        "VecDeque" | "LinkedList" => ("I: IntoIterator", format!("std::collections::{name}<I::Item>"), ""),
        "BTreeSet" | "BinaryHeap" => (
            "I: IntoIterator",
            format!("std::collections::{name}<I::Item>"),
            " where I::Item: Ord",
        ),
        "BTreeMap" => (
            "K: Ord, V, I: IntoIterator<Item = (K, V)>",
            "std::collections::BTreeMap<K, V>".to_string(),
            "",
        ),
        _ => return None,
    };
    Some(format!(
        "{{ fn __from_iter{i}<{params}>(it: I) -> {ret}{bound} {collect} __from_iter{i} }}"
    ))
}

/// The item type a std collection `ty` (`Vec<i32>`, `HashMap<u8, String>`) is collected from,
/// when every type argument is written.
fn from_iter_item(ty: &str) -> Option<String> {
    let (name, rest) = ty.split_once('<').unwrap_or((ty, ">"));
    let inner = rest.trim().strip_suffix('>')?;
    if ty.contains('_') {
        return None;
    }
    let mut args = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (k, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                args.push(inner[start..k].trim());
                start = k + 1;
            }
            _ => {}
        }
    }
    args.push(inner[start..].trim());
    Some(match (name.trim(), args.as_slice()) {
        ("String", _) => "char".to_string(),
        ("HashMap" | "BTreeMap", [k, v, ..]) => format!("({k}, {v})"),
        (_, [e, ..]) if !e.is_empty() => e.to_string(),
        _ => return None,
    })
}

/// What a std constructor or method named as a value is written as (see `std_value_path`).
enum StdValue {
    /// `Box::new`: `(|x| Box::new(x))`.
    Ctor1,
    /// `String::new`, `Default::default`: `(|| String::new())`.
    Ctor0,
    /// `Ordering::reverse`, `Rc::clone`: `(|x| x.reverse())`.
    Method(String),
    /// A closure written out.
    Body(String),
}

/// A std constructor or method named as an argument (`.map(Box::new)`,
/// `.unwrap_or_else(Vec::new)`, `.map(Ordering::reverse)`, `.map(Rc::clone)`), with any `std::..`
/// path before it: its first token, its last, and what it's written as. Not a type the file
/// defines (`own`).
fn std_value_path(toks: &[SyntaxToken], i: usize, own: &[String]) -> Option<(usize, usize, StdValue)> {
    let at = |k: usize| toks.get(k).map(|t| t.text().to_string()).unwrap_or_default();
    let sep = |k: usize| {
        if at(k) == "::" {
            Some(1)
        } else if at(k) == ":" && at(k + 1) == ":" {
            Some(2)
        } else {
            None
        }
    };
    if toks[i].kind() != SyntaxKind::IDENT {
        return None;
    }
    let name = at(i);
    let m = i + 1 + sep(i + 1)?;
    if toks.get(m).map(|t| t.kind()) != Some(SyntaxKind::IDENT)
        || !matches!(at(m + 1).as_str(), ")" | ",")
        || own.contains(&name)
    {
        return None;
    }
    let method = at(m);
    const COLLS: &[&str] = &[
        "String", "Vec", "VecDeque", "BTreeMap", "BTreeSet", "HashMap", "HashSet", "BinaryHeap",
    ];
    let kind = match (name.as_str(), method.as_str()) {
        ("Box" | "Rc" | "Arc" | "Cell" | "RefCell" | "Mutex" | "RwLock" | "Reverse" | "Wrapping", "new") => {
            StdValue::Ctor1
        }
        (c, "new" | "default") if COLLS.contains(&c) => StdValue::Ctor0,
        ("Default", "default") => StdValue::Ctor0,
        (
            "Ordering",
            "reverse" | "is_eq" | "is_ne" | "is_lt" | "is_gt" | "is_le" | "is_ge",
        )
        | ("Rc" | "Arc", "clone" | "as_ref") => StdValue::Method(method),
        // (A `Box` is its value here, so `x.as_ref()` would be the value's own `as_ref`.)
        ("Box", "as_ref") => StdValue::Body("(|__ufcs0| &**__ufcs0)".into()),
        ("Box", "as_mut") => StdValue::Body("(|__ufcs0| &mut **__ufcs0)".into()),
        _ => return None,
    };
    // `std::rc::` before it.
    let mut first = i;
    loop {
        let back = if first >= 2 && at(first - 1) == "::" {
            2
        } else if first >= 3 && at(first - 1) == ":" && at(first - 2) == ":" {
            3
        } else {
            break;
        };
        if toks[first - back].kind() != SyntaxKind::IDENT {
            break;
        }
        first -= back;
    }
    // An argument: after `(` or `,`.
    (first > 0 && matches!(at(first - 1).as_str(), "(" | ",")).then_some((first, m, kind))
}

/// `Type::from` named as a value at `toks[i]` (an argument: `.map(PathBuf::from)`,
/// `std::path::PathBuf::from`, `f64::from`): the index of the path's first token and of `from`.
/// `From::from` and `String::from` are taken elsewhere.
fn from_value_path(toks: &[SyntaxToken], i: usize) -> Option<(usize, usize)> {
    let at = |k: usize| toks.get(k).map(|t| t.text().to_string()).unwrap_or_default();
    let sep = |k: usize| {
        if at(k) == "::" {
            Some(1)
        } else if at(k) == ":" && at(k + 1) == ":" {
            Some(2)
        } else {
            None
        }
    };
    let name = at(i);
    let type_like = name.starts_with(|c: char| c.is_ascii_uppercase())
        || PRIMS.contains(&name.as_str());
    let taken = matches!(name.as_str(), "From" | "String");
    // (`.map(Self::from)` in an impl too.)
    let kind = toks[i].kind();
    if !matches!(kind, SyntaxKind::IDENT | SyntaxKind::SELF_TYPE_KW) || !type_like || taken {
        return None;
    }
    let m = i + 1 + sep(i + 1)?;
    if at(m) != "from" || !matches!(at(m + 1).as_str(), ")" | ",") {
        return None;
    }
    // `std::path::` before it.
    let mut first = i;
    loop {
        let back = if first >= 2 && at(first - 1) == "::" {
            2
        } else if first >= 3 && at(first - 1) == ":" && at(first - 2) == ":" {
            3
        } else {
            break;
        };
        if toks[first - back].kind() != SyntaxKind::IDENT {
            break;
        }
        first -= back;
    }
    // An argument: after `(` or `,`.
    (first > 0 && matches!(at(first - 1).as_str(), "(" | ",")).then_some((first, m))
}
