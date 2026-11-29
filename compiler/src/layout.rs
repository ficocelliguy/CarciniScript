//! Memory layouts as rustc gives them on a 64-bit target, for `size_of` / `align_of` /
//! `needs_drop`: worked out from the written types (a JS value has no layout of its own). The
//! number kinds, `bool`, `char`, references, raw pointers, boxes, `Vec` / `String`, arrays,
//! tuples, `Option` / `Result`, and the file's structs and enums (`repr(C)`, `packed`,
//! `align(N)`, `transparent`, `repr(u8)`; generic ones by their arguments). Default-repr types
//! use rustc's current field ordering and niche filling (an `Option<&T>` is one pointer).

use std::collections::HashMap;

use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasGenericArgs, HasGenericParams, HasName},
};

/// A type's size and alignment in bytes, and how many invalid bit patterns it has for an
/// enclosing enum to use as its tag (its largest niche: 254 for `bool`, 1 for a reference).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub size: u64,
    pub align: u64,
    pub niche: u128,
    /// The size of the field that holds the niche (an enum keeps its other variants' data
    /// clear of it).
    pub niche_size: u64,
}

pub const fn plain(size: u64, align: u64) -> Layout {
    Layout {
        size,
        align,
        niche: 0,
        niche_size: 0,
    }
}

pub const POINTER: Layout = Layout {
    size: 8,
    align: 8,
    niche: 1,
    niche_size: 8,
};
pub const FAT_POINTER: Layout = Layout {
    size: 16,
    align: 8,
    niche: 1,
    niche_size: 8,
};
/// `Vec<T>` and `String`: pointer, capacity (whose top bit is never set), length.
pub const VEC: Layout = Layout {
    size: 24,
    align: 8,
    niche: 1 << 63,
    niche_size: 8,
};

fn round_up(n: u64, align: u64) -> u64 {
    n.div_ceil(align.max(1)) * align.max(1)
}

/// The type arguments of the struct or enum whose fields are being laid out.
type Subst = HashMap<String, Layout>;

/// The layout of a written type, in the file `root`.
pub fn type_layout(t: &ast::Type, root: &SyntaxNode) -> Option<Layout> {
    layout_in(t, root, &Subst::new(), 0)
}

/// The field a `#[repr(transparent)]` struct `name` of the file wraps (the one field that isn't a
/// `PhantomData`): a pointer to the struct may be cast to a pointer to that field, and back.
/// Tuple structs' field is `0`.
pub fn is_transparent_wrapper(name: &str, root: &SyntaxNode) -> Option<String> {
    let s = root
        .descendants()
        .filter_map(ast::Struct::cast)
        .find(|s| s.name().is_some_and(|n| n.text() == name))?;
    if !repr_of(&s).transparent {
        return None;
    }
    let phantom = |t: Option<ast::Type>| t.is_some_and(|t| t.syntax().text().to_string().contains("PhantomData"));
    let mut found = None;
    match s.field_list()? {
        ast::FieldList::RecordFieldList(l) => {
            for f in l.fields() {
                if !phantom(f.ty()) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(f.name()?.text().to_string());
                }
            }
        }
        ast::FieldList::TupleFieldList(l) => {
            for (i, f) in l.fields().enumerate() {
                if !phantom(f.ty()) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(i.to_string());
                }
            }
        }
    }
    found
}

/// The layout of the file's struct or enum `name` (not generic).
pub fn named_layout(name: &str, root: &SyntaxNode) -> Option<Layout> {
    adt_layout(name, &[], root, 0)
}

/// The layout of a primitive by name.
fn primitive(name: &str) -> Option<Layout> {
    Some(match name {
        "u8" | "i8" => plain(1, 1),
        "bool" => Layout {
            size: 1,
            align: 1,
            niche: 254,
            niche_size: 1,
        },
        "u16" | "i16" => plain(2, 2),
        "u32" | "i32" | "f32" => plain(4, 4),
        "char" => Layout {
            size: 4,
            align: 4,
            niche: (1u128 << 32) - 0x11_0000,
            niche_size: 4,
        },
        "u64" | "i64" | "f64" | "usize" | "isize" => plain(8, 8),
        "u128" | "i128" => plain(16, 16),
        _ => return None,
    })
}

/// A pointer to `t`: two words to a slice, `str` or `dyn Trait`, one otherwise.
fn pointer_to(t: Option<ast::Type>) -> Layout {
    match t {
        Some(ast::Type::SliceType(_) | ast::Type::DynTraitType(_)) => FAT_POINTER,
        Some(ast::Type::PathType(p)) if p.syntax().text() == "str" => FAT_POINTER,
        Some(ast::Type::ParenType(p)) => pointer_to(p.ty()),
        _ => POINTER,
    }
}

fn type_args(seg: &ast::PathSegment) -> Vec<ast::Type> {
    seg.generic_arg_list()
        .map(|g| {
            g.generic_args()
                .filter_map(|a| match a {
                    ast::GenericArg::TypeArg(t) => t.ty(),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn layout_in(t: &ast::Type, root: &SyntaxNode, subst: &Subst, depth: usize) -> Option<Layout> {
    if depth > 16 {
        return None;
    }
    let d = depth + 1;
    match t {
        ast::Type::ParenType(p) => layout_in(&p.ty()?, root, subst, d),
        ast::Type::RefType(r) => Some(pointer_to(r.ty())),
        ast::Type::PtrType(p) => Some(Layout {
            niche: 0,
            ..pointer_to(p.ty())
        }),
        ast::Type::FnPtrType(_) => Some(POINTER),
        ast::Type::NeverType(_) => Some(plain(0, 1)),
        ast::Type::TupleType(tt) => {
            let fields = tt
                .fields()
                .map(|f| layout_in(&f, root, subst, d))
                .collect::<Option<Vec<_>>>()?;
            Some(reordered(&fields))
        }
        ast::Type::ArrayType(a) => {
            let n = crate::typeck::array_type_len(t)? as u64;
            let e = layout_in(&a.ty()?, root, subst, d)?;
            Some(Layout {
                size: n * e.size,
                align: e.align,
                niche: if n > 0 { e.niche } else { 0 },
                niche_size: e.niche_size,
            })
        }
        ast::Type::PathType(p) => {
            let seg = p.path()?.segment()?;
            let name = seg.name_ref()?.text().to_string();
            let args = type_args(&seg);
            if args.is_empty()
                && let Some(l) = subst.get(&name)
            {
                return Some(*l);
            }
            let arg = |i: usize| layout_in(args.get(i)?, root, subst, d);
            // The file's own types first (a `struct Vec` of its own is that).
            let arg_layouts = || {
                args.iter()
                    .map(|a| layout_in(a, root, subst, d))
                    .collect::<Option<Vec<_>>>()
            };
            if let Some(l) = primitive(&name) {
                return Some(l);
            }
            if declared(&name, root) {
                return adt_layout(&name, &arg_layouts()?, root, d);
            }
            if let Some(alias) = alias_of(&name, root) {
                return layout_in(&alias, root, subst, d);
            }
            match name.as_str() {
                "Box" | "Rc" | "Arc" | "NonNull" => Some(pointer_to(args.first().cloned())),
                "Vec" | "String" => Some(VEC),
                "PhantomData" | "PhantomPinned" => Some(plain(0, 1)),
                "Wrapping" | "Saturating" | "ManuallyDrop" | "Reverse" => arg(0),
                "Cell" | "UnsafeCell" | "MaybeUninit" => Some(Layout {
                    niche: 0,
                    ..arg(0)?
                }),
                // A borrow flag and the value.
                "RefCell" => {
                    let v = arg(0)?;
                    Some(reordered(&[plain(8, 8), Layout { niche: 0, ..v }]))
                }
                "Option" => Some(enum_of(&[vec![], vec![arg(0)?]], None)),
                "Result" => Some(enum_of(&[vec![arg(0)?], vec![arg(1)?]], None)),
                n if n.starts_with("NonZero") => {
                    let int = match n.strip_prefix("NonZero")? {
                        "" => args.first()?.syntax().text().to_string(),
                        rest => rest.to_ascii_lowercase(),
                    };
                    let l = primitive(&int)?;
                    Some(Layout {
                        niche: 1,
                        niche_size: l.size,
                        ..l
                    })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn declared(name: &str, root: &SyntaxNode) -> bool {
    root.descendants().any(|n| {
        ast::Struct::cast(n.clone()).is_some_and(|s| s.name().is_some_and(|x| x.text() == name))
            || ast::Enum::cast(n).is_some_and(|e| e.name().is_some_and(|x| x.text() == name))
    })
}

fn alias_of(name: &str, root: &SyntaxNode) -> Option<ast::Type> {
    root.descendants()
        .filter_map(ast::TypeAlias::cast)
        .find(|a| a.name().is_some_and(|n| n.text() == name) && a.generic_param_list().is_none())?
        .ty()
}

/// Fields laid out as rustc does for a default-repr struct or tuple: largest alignment first,
/// so there's no padding between them (every size is a multiple of its alignment), then
/// rounded up to the largest.
pub fn reordered(fields: &[Layout]) -> Layout {
    let align = fields.iter().map(|l| l.align).max().unwrap_or(1);
    let size: u64 = fields.iter().map(|l| l.size).sum();
    Layout {
        size: round_up(size, align),
        align,
        ..largest_niche(fields)
    }
}

/// The niche of the field with the most room (rustc puts it at the start or end).
fn largest_niche(fields: &[Layout]) -> Layout {
    let best = fields.iter().max_by_key(|l| l.niche);
    Layout {
        niche: best.map_or(0, |l| l.niche),
        niche_size: best.map_or(0, |l| l.niche_size),
        ..plain(0, 1)
    }
}

/// Fields in declaration order with padding (`repr(C)`); `pack`: `repr(packed(N))`.
fn sequential(fields: &[Layout], pack: Option<u64>) -> Layout {
    let mut off = 0;
    let mut align = 1;
    for f in fields {
        let a = pack.map_or(f.align, |p| f.align.min(p));
        off = round_up(off, a) + f.size;
        align = align.max(a);
    }
    Layout {
        size: round_up(off, align),
        align,
        ..largest_niche(fields)
    }
}

/// What a `#[repr(..)]` asks for.
#[derive(Default)]
struct Repr {
    c: bool,
    transparent: bool,
    packed: Option<u64>,
    align: Option<u64>,
    int: Option<Layout>,
}

fn repr_of(item: &impl HasAttrs) -> Repr {
    let mut r = Repr::default();
    for a in item.attrs() {
        let text: String = a
            .syntax()
            .text()
            .to_string()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let Some(inner) = text.strip_prefix("#[repr(").and_then(|t| t.strip_suffix(")]")) else {
            continue;
        };
        for part in inner.split(',') {
            let num = |p: &str| p.trim_end_matches(')').parse::<u64>().ok();
            match part {
                "C" => r.c = true,
                "transparent" => r.transparent = true,
                "packed" => r.packed = Some(1),
                p if p.starts_with("packed(") => r.packed = num(&p[7..]),
                p if p.starts_with("align(") => r.align = num(&p[6..]),
                p => {
                    if let Some(l) = primitive(p).filter(|_| p != "bool" && p != "char") {
                        r.int = Some(l);
                    }
                }
            }
        }
    }
    r
}

fn field_types(list: Option<ast::FieldList>) -> Vec<Option<ast::Type>> {
    match list {
        Some(ast::FieldList::RecordFieldList(l)) => l.fields().map(|f| f.ty()).collect(),
        Some(ast::FieldList::TupleFieldList(l)) => l.fields().map(|f| f.ty()).collect(),
        None => Vec::new(),
    }
}

fn params_of(g: Option<ast::GenericParamList>) -> Vec<String> {
    g.map(|l| {
        l.type_or_const_params()
            .filter_map(|p| match p {
                ast::TypeOrConstParam::Type(tp) => tp.name().map(|n| n.text().to_string()),
                _ => None,
            })
            .collect()
    })
    .unwrap_or_default()
}

/// The layout of the file's struct or enum `name` with these type arguments' layouts.
fn adt_layout(name: &str, args: &[Layout], root: &SyntaxNode, depth: usize) -> Option<Layout> {
    if depth > 16 {
        return None;
    }
    if let Some(s) = root
        .descendants()
        .filter_map(ast::Struct::cast)
        .find(|s| s.name().is_some_and(|n| n.text() == name))
    {
        let params = params_of(s.generic_param_list());
        if params.len() != args.len() {
            return None;
        }
        let subst: Subst = params.into_iter().zip(args.iter().copied()).collect();
        let fields = field_types(s.field_list())
            .into_iter()
            .map(|t| layout_in(&t?, root, &subst, depth + 1))
            .collect::<Option<Vec<_>>>()?;
        let repr = repr_of(&s);
        let mut l = if repr.c || repr.packed.is_some() {
            sequential(&fields, repr.packed)
        } else {
            reordered(&fields)
        };
        if let Some(a) = repr.align {
            l.align = l.align.max(a);
            l.size = round_up(l.size, l.align);
        }
        return Some(l);
    }
    let e = root
        .descendants()
        .filter_map(ast::Enum::cast)
        .find(|e| e.name().is_some_and(|n| n.text() == name))?;
    let params = params_of(e.generic_param_list());
    if params.len() != args.len() {
        return None;
    }
    let subst: Subst = params.into_iter().zip(args.iter().copied()).collect();
    let variants = e
        .variant_list()?
        .variants()
        .map(|v| {
            field_types(v.field_list())
                .into_iter()
                .map(|t| layout_in(&t?, root, &subst, depth + 1))
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    let repr = repr_of(&e);
    // (Explicit discriminants: the range they need.)
    let discrs: Vec<i128> = e
        .variant_list()?
        .variants()
        .filter_map(|v| v.const_arg().and_then(|c| c.expr()))
        .filter_map(|x| int_literal(&x))
        .collect();
    let tag = repr.int.or_else(|| {
        (!discrs.is_empty()).then(|| {
            let (lo, hi) = (
                discrs.iter().copied().min().unwrap_or(0).min(0),
                discrs
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or(0)
                    .max(variants.len() as i128 - 1),
            );
            let fits = |bits: u32| {
                if lo < 0 {
                    lo >= -(1i128 << (bits - 1)) && hi < (1i128 << (bits - 1))
                } else {
                    hi < (1i128 << bits)
                }
            };
            let size = [1u64, 2, 4, 8].into_iter().find(|b| fits(*b as u32 * 8)).unwrap_or(8);
            plain(size, size)
        })
    });
    Some(enum_of(&variants, tag))
}

/// An enum of these variants (their fields' layouts), as rustc lays it out: a fieldless one is
/// its discriminant; otherwise the smaller of a tagged layout (`tag`: from a `repr(u8)` or
/// explicit discriminants; each variant's fields after the tag in increasing alignment) and,
/// without a `repr`, a niche-filling one (the largest variant's niche holds the other variants'
/// tags, and their data fits beside the niche field).
fn enum_of(variants: &[Vec<Layout>], tag: Option<Layout>) -> Layout {
    let n = variants.len() as u128;
    if n == 0 {
        return plain(0, 1);
    }
    let zst = |fs: &Vec<Layout>| fs.iter().all(|f| f.size == 0);
    let repr = tag.is_some();
    if !repr && n == 1 {
        return reordered(&variants[0]);
    }
    let tag = tag.unwrap_or(if n <= 256 { plain(1, 1) } else { plain(2, 2) });
    let tag_niche = (1u128 << (tag.size * 8)).saturating_sub(n);
    let align = variants
        .iter()
        .flatten()
        .map(|f| f.align)
        .fold(tag.align, u64::max);
    if variants.iter().all(zst) {
        return Layout {
            size: round_up(tag.size, align),
            align,
            niche: tag_niche,
            niche_size: tag.size,
        };
    }
    let mut size = 0;
    for v in variants {
        let mut fs = v.clone();
        fs.sort_by_key(|f| f.align);
        let mut off = tag.size;
        for f in &fs {
            off = round_up(off, f.align) + f.size;
        }
        size = size.max(off);
    }
    let tagged = Layout {
        size: round_up(size, align),
        align,
        niche: tag_niche,
        niche_size: tag.size,
    };
    if repr {
        return tagged;
    }
    // Niche filling: the largest variant's niche, the others beside its niche field.
    let laid: Vec<Layout> = variants.iter().map(|v| reordered(v)).collect();
    let Some((big, l)) = laid.iter().enumerate().max_by_key(|(_, l)| (l.size, l.niche)) else {
        return tagged;
    };
    let fits = laid.iter().enumerate().all(|(i, o)| {
        i == big || o.size == 0 || round_up(l.niche_size, o.align) + o.size <= l.size
    });
    if l.niche < n - 1 || !fits {
        return tagged;
    }
    let niche = Layout {
        size: round_up(l.size, align),
        align,
        niche: l.niche - (n - 1),
        niche_size: l.niche_size,
    };
    if niche.size < tagged.size || (niche.size == tagged.size && niche.niche > tagged.niche) {
        niche
    } else {
        tagged
    }
}

/// Whether dropping a value of the written type runs code (rustc's `needs_drop`): heap-owning
/// std types, closures' captures aside, and the file's types with an `impl Drop` or a field
/// that needs it. `None` when the type isn't known here.
pub fn needs_drop(t: &ast::Type, root: &SyntaxNode) -> Option<bool> {
    drop_in(t, root, &HashMap::new(), 0)
}

fn drop_in(
    t: &ast::Type,
    root: &SyntaxNode,
    subst: &HashMap<String, bool>,
    depth: usize,
) -> Option<bool> {
    if depth > 16 {
        return None;
    }
    let d = depth + 1;
    let any = |ts: &mut dyn Iterator<Item = ast::Type>| -> Option<bool> {
        let mut out = false;
        for t in ts {
            out |= drop_in(&t, root, subst, d)?;
        }
        Some(out)
    };
    match t {
        ast::Type::ParenType(p) => drop_in(&p.ty()?, root, subst, d),
        ast::Type::RefType(_) | ast::Type::PtrType(_) | ast::Type::FnPtrType(_) => Some(false),
        ast::Type::NeverType(_) => Some(false),
        ast::Type::TupleType(tt) => any(&mut tt.fields()),
        ast::Type::ArrayType(a) => drop_in(&a.ty()?, root, subst, d),
        ast::Type::SliceType(s) => drop_in(&s.ty()?, root, subst, d),
        ast::Type::PathType(p) => {
            let seg = p.path()?.segment()?;
            let name = seg.name_ref()?.text().to_string();
            let args = type_args(&seg);
            if args.is_empty()
                && let Some(b) = subst.get(&name)
            {
                return Some(*b);
            }
            if primitive(&name).is_some() || name == "str" {
                return Some(false);
            }
            if declared(&name, root) {
                let arg_drops = args
                    .iter()
                    .map(|a| drop_in(a, root, subst, d))
                    .collect::<Option<Vec<_>>>()?;
                return adt_drop(&name, &arg_drops, root, d);
            }
            if let Some(alias) = alias_of(&name, root) {
                return drop_in(&alias, root, subst, d);
            }
            match name.as_str() {
                "String" | "Vec" | "Box" | "Rc" | "Arc" | "HashMap" | "HashSet" | "BTreeMap"
                | "BTreeSet" | "VecDeque" | "BinaryHeap" | "LinkedList" => Some(true),
                "ManuallyDrop" | "MaybeUninit" | "PhantomData" | "PhantomPinned" | "NonNull" => {
                    Some(false)
                }
                "Option" | "Result" | "Cell" | "RefCell" | "UnsafeCell" | "Wrapping"
                | "Saturating" | "Reverse" => any(&mut args.into_iter()),
                n if n.starts_with("NonZero") => Some(false),
                _ => None,
            }
        }
        _ => None,
    }
}

fn adt_drop(name: &str, args: &[bool], root: &SyntaxNode, depth: usize) -> Option<bool> {
    if depth > 16 {
        return None;
    }
    let has_drop = root.descendants().filter_map(ast::Impl::cast).any(|i| {
        i.trait_()
            .is_some_and(|t| t.syntax().text().to_string().ends_with("Drop"))
            && i.self_ty().is_some_and(|t| {
                let text = t.syntax().text().to_string();
                text == name || text.starts_with(&format!("{name}<"))
            })
    });
    if has_drop {
        return Some(true);
    }
    let (params, fields) = if let Some(s) = root
        .descendants()
        .filter_map(ast::Struct::cast)
        .find(|s| s.name().is_some_and(|n| n.text() == name))
    {
        (params_of(s.generic_param_list()), field_types(s.field_list()))
    } else {
        let e = root
            .descendants()
            .filter_map(ast::Enum::cast)
            .find(|e| e.name().is_some_and(|n| n.text() == name))?;
        let fields = e
            .variant_list()?
            .variants()
            .flat_map(|v| field_types(v.field_list()))
            .collect();
        (params_of(e.generic_param_list()), fields)
    };
    if params.len() != args.len() {
        return None;
    }
    let subst: HashMap<String, bool> = params.into_iter().zip(args.iter().copied()).collect();
    let mut out = false;
    for f in fields {
        out |= drop_in(&f?, root, &subst, depth + 1)?;
    }
    Some(out)
}

/// A written type from its text (a turbofish argument const evaluation holds as a string).
pub fn parse_type(text: &str) -> Option<ast::Type> {
    let file = ra_ap_syntax::SourceFile::parse(
        &format!("type __T = {text};"),
        ra_ap_syntax::Edition::CURRENT,
    )
    .tree();
    file.syntax()
        .descendants()
        .find_map(ast::TypeAlias::cast)?
        .ty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(src: &str, ty: &str) -> Option<(u64, u64)> {
        let file = ra_ap_syntax::SourceFile::parse(src, ra_ap_syntax::Edition::CURRENT).tree();
        let t = parse_type(ty)?;
        type_layout(&t, file.syntax()).map(|l| (l.size, l.align))
    }

    #[test]
    fn transparent_wrappers_name_their_field() {
        let src = "#[repr(transparent)] struct W(u32);
#[repr(transparent)] #[derive(Debug)] struct M { v: f64, _p: PhantomData<u8> }
#[repr(C)] struct C(u32);
struct P(u32);
#[repr(transparent)] struct Z { _p: PhantomData<u8> }";
        let file = ra_ap_syntax::SourceFile::parse(src, ra_ap_syntax::Edition::CURRENT).tree();
        let w = |n: &str| is_transparent_wrapper(n, file.syntax());
        assert_eq!(w("W").as_deref(), Some("0"));
        assert_eq!(w("M").as_deref(), Some("v"));
        assert_eq!(w("C"), None);
        assert_eq!(w("P"), None);
        assert_eq!(w("Z"), None);
        assert_eq!(w("Missing"), None);
    }

    #[test]
    fn layouts_match_rustc() {
        let src = "#[repr(C)] struct C { a: u8, b: u32, c: u16 }
            struct R { a: u8, b: u32, c: u16 }
            #[repr(C, packed)] struct P { a: u8, b: u32 }
            #[repr(align(16))] struct A { a: u8 }
            enum E { A, B, C }
            enum D { A(u32), B }
            enum F { A(u8, u32), B }
            enum N { A(bool), B, C }
            struct G<T> { t: T, n: u16 }";
        assert_eq!(size(src, "C"), Some((12, 4)));
        assert_eq!(size(src, "R"), Some((8, 4)));
        assert_eq!(size(src, "P"), Some((5, 1)));
        assert_eq!(size(src, "A"), Some((16, 16)));
        assert_eq!(size(src, "E"), Some((1, 1)));
        assert_eq!(size(src, "D"), Some((8, 4)));
        assert_eq!(size(src, "F"), Some((8, 4)));
        assert_eq!(size(src, "N"), Some((1, 1)));
        assert_eq!(size(src, "G<u64>"), Some((16, 8)));
        assert_eq!(size(src, "Option<Box<i32>>"), Some((8, 8)));
        assert_eq!(size(src, "Option<u32>"), Some((8, 4)));
        assert_eq!(size(src, "Option<Option<bool>>"), Some((1, 1)));
        assert_eq!(size(src, "Option<String>"), Some((24, 8)));
        assert_eq!(size(src, "Result<u64, ()>"), Some((16, 8)));
        assert_eq!(size(src, "&[u8]"), Some((16, 8)));
        assert_eq!(size(src, "Result<u8, String>"), Some((24, 8)));
        assert_eq!(size(src, "Option<(u8, bool)>"), Some((2, 1)));
    }
}

/// An explicit discriminant written as an integer literal (`= 3`, `= -1`, `= 0x10`).
fn int_literal(e: &ast::Expr) -> Option<i128> {
    match e {
        ast::Expr::ParenExpr(p) => int_literal(&p.expr()?),
        ast::Expr::PrefixExpr(p) if p.op_kind() == Some(ast::UnaryOp::Neg) => {
            int_literal(&p.expr()?).map(|v| -v)
        }
        ast::Expr::Literal(l) => {
            let text: String = l.syntax().text().to_string().replace('_', "");
            let digits = text.trim_end_matches(|c: char| c.is_ascii_alphabetic() && c != 'x');
            let (radix, body) = match digits.get(..2) {
                Some("0x") => (16, &digits[2..]),
                Some("0o") => (8, &digits[2..]),
                Some("0b") => (2, &digits[2..]),
                _ => (10, digits),
            };
            i128::from_str_radix(body, radix).ok()
        }
        _ => None,
    }
}
