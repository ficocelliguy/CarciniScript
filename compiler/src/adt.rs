//! User-defined types: structs and enums, their derives and `impl` blocks. The type checker builds
//! the table; codegen reads it to emit classes and lower field access, methods and patterns.

use std::collections::HashMap;

use ra_ap_syntax::{
    AstNode, SyntaxKind, ast, ast::HasAttrs, ast::HasGenericParams, ast::HasName,
    ast::HasTypeBounds,
};

use crate::ty::Ty;

/// How a struct or variant declares its fields.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// `{ x: i32 }`
    Named,
    /// `(i32, String)`: fields are named `0`, `1`, ...
    Tuple,
    /// No fields.
    Unit,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub ty: Ty,
    /// The JS property: the name, or `name$f` when a method of the type has the same name
    /// (a JS instance property would hide the prototype's method).
    pub js: String,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub shape: Shape,
    pub fields: Vec<Field>,
    /// The value of `variant as i32` (enums without data).
    pub discr: i64,
}

impl Variant {
    pub fn field(&self, name: &str) -> Option<(usize, &Field)> {
        self.fields.iter().enumerate().find(|(_, f)| f.name == name)
    }
}

#[derive(Clone, Debug)]
pub struct AdtDef {
    pub name: String,
    pub is_enum: bool,
    /// A struct has exactly one variant, named like the struct.
    pub variants: Vec<Variant>,
    /// `#[derive(..)]` traits, by last path segment (`Debug`, `Clone`, ...).
    pub derives: Vec<String>,
    /// Has `impl Display`.
    pub display: bool,
    /// Has `impl Default` (written by hand).
    pub default_impl: bool,
    /// The `#[default]` variant, for `#[derive(Default)]` on an enum.
    pub default_variant: Option<usize>,
    /// The module (`mod name;`) it was imported from; None when declared in this file.
    pub module: Option<String>,
    /// Type parameters (`struct Stack<T>`): field types refer to them as `Ty::Param`.
    pub type_params: Vec<String>,
    /// std traits implemented by hand (`impl Ord for Task`): `Ord`, `PartialOrd`, `PartialEq`,
    /// `Eq`, `Clone`.
    pub manual: Vec<String>,
}

impl AdtDef {
    pub fn derives(&self, t: &str) -> bool {
        self.derives.iter().any(|d| d == t)
    }

    /// Derived or implemented by hand.
    pub fn implements(&self, t: &str) -> bool {
        self.derives(t)
            || self.manual.iter().any(|m| m == t)
            || (self.display && matches!(t, "Display" | "ToString"))
    }

    pub fn has_default(&self) -> bool {
        self.default_impl || self.derives("Default")
    }

    pub fn variant(&self, name: &str) -> Option<(usize, &Variant)> {
        self.variants
            .iter()
            .enumerate()
            .find(|(_, v)| v.name == name)
    }

    /// Whether some variant carries data (enums without data compare by tag only).
    pub fn has_data(&self) -> bool {
        self.variants.iter().any(|v| !v.fields.is_empty())
    }
}

/// How a method takes `self`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Receiver {
    /// `&self`
    Ref,
    /// `&mut self`
    MutRef,
    /// `self` / `mut self`
    Value,
}

#[derive(Clone, Debug)]
pub struct Method {
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub is_async: bool,
    /// Which parameters are `&mut` to a number, string, bool or Option (passed as cells).
    pub cell_params: Vec<bool>,
    /// Which parameters are `impl Into<X>` / `T: Into<X>`.
    pub into_params: Vec<bool>,
    /// The type arguments of the `impl`'s self type (`impl<U> Stack<U>` → `[U]`), which map a
    /// receiver's arguments onto the signature.
    pub impl_args: Vec<Ty>,
    /// The method's own type parameters (`fn map<U>`), instantiated at each call.
    pub type_params: Vec<String>,
    /// None for associated functions (`Point::new`).
    pub receiver: Option<Receiver>,
    /// For each parameter declared as a reference (`&str`, `&[T]`), the type as written
    /// (`params` erases the `&`): an owned argument there is rustc's E0308.
    pub ref_params: Vec<Option<String>>,
    /// Whether the return type is written as an owned value (see `FnSig::ret_owned`).
    pub ret_owned: bool,
    /// Whether it is written `&mut T` / `Option<&mut T>` (see `FnSig::ret_mut_ref`).
    pub ret_mut_ref: bool,
    /// See `FnSig::ret_slot`.
    pub ret_slot: Option<bool>,
    /// See `FnSig::opt_slot_params`.
    pub opt_slot_params: Vec<bool>,
    /// Which parameters are `&mut (usize, &mut i32)`-style tuples holding slots (see
    /// `FnSig::tuple_slot_params`): a `&mut v[i]` item of a `Vec` of such tuples goes whole.
    pub whole_tuple_params: Vec<bool>,
    /// See `FnSig::vec_slot_params`.
    pub vec_slot_params: Vec<Option<crate::typeck::SlotShape>>,
    /// A blanket impl's `&mut self` method that assigns to `*self` (`*self += by`): `self` may
    /// be a number or a string, so the method takes the receiver's cell as `this` (like a
    /// `&mut self` method of an `impl Tr for i32`), whatever the receiver is.
    pub cell_self: bool,
    /// The impl's type parameters only its trait's arguments name (`U` of `impl<T: PartialEq<U>,
    /// U> PartialEq<U> for Sp<T>`, `C` and `D` of `impl<A, B, C, D> Equivalent<(C, D)> for (A,
    /// B)`): fresh at each call.
    pub trait_params: Vec<String>,
    /// The method's own type parameters bounded `SliceIndex<[T]>`, with `T` (see
    /// `FnSig::slice_outputs`).
    pub slice_outputs: Vec<(String, Ty)>,
}

impl Method {
    /// The type parameters a method can take classes for (`T::make()` in its body): its own,
    /// and for an associated function (no `self`) also its `impl`'s, which a call names
    /// (`Stack::<T>::make()`) or infers.
    pub fn dict_names(&self) -> Vec<String> {
        let mut out = self.type_params.clone();
        if self.receiver.is_none() {
            for a in &self.impl_args {
                if let Ty::Param(p) = a
                    && !out.contains(p)
                {
                    out.push(p.clone());
                }
            }
        }
        // (`E` of `impl<E: Default> Tr<E> for (Ix, Ix)`: the call knows it from the trait's
        // arguments.)
        for p in &self.trait_params {
            if !out.contains(p) {
                out.push(p.clone());
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct TraitMethod {
    pub name: String,
    /// `Self` appears as `Ty::Param("Self")`.
    pub sig: Method,
    pub has_default: bool,
    /// The method's own type parameters' trait bounds without type arguments (`R: Default`),
    /// checked where a call through a type parameter instantiates them.
    pub own_bounds: Vec<(String, Vec<String>)>,
    /// Those bounds with type arguments (`R: Into<i64>`, `F: Fn(i32) -> i32`), by parameter.
    pub arg_bounds: Vec<(String, ArgBound)>,
}

/// A bound with type arguments on a trait method's own type parameter, checked where a call
/// through a type parameter names its type with a turbofish (`O::widen::<u8>(x)`).
#[derive(Clone, Debug)]
pub enum ArgBound {
    /// `Into<X>`, `From<X>` or `PartialEq<X>`, with `X`.
    Conv(String, Ty),
    /// `Fn(..) -> R` (or `FnMut` / `FnOnce`): the closure type.
    Fn(Ty),
}

#[derive(Clone, Debug)]
pub struct TraitDef {
    pub supers: Vec<String>,
    pub methods: Vec<TraitMethod>,
    /// Required associated constants (`const SCALE: f64;`).
    pub consts: Vec<String>,
    /// Their types.
    pub const_tys: HashMap<String, Ty>,
    /// The ones with a default value (`const N: usize = 3;`), which impls may leave out.
    pub const_defaults: Vec<String>,
    /// The module it was imported from; None when declared in this file.
    pub module: Option<String>,
    /// Associated types (`type Unit;`), which each impl names (`type Unit = f64;`).
    pub assoc_types: Vec<String>,
    /// Type parameters (`trait Convert<T>`).
    pub type_params: Vec<String>,
    /// Const generic parameters (`trait Buf<const N: usize>`), which each impl names and the
    /// default methods read.
    pub const_params: Vec<String>,
    /// Each associated type's bounds (`type Unit: Debug + Copy;`).
    pub assoc_bounds: HashMap<String, Vec<String>>,
    /// The item type of each associated type bounded by `Iterator<Item = X>` (`type Iter:
    /// Iterator<Item = u32>;`, with `Self::Unit` in it as `Tr::Unit`): a projection of it is
    /// the runtime's iterator.
    pub assoc_iters: HashMap<String, Ty>,
    /// The `Item` an `Iterator` supertrait names (`trait Ext: Iterator<Item = u32>`), as written:
    /// a parameter bounded by the trait iterates over it.
    pub super_item: Option<String>,
}

/// A struct's const generic parameter (`struct Buf<const N: usize>`). Instances keep its value
/// as `$N`, which the constructor takes last (or reads off a field, `[T; N]`'s length).
#[derive(Clone, Debug)]
pub struct ConstParam {
    pub name: String,
    /// `const N: usize = 4`: the default, as written.
    pub default: Option<String>,
    /// The field it can be read from, and how (see `const_path`).
    pub derive: Option<(usize, String)>,
}

/// A user-trait impl's self type arguments and trait arguments (see `Adts::impl_heads`).
pub type ImplHead = (Vec<Ty>, Vec<Ty>);

#[derive(Default, Clone, Debug)]
pub struct Adts {
    pub defs: HashMap<String, AdtDef>,
    /// The trait bounds a struct or enum declares on each type parameter (`struct Auto<S:
    /// RawStream>`, also its `where` clause), by type: the traits' names.
    pub param_bounds: HashMap<String, Vec<Vec<String>>>,
    /// Structs' const generic parameters, in order, by struct.
    pub const_params: HashMap<String, Vec<ConstParam>>,
    /// Type parameters' defaults (`struct Map<K, S = RandomState>`), by type, then parameter:
    /// what `Map<K>` written as a type has for `S`.
    pub type_defaults: HashMap<String, Vec<(String, Ty)>>,
    /// Enum variants under a `#[cfg(..)]` (by enum, then variant index): they may not exist, so
    /// exhaustiveness checking never asks for them.
    pub cfg_variants: std::collections::HashSet<(String, usize)>,
    /// `impl Deref for T { type Target = X; .. }`: `X`, by `T`.
    pub deref_targets: HashMap<String, Ty>,
    /// Types with an `impl DerefMut`.
    pub deref_mut: std::collections::HashSet<String>,
    /// Methods and associated functions (inherent, from trait impls, and inherited trait
    /// defaults), by type then method name.
    pub methods: HashMap<String, HashMap<String, Method>>,
    /// User-defined traits.
    pub traits: HashMap<String, TraitDef>,
    /// Blanket impls (`impl<T: Display> Shout for T`): the trait's bounds on `T`, by trait. Their
    /// methods are under the key `Shout$all`.
    pub blankets: HashMap<String, Vec<String>>,
    /// The type parameter each blanket impl is for (`T`), by trait.
    pub blanket_params: HashMap<String, String>,
    /// The traits whose blanket impl's methods name `T::..` / `Self::..` (`T::default()`), which
    /// then take the receiver's class.
    pub blanket_class_uses: std::collections::HashSet<String>,
    /// A blanket impl's other type parameters (`U` of `impl<U, T> Tr<U> for T`), by trait: fresh at
    /// each call.
    pub blanket_others: HashMap<String, Vec<String>>,
    /// Each impl's associated types (`type Unit = f64;`), by (type, trait).
    pub impl_assoc: HashMap<(String, String), HashMap<String, Ty>>,
    /// Each user-trait impl's self type arguments and trait arguments (`impl<T> Store<T> for
    /// Bag<T>` → `([T], [T])`), by (type, trait): what a generic call's `S: Store<X>` makes `X`
    /// once `S` is known, and what the impl's parameters in `impl_assoc` stand for.
    pub impl_heads: HashMap<(String, String), Vec<ImplHead>>,
    /// The user traits each type implements.
    pub trait_impls: HashMap<String, Vec<String>>,
    /// Names of loaded modules (`mod name;`), which paths may start with.
    pub modules: std::collections::HashSet<String>,
    /// `impl From<X> for Y` blocks, by `Y`.
    pub from_impls: HashMap<String, Vec<FromImpl>>,
    /// A generic trait implemented more than once for a type (`impl IntoS<u8> for Vec<u8>` and
    /// `impl IntoS<u16> for Vec<u8>`): each method's keys by `"Type::method"`, the first impl's
    /// under its own name, the others' as `method$1`, ..
    pub method_alts: HashMap<String, Vec<String>>,
    /// Those keys by the absolute offset of the method's name.
    pub alt_keys_at: HashMap<usize, String>,
    /// `"String::m"` / `"Vec::m"` of a trait implemented for both `str` and `String` (`[T]` and
    /// `Vec<T>`) with different behavior: the owned impl's method is `m$own`, the borrowed
    /// one's `m`, picked at each call by how the receiver is written (`twin_side`).
    pub own_twins: std::collections::HashSet<String>,
    /// (`String` or `Vec`, trait) of the borrowed impls those pair with.
    pub twin_borrowed: std::collections::HashSet<(String, String)>,
    /// The `"Type::method"`s of `method_alts` from inherent impls for different instantiations
    /// (`impl W<i32> { fn get }`, `impl W<String> { fn get }`): picked by the receiver's type
    /// arguments, not by a trait.
    pub inherent_alts: std::collections::HashSet<String>,
    /// A trait impl's consts renamed per instantiation (`impl Word for Wrapping<u64> { const
    /// ZERO }` next to `Wrapping<u32>`'s, see `inst_consts`), by type: (the impl's self type
    /// arguments, the trait's name `ZERO`, this impl's `ZERO__1`). The class passed for such a
    /// type parameter reads them by the trait's name (`κσ.$altT`).
    pub alt_consts: HashMap<String, Vec<(Vec<Ty>, String, String)>>,
    /// A generic trait's consts renamed per trait argument (`impl MultipleOf<Nano, f64> for
    /// Micro { const VALUE }` next to `MultipleOf<Nano, u16>`'s, see
    /// `inst_consts::expand_trait_args`), by (type, trait): (the impl's trait arguments, the
    /// trait's name `VALUE`, this impl's `VALUE__1`). The class passed for `T: MultipleOf<Nano,
    /// f64>` reads them by the trait's name (`κσ.$altT`).
    pub trait_arg_consts: HashMap<(String, String), Vec<(Vec<Ty>, String, String)>>,
    /// For inherent methods of an impl with type arguments, by `"Type::key"`: which arguments
    /// are written as a reference to one of the impl's parameters (`impl<'a, T> W<&'a T>`). Such
    /// an argument is never a `Vec<T>` or a struct in rustc, though erased here, so `W<&T>`'s
    /// methods sit next to `W<Vec<T>>`'s, which a receiver of that shape takes.
    pub ref_param_args: HashMap<String, Vec<bool>>,
    /// The `"Type::method"`s of inherent methods: an `impl AsRef<..>` beside an inherent `as_ref`
    /// puts its method under `AsRef$as_ref`.
    pub inherent_methods: std::collections::HashSet<String>,
    /// Traits with an impl for a reference to a concrete built-in type (`impl Inv for &f32`,
    /// see `concrete_ref_impl`): a reference passed for a type parameter bounded by one carries
    /// its class (`κσ.$wrapT`), as for a `&T` wrapper impl.
    pub ref_impl_traits: std::collections::HashSet<String>,
    /// (type, trait) pairs with an impl that isn't `concrete_ref_impl`: a second one conflicts.
    pub plain_impl_pairs: std::collections::HashSet<(String, String)>,
    /// Impls of a trait for a tuple or slice whose type parameters are all bounded by that trait
    /// (`impl<T: Enc> Enc for [T]`), by `self_bounded_key`: see `separable_args`.
    pub self_bounded: std::collections::HashSet<String>,
    /// The `"Type::key"`s of methods from an `impl PartialEq<R> for Type` (or `PartialOrd<R>`)
    /// whose `R` is another type: `a.eq(&b)` with a `b` of `a`'s own type takes the derived or
    /// std comparison instead.
    pub foreign_cmp: std::collections::HashSet<String>,
    /// The `"Type::method"`s whose plain key holds such a method (the comparison with another
    /// type came first), with the absolute offset of its name: a later `impl PartialEq for Type`
    /// moves it to a key of its own.
    pub foreign_cmp_base: HashMap<String, usize>,
    /// The `"Type::method"`s of an `impl Tr for Type` whose trait isn't known (from another
    /// file or crate): registered so calls still type, and an inherent method of the name wins.
    pub unknown_trait_methods: std::collections::HashSet<String>,
    /// For `TryFrom` / `Extend` / `FromIterator` impls, what their argument (or item) type is
    /// as written, by `"Type::key"`: `TryFrom<&str>` and `TryFrom<String>` take the same JS
    /// value, so a call picks between them by how its argument is written (`.as_str()`,
    /// `.to_string()`, `&x`).
    pub alt_arg_refs: HashMap<String, ArgRef>,
    /// `impl Add<R> for T` and the other `std::ops` traits, by `T`.
    pub op_impls: HashMap<String, Vec<OpImpl>>,
    /// Associated constants (`impl Grid { const W: usize = 3; }`), by type then name.
    pub assoc_consts: HashMap<String, HashMap<String, Ty>>,
    /// Their values, when they're constant integers or `bool`s (for const arguments in other
    /// files: `Buf<{ Grid::W }>`).
    pub assoc_const_vals: HashMap<String, HashMap<String, crate::consteval::CVal>>,
    /// Built-in types with user trait impls (`impl Money for f64`), by `ext_key`. Their methods
    /// are in `methods` under that key.
    pub ext_types: std::collections::HashSet<String>,
    /// `impl fmt::Debug for T`: the absolute offset of its `fmt`'s name, by `T`. That `fmt` is
    /// stored (and emitted) as `fmt$dbg`, apart from a `Display` impl's `fmt`.
    pub debug_fmt: HashMap<String, usize>,
    /// `impl Iterator for T { type Item = X; .. }`: `X`, by `T`. Also `impl IntoIterator`.
    pub iter_items: HashMap<String, Ty>,
    /// The iterators among them whose `type Item` is a `&mut T`.
    pub iter_mut_items: std::collections::HashSet<String>,
    /// Types with `impl IntoIterator` (iterated through their `into_iter()`, not `next()`).
    pub into_iters: std::collections::HashSet<String>,
    /// `impl Future for T { type Output = X; .. }`: `X`, by `T`. Such a value is awaited (and
    /// passed as an `F: Future`) by polling it (`κσ.$drive`).
    pub future_outputs: HashMap<String, Ty>,
    /// A `mod` file's types known here by a mangled name (`bytes__Shlex`, see `modclash`): the
    /// class's name in its module (`Shlex`).
    pub js_names: HashMap<String, String>,
}

/// Methods every struct or enum has (derived or from the runtime), which a custom iterator's
/// value doesn't forward to its iterator.
pub fn own_method(m: &str) -> bool {
    matches!(
        m,
        "clone"
            | "to_string"
            | "eq"
            | "ne"
            | "cmp"
            | "partial_cmp"
            | "lt"
            | "le"
            | "gt"
            | "ge"
            | "fmt"
            | "hash"
    )
}

/// The key a built-in type's extension-trait methods are stored under: `i32`, `f64`, `bool`,
/// `char`, `String` (also for `str`), `Vec`, `Option`, `Result`, `HashMap`, `HashSet`,
/// `BTreeMap`, `BTreeSet`, `VecDeque`, `Range`, `RangeInclusive`.
pub fn ext_key(name: &str) -> Option<&'static str> {
    Some(match name {
        "i8" => "i8",
        "i16" => "i16",
        "i32" => "i32",
        "i64" => "i64",
        "isize" => "isize",
        "u8" => "u8",
        "u16" => "u16",
        "u32" => "u32",
        "u64" => "u64",
        "usize" => "usize",
        "i128" => "i128",
        "u128" => "u128",
        "f32" => "f32",
        "f64" => "f64",
        "bool" => "bool",
        "char" => "char",
        "str" | "String" => "String",
        "Vec" => "Vec",
        "Option" => "Option",
        "Result" => "Result",
        "HashMap" => "HashMap",
        "HashSet" => "HashSet",
        "BTreeMap" => "BTreeMap",
        "BTreeSet" => "BTreeSet",
        "VecDeque" => "VecDeque",
        "Range" => "Range",
        "RangeInclusive" => "RangeInclusive",
        "RangeFrom" => "RangeFrom",
        "RangeTo" => "RangeTo",
        "RangeToInclusive" => "RangeToInclusive",
        "RangeFull" => "RangeFull",
        "FnPtr" => "FnPtr",
        "Formatter" => "Formatter",
        // (A `Cell` is a `RefCell` at run time.)
        "Cell" | "RefCell" => "RefCell",
        // Iterators and adapters are all the runtime's `Iter`: one class of impls.
        "Iter" | "IterMut" | "IntoIter" | "Peekable" | "Chars" | "CharIndices" | "Bytes" | "Keys"
        | "Values" | "ValuesMut" | "Enumerate" | "Rev" | "Skip" | "Take" | "Zip" | "Map" | "Filter"
        | "FilterMap" | "Lines" | "Split" | "SplitWhitespace" | "Drain" | "Windows" | "Chunks"
        | "ChunksExact" | "StepBy" | "Cycle" | "Chain" | "Flatten" | "FlatMap" | "Fuse" | "Inspect"
        | "TakeWhile" | "SkipWhile" | "Scan" | "Once" | "Repeat" | "Empty" | "Successors" | "FromFn"
        | "Cloned" | "Copied" => "Iter",
        k => return tuple_arity(k).and_then(tuple_key),
    })
}

/// `ext_key` for a value of type `t`.
pub fn ext_key_of(t: &Ty) -> Option<&'static str> {
    match t {
        Ty::Int(k) => ext_key(&format!("{k:?}").to_lowercase()),
        Ty::IntLit => Some("i32"),
        Ty::Float { f32: true } => Some("f32"),
        Ty::Float { f32: false } => Some("f64"),
        Ty::Bool => Some("bool"),
        Ty::Char => Some("char"),
        Ty::Str => Some("String"),
        Ty::Vec(_) => Some("Vec"),
        Ty::Option(_) => Some("Option"),
        Ty::Result(..) => Some("Result"),
        Ty::Map(..) => Some("HashMap"),
        Ty::Set(_) => Some("HashSet"),
        Ty::Coll(crate::ty::Coll::BTreeMap, _) => Some("BTreeMap"),
        Ty::Coll(crate::ty::Coll::BTreeSet, _) => Some("BTreeSet"),
        Ty::Coll(crate::ty::Coll::VecDeque, _) => Some("VecDeque"),
        Ty::Range(_, k) => Some(k.name()),
        Ty::Tuple(es) => tuple_key(es.len()),
        Ty::Closure { .. } | Ty::Fn => Some("FnPtr"),
        Ty::Formatter => Some("Formatter"),
        Ty::RefCell(_) => Some("RefCell"),
        Ty::Iter { .. } => Some("Iter"),
        _ => None,
    }
}

/// A constant pattern's path as segment names, with a type anchor read as its type
/// (`<S as Tr>::TOP` → `["S", "TOP"]`). Empty when some segment is neither.
pub fn const_pat_segs(path: ast::Path) -> Vec<String> {
    let names = |p: ast::Path| -> Option<Vec<String>> {
        p.segments()
            .map(|s| s.name_ref().map(|n| n.text().to_string()))
            .collect()
    };
    let mut segs = Vec::new();
    for s in path.segments() {
        match (s.name_ref(), s.type_anchor().and_then(|a| a.ty())) {
            (Some(n), _) => segs.push(n.text().to_string()),
            (None, Some(ast::Type::PathType(t))) => match t.path().and_then(names) {
                Some(n) => segs.extend(n),
                None => return Vec::new(),
            },
            _ => return Vec::new(),
        }
    }
    segs
}

/// Whether two impls' type arguments can never be the same type (`i32` and `String`, `1` and
/// `2`, `Vec<u8>` and `Vec<u16>`); a type parameter could be anything.
/// Whether impls of trait `tr` for a tuple or slice (`ty`) with self type arguments `a` and `b`
/// can each be picked per call: their arguments are disjoint (`(u8, u8)`, `(String, String)`), or
/// one is concrete where the other is generic and the generic impl's parameters are bounded by
/// `tr` itself, which the concrete arguments don't implement (`impl Enc for [u8]` next to
/// `impl<T: Enc> Enc for [T]`: rustc's coherence reasoning about a local trait; picked as
/// specialization would).
pub fn separable_args(adts: &Adts, tr: &str, ty: &str, a: &[Ty], b: &[Ty]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if a.iter().zip(b).any(|(x, y)| disjoint_args(x, y)) {
        return true;
    }
    let generic = |xs: &[Ty]| {
        let mut g = false;
        for x in xs {
            x.walk(&mut |t| g |= matches!(t, Ty::Param(_)));
        }
        g
    };
    let (g, c) = match (generic(a), generic(b)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => return false,
    };
    adts.self_bounded.contains(&self_bounded_key(ty, tr, g))
        && g.iter().zip(c).all(|(x, y)| {
            !matches!(x, Ty::Param(_)) || {
                let k = match y {
                    Ty::Adt(n, _) => Some(n.as_str()),
                    t => ext_key_of(t),
                };
                !k.and_then(|k| adts.trait_impls.get(k)).is_some_and(|ts| ts.iter().any(|t| t == tr))
            }
        })
}

/// The key of an impl in `Adts::self_bounded`.
pub fn self_bounded_key(ty: &str, tr: &str, args: &[Ty]) -> String {
    format!("{ty}|{tr}|{args:?}")
}

/// Whether every type parameter of `imp` is bounded by the trait it implements, `tr` (`impl<T:
/// Enc> Enc for [T]`, also in a `where` clause).
pub fn self_bounded_impl(imp: &ast::Impl, tr: &str) -> bool {
    let Some(gl) = imp.generic_param_list() else {
        return false;
    };
    let names = |l: Option<ast::TypeBoundList>| -> Vec<String> {
        l.into_iter()
            .flat_map(|l| l.bounds())
            .filter_map(|b| match b.ty()? {
                ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
                _ => None,
            })
            .collect()
    };
    let mut any = false;
    for p in gl.type_or_const_params() {
        let ast::TypeOrConstParam::Type(tp) = p else { continue };
        let Some(n) = tp.name().map(|n| n.text().to_string()) else { continue };
        any = true;
        let mut bs = names(tp.type_bound_list());
        for pred in imp.where_clause().into_iter().flat_map(|w| w.predicates()) {
            if pred.ty().is_some_and(|t| t.syntax().text() == n.as_str()) {
                bs.extend(names(pred.type_bound_list()));
            }
        }
        if !bs.iter().any(|b| b == tr) {
            return false;
        }
    }
    any
}

/// The keys an array's impls are picked among per call: a tuple's, and a slice's (`[u8]` next
/// to `[T]`).
pub fn array_alts_key(key: &str) -> bool {
    tuple_arity(key).is_some() || key == "Vec"
}

pub fn disjoint_args(a: &Ty, b: &Ty) -> bool {
    let both = |x: &[&Ty], y: &[&Ty]| {
        x.len() != y.len() || x.iter().zip(y).any(|(p, q)| disjoint_args(p, q))
    };
    match (a, b) {
        (Ty::Param(_) | Ty::Unknown | Ty::Var(_), _)
        | (_, Ty::Param(_) | Ty::Unknown | Ty::Var(_)) => false,
        (Ty::Adt(n, xs), Ty::Adt(m, ys)) => {
            n != m
                || both(
                    &xs.iter().collect::<Vec<_>>(),
                    &ys.iter().collect::<Vec<_>>(),
                )
        }
        (Ty::Tuple(xs), Ty::Tuple(ys)) => both(
            &xs.iter().collect::<Vec<_>>(),
            &ys.iter().collect::<Vec<_>>(),
        ),
        (Ty::Vec(x), Ty::Vec(y))
        | (Ty::Option(x), Ty::Option(y))
        | (Ty::Set(x), Ty::Set(y))
        | (Ty::RefCell(x), Ty::RefCell(y)) => disjoint_args(x, y),
        (Ty::Map(k, v), Ty::Map(k2, v2)) | (Ty::Result(k, v), Ty::Result(k2, v2)) => {
            disjoint_args(k, k2) || disjoint_args(v, v2)
        }
        (Ty::Coll(c, x), Ty::Coll(d, y)) => c != d || disjoint_args(x, y),
        // (An integer literal not yet given a kind.)
        (Ty::IntLit, Ty::Int(_) | Ty::IntLit) | (Ty::Int(_), Ty::IntLit) => false,
        (
            Ty::Int(_)
            | Ty::Float { .. }
            | Ty::Bool
            | Ty::Char
            | Ty::Str
            | Ty::Unit
            | Ty::ConstVal(_),
            _,
        )
        | (
            _,
            Ty::Int(_)
            | Ty::Float { .. }
            | Ty::Bool
            | Ty::Char
            | Ty::Str
            | Ty::Unit
            | Ty::ConstVal(_),
        ) => a != b,
        _ => std::mem::discriminant(a) != std::mem::discriminant(b),
    }
}

/// The type arguments of a built-in type a trait is implemented for (`HashMap<String, i64>` →
/// `[String, i64]`), matched against a receiver's.
pub fn ext_args(t: &Ty) -> Vec<Ty> {
    match t {
        Ty::Vec(e) | Ty::Option(e) | Ty::Set(e) | Ty::Range(e, _)
        // (`impl<T: Tr> Tr for Cell<T>` / `RefCell<T>`.)
        | Ty::RefCell(e) => vec![(**e).clone()],
        // (`impl<T> Tr for vec::IntoIter<T>` / `slice::Iter<'a, T>`: the runtime's iterator.)
        Ty::Iter { elem, .. } => vec![(**elem).clone()],
        Ty::Map(k, v) | Ty::Result(k, v) => vec![(**k).clone(), (**v).clone()],
        Ty::Coll(_, view) => ext_args(view),
        Ty::Tuple(es) => es.clone(),
        // (`impl<R> Tr for fn() -> R` next to `impl<A, R> Tr for fn(A) -> R`: picked by the
        // arity, which a function value's type knows.)
        Ty::Closure { params, .. } => vec![Ty::ConstVal(params.len().to_string())],
        _ => vec![],
    }
}

/// The self type's name of `impl Trait for &str` and the like (through references).
pub fn impl_self_name(imp: &ast::Impl) -> Option<String> {
    let mut t = imp.self_ty()?;
    while let ast::Type::RefType(r) = t {
        t = r.ty()?;
    }
    match t {
        // `impl Tr for Box<str>` (or `Rc<[u8]>`, `Arc<String>`): a box is its contents in JS, so
        // the impl is the built-in type's.
        ast::Type::PathType(p)
            if p.path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|n| matches!(n.text().to_string().as_str(), "Box" | "Rc" | "Arc"))
                && boxed_builtin(&p).is_some() =>
        {
            boxed_builtin(&p)
        }
        ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
        // `impl<const N: usize> Tr for [u8; N]`: arrays and slices are `Vec`s in JS.
        ast::Type::ArrayType(_) | ast::Type::SliceType(_) => Some("Vec".into()),
        // `impl Tr for (A, B)`: a tuple's impls are by its length (`Tuple2`).
        ast::Type::TupleType(t) => tuple_key(t.fields().count()).map(str::to_string),
        // `impl Tr for fn() -> i32`: a function pointer's impls (any signature) are one class, found
        // by `typeof x === "function"`.
        ast::Type::FnPtrType(_) => Some("FnPtr".into()),
        ast::Type::ForType(f) if matches!(f.ty(), Some(ast::Type::FnPtrType(_))) => Some("FnPtr".into()),
        _ => None,
    }
}

/// The extension key of a tuple's impls, by its length (`Tuple2`): tuples are JS arrays, told
/// apart from each other by length (and from `Vec`s by not sharing a trait with them).
pub fn tuple_key(n: usize) -> Option<&'static str> {
    const KEYS: [&str; 12] = [
        "Tuple1", "Tuple2", "Tuple3", "Tuple4", "Tuple5", "Tuple6", "Tuple7", "Tuple8", "Tuple9",
        "Tuple10", "Tuple11", "Tuple12",
    ];
    KEYS.get(n.checked_sub(1)?).copied()
}

/// `Tuple2` → 2.
/// For a trait impl on a type that shares its JS value with another: true for `String` and
/// `Vec<T>` (owned), false for `str`, `&str`, `[T]`, `&[T]` and `[T; N]` (borrowed). None for
/// anything else, and for `&String` / `&Vec<T>` (references to the owned types).
pub fn twin_side(imp: &ast::Impl) -> Option<bool> {
    imp.trait_()?;
    let mut t = imp.self_ty()?;
    let mut by_ref = false;
    while let ast::Type::RefType(r) = t {
        t = r.ty()?;
        by_ref = true;
    }
    match &t {
        ast::Type::PathType(p) => {
            let seg = p.path()?.segment()?;
            match seg.name_ref()?.text().as_ref() {
                "String" | "Vec" if !by_ref => Some(true),
                "str" => Some(false),
                _ => None,
            }
        }
        ast::Type::SliceType(_) | ast::Type::ArrayType(_) => Some(false),
        _ => None,
    }
}

pub fn tuple_arity(key: &str) -> Option<usize> {
    let n: usize = key.strip_prefix("Tuple")?.parse().ok()?;
    (tuple_key(n) == Some(key)).then_some(n)
}

/// The built-in type in `Box<str>` / `Rc<[T]>` / `Arc<String>`: its extension key's name.
fn boxed_builtin(p: &ast::PathType) -> Option<String> {
    let seg = p.path()?.segment()?;
    let ast::GenericArg::TypeArg(a) = ast::HasGenericArgs::generic_arg_list(&seg)?
        .generic_args()
        .next()?
    else {
        return None;
    };
    let name = match a.ty()? {
        ast::Type::ArrayType(_) | ast::Type::SliceType(_) => "Vec".to_string(),
        ast::Type::PathType(inner) => inner.path()?.segment()?.name_ref()?.text().to_string(),
        _ => return None,
    };
    ext_key(&name).map(|_| name)
}

/// What a conversion's argument is, by how it's written (references are erased in JS).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArgRef {
    /// `&str` / `&[T]`: a string literal, `s.as_str()`, `&v[..]`.
    Slice,
    /// Another reference: `&String`, `&'a T`, `&x`, the items of `v.iter()`.
    Ref,
    /// A value: `String`, `T`, `s.to_string()`, `format!(..)`, the items of `vec![..]`.
    Owned,
}

/// `ArgRef` of a type as written in an impl's trait arguments (`TryFrom<&str>`).
pub fn written_arg_ref(t: &ast::Type) -> ArgRef {
    match t {
        ast::Type::RefType(r) => match r.ty() {
            Some(ast::Type::SliceType(_)) => ArgRef::Slice,
            Some(ast::Type::PathType(p))
                if p.path().is_some_and(|p| p.syntax().text() == "str") =>
            {
                ArgRef::Slice
            }
            _ => ArgRef::Ref,
        },
        _ => ArgRef::Owned,
    }
}

/// One `impl Add<R> for T` (or `Sub`, `Neg`, `AddAssign`, ..): its method is `key` (`add$0`).
#[derive(Clone, Debug)]
pub struct OpImpl {
    /// The trait's name: `Add`, `AddAssign`, `Neg`, ...
    pub trait_name: String,
    /// The right operand's type (`Self` when the trait has no argument; unused for `Neg`/`Not`).
    pub rhs: Ty,
    pub key: String,
    /// Absolute offset of the method's name.
    pub at: usize,
    /// `impl<T, I: SliceIndex<[T]>> Index<I>` (smallvec, thin-vec): the slice's element type
    /// (`T`, in the impl's parameters). `v[i]` is a `T`, `v[a..b]` a `[T]`; with `impl Deref`,
    /// they index what the type derefs to.
    pub slice_index: Option<Ty>,
}

/// The method of a `std::ops` trait, for the traits CarciniScript overloads.
pub fn op_method(trait_name: &str) -> Option<&'static str> {
    Some(match trait_name {
        "Add" => "add",
        "Sub" => "sub",
        "Mul" => "mul",
        "Div" => "div",
        "Rem" => "rem",
        "BitAnd" => "bitand",
        "BitOr" => "bitor",
        "BitXor" => "bitxor",
        "Shl" => "shl",
        "Shr" => "shr",
        "Neg" => "neg",
        "Not" => "not",
        "AddAssign" => "add_assign",
        "SubAssign" => "sub_assign",
        "MulAssign" => "mul_assign",
        "DivAssign" => "div_assign",
        "RemAssign" => "rem_assign",
        "BitAndAssign" => "bitand_assign",
        "BitOrAssign" => "bitor_assign",
        "BitXorAssign" => "bitxor_assign",
        "ShlAssign" => "shl_assign",
        "ShrAssign" => "shr_assign",
        "Index" => "index",
        "IndexMut" => "index_mut",
        _ => return None,
    })
}

/// One `impl From<X> for Y`: its `from` is the static method `key`.
#[derive(Clone, Debug)]
pub struct FromImpl {
    pub src: Ty,
    pub key: String,
    /// Absolute offset of the `from` function's name.
    pub at: usize,
    /// `impl<S: Into<X>> From<S>`: `src` is `X`, and anything that converts into one fits.
    pub via_into: bool,
    /// `impl<H: AsRef<X>> From<&H>`: `src` is `X`, and a string fits an `X` of bytes (the impl's
    /// `as_ref()` converts it).
    pub via_as_ref: bool,
}

/// What a `Y::from(x)`, `x.into()` or `?` converts with.
#[derive(Clone, Debug)]
pub enum Conv {
    /// Nothing to do in JS (`&str` -> `String`, numeric widening).
    Identity,
    /// `Y.key(x)`.
    From { adt: String, key: String },
    /// An overloaded operator: `lhs.key(rhs)` (or `operand.key()` for `-x` / `!x`).
    Method { key: String },
    /// A user trait method on a built-in type: `$ext$key.prototype.method.call(recv, ..)`.
    Ext { key: String },
    /// A blanket impl's associated function on a type (`i32::make()`):
    /// `$ext$key.f.call(<the type's class>, ..)`.
    ExtDict { key: String, dict: crate::ty::Ty },
    /// `x.try_into()` to an integer type: `κσ.$tryInt(x, bits, signed, big)`.
    TryInt { bits: u32, signed: bool, big: bool },
    /// `x.try_into()` through an `impl TryFrom<X> for Y`: `Y.key(x)` (`try_from`, or
    /// `try_from$1`, .. when `Y` has several).
    TryFrom { adt: String, key: String },
    /// `v.try_into()` from a slice or `Vec` to an array: with the array's length (when the code
    /// around the call writes it), `κσ.$arrayTryFrom(v, len, slice)`; else `Ok` of a copy
    /// (lengths aren't in the types). `owned`: a `Vec`, which is the `Err` on a mismatch.
    TryVec { len: Option<crate::typeck::TryLen>, owned: bool },
    /// `n.try_into()` to a `char`: `κσ.$tryChar(n)`.
    TryChar,
    /// A runtime function of the value (`?` into an `anyhow::Error`: `κσ.$anyhow.from(e)`).
    Wrap { js: String },
    /// Into the type parameter `param` through its `From<src>` bound (`?` in a fn returning
    /// `Result<_, E>` with `E: From<E1>`): `κσ.$tfrom($E, "src", x)`, as `E::from(x)`.
    ParamFrom { param: String, src: String },
}

impl Adts {
    /// A fieldless `Copy` enum (`enum Dir { N, E, S, W }`): one shared, immutable instance per
    /// variant, so reads don't copy it and a `&mut` to one is a cell over its place, as a
    /// number's is. (Not generic, nor with const parameters, whose instances carry their own; nor
    /// an `Iterator`, whose `next` the runtime calls on the value.)
    pub fn is_atom(&self, name: &str) -> bool {
        self.defs.get(name).is_some_and(|d| {
            d.is_enum
                && !d.has_data()
                && !d.variants.is_empty()
                && d.derives("Copy")
                && d.type_params.is_empty()
                && !self.const_params.get(name).is_some_and(|c| !c.is_empty())
                && !self.iter_items.contains_key(name)
        })
    }

    /// `is_atom` of a type.
    pub fn atom_ty(&self, t: &Ty) -> bool {
        matches!(t, Ty::Adt(n, _) if self.is_atom(n))
    }

    pub fn method(&self, ty: &str, name: &str) -> Option<&Method> {
        self.methods.get(ty)?.get(name)
    }

    /// The (trait, method)s some type stores as `Trait$method`, apart from another trait's or an
    /// inherent method of the same name: generic and `dyn` calls go by that name, so every impl
    /// of the trait has it.
    pub fn split_methods(&self) -> std::collections::HashSet<(String, String)> {
        self.methods
            .values()
            .flat_map(|ms| ms.keys())
            .filter_map(|k| {
                let (tr, m) = k.split_once('$')?;
                self.traits
                    .get(tr)
                    .is_some_and(|d| d.methods.iter().any(|x| x.name == m))
                    .then(|| (tr.to_string(), m.to_string()))
            })
            .collect()
    }

    /// The key a method is stored (and emitted) under: its name, except for the `from` of a
    /// `From` impl, whose name is at `at`.
    pub fn method_key(&self, ty: &str, name: &str, at: usize) -> String {
        if name == "from"
            && let Some(i) = self
                .from_impls
                .get(ty)
                .and_then(|v| v.iter().find(|i| i.at == at))
        {
            return i.key.clone();
        }
        if let Some(i) = self
            .op_impls
            .get(ty)
            .and_then(|v| v.iter().find(|i| i.at == at))
        {
            return i.key.clone();
        }
        if name == "fmt" && self.debug_fmt.get(ty) == Some(&at) {
            return "fmt$dbg".into();
        }
        if let Some(k) = self.alt_keys_at.get(&at) {
            return k.clone();
        }
        name.to_string()
    }

    /// What `segs` names: a struct (`Point`, `Self`), a variant (`Shape::Circle`,
    /// `Self::Circle`), or an associated function (`Point::new`). `self_ty` is the type of the
    /// enclosing `impl`.
    pub fn resolve(&self, self_ty: Option<&str>, segs: &[String]) -> Option<Resolved> {
        // `crate::util::Point` / `util::Point` name `Point`.
        let mut skip = 0;
        while skip + 1 < segs.len()
            && (matches!(segs[skip].as_str(), "crate" | "self")
                || self.modules.contains(&segs[skip]))
        {
            skip += 1;
        }
        let mut segs = &segs[skip..];
        // `std::cmp::Reverse(x)` is the built-in `Reverse`, `core::marker::PhantomData` the prelude one.
        if let [std, cmp, rest @ ..] = segs
            && matches!(std.as_str(), "std" | "core")
            && (cmp == "cmp" && rest.first().is_some_and(|r| r == "Reverse")
                || cmp == "marker" && rest.first().is_some_and(|r| r == "PhantomData"))
        {
            segs = rest;
        }
        let ty_name = |s: &str| -> Option<String> {
            if s == "Self" {
                self_ty.map(str::to_string)
            } else {
                self.defs.contains_key(s).then(|| s.to_string())
            }
        };
        match segs {
            [one] => {
                let n = ty_name(one)?;
                (!self.defs[&n].is_enum).then_some(Resolved::Ctor(n, 0))
            }
            [.., t, item] => {
                let n = ty_name(t)?;
                let def = &self.defs[&n];
                if def.is_enum
                    && let Some((i, _)) = def.variant(item)
                {
                    return Some(Resolved::Ctor(n, i));
                }
                Some(Resolved::Assoc(n, item.clone()))
            }
            [] => None,
        }
    }

    /// Display name of a constructor: `Point`, `Shape::Circle`.
    pub fn ctor_name(&self, adt: &str, v: usize) -> String {
        let def = &self.defs[adt];
        if def.is_enum {
            format!("{adt}::{}", def.variants[v].name)
        } else {
            adt.to_string()
        }
    }
}

/// What a path in expression or pattern position names.
pub enum Resolved {
    /// A struct, or an enum variant: (type name, variant index).
    Ctor(String, usize),
    /// An associated function or method: (type name, method name).
    Assoc(String, String),
}

/// The traits named in an item's `#[derive(..)]` attributes, by last path segment.
pub fn derives_of(item: &impl HasAttrs) -> Vec<String> {
    let mut out = Vec::new();
    for attr in item.attrs() {
        let text: String = attr_text(&attr).split_whitespace().collect();
        let Some(inner) = text
            .strip_prefix("#[derive(")
            .and_then(|t| t.strip_suffix(")]"))
        else {
            continue;
        };
        for d in inner.split(',') {
            let d = d.trim();
            if let Some(last) = d.rsplit("::").next().filter(|s| !s.is_empty()) {
                out.push(last.to_string());
            }
        }
    }
    out
}

/// The derives CarciniScript implements.
pub const KNOWN_DERIVES: &[&str] = &[
    "Serialize",
    "Deserialize",
    "Debug",
    "Clone",
    "Copy",
    "PartialEq",
    "Eq",
    "Hash",
    "PartialOrd",
    "Ord",
    "Default",
];

/// `impl Trait for Type`: the trait's last path segment and the type's name.
pub fn impl_parts(imp: &ast::Impl) -> (Option<String>, Option<String>) {
    let name_of = |t: Option<ast::Type>| match t? {
        ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
        _ => None,
    };
    // (`Box<str>`: the built-in type, see `impl_self_name`.)
    let self_name = match imp.self_ty() {
        Some(ast::Type::PathType(p))
            if p.path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|n| matches!(n.text().to_string().as_str(), "Box" | "Rc" | "Arc")) =>
        {
            boxed_builtin(&p)
                .or_else(|| boxed_named(&p, imp))
                .or_else(|| name_of(Some(ast::Type::PathType(p))))
        }
        // (`Pin<Box<Fut>>`: as `Box<Fut>`.)
        Some(ast::Type::PathType(p))
            if p.path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|n| n.text() == "Pin") =>
        {
            boxed_named(&p, imp).or_else(|| name_of(Some(ast::Type::PathType(p))))
        }
        // `impl Debug for dyn Shape`: as `Box<dyn Shape>`'s. So are the methods of `impl dyn Shape`.
        Some(ast::Type::DynTraitType(d))
            if imp.trait_().is_none()
                || name_of(imp.trait_()).is_some_and(|t| DYN_IMPL_TRAITS.contains(&t.as_str())) =>
        {
            dyn_key(&d)
        }
        t => name_of(t),
    };
    (name_of(imp.trait_()), self_name)
}

/// The std traits whose impls for `Box<dyn Tr>` (or `dyn Tr`) are `dyn$Tr`'s (`boxed_named`).
const DYN_IMPL_TRAITS: &[&str] =
    &["From", "Clone", "Debug", "Display", "PartialEq", "Eq", "PartialOrd", "Ord", "Hash"];

/// `dyn$Shape` for `dyn Shape`.
fn dyn_key(d: &ast::DynTraitType) -> Option<String> {
    let b = d.type_bound_list()?.bounds().next()?;
    let ast::Type::PathType(p) = b.ty()? else {
        return None;
    };
    Some(format!("dyn${}", p.path()?.segment()?.name_ref()?.text()))
}

/// The named type in `Box<Shape>` / `Rc<Node>` / `Pin<Box<Fut>>` (a box is its contents in JS,
/// so the impl is the type's), unless it's one of the impl's type parameters (`impl<T> Tr for
/// Box<T>`, see `wrapped_param`).
fn boxed_named(p: &ast::PathType, imp: &ast::Impl) -> Option<String> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let seg = p.path()?.segment()?;
    let ast::GenericArg::TypeArg(a) = seg.generic_arg_list()?.generic_args().next()? else {
        return None;
    };
    // `impl From<Sq> for Box<dyn Shape>`: `dyn$Shape`, a class of its own for the `from`s. So
    // is `impl Clone for Box<dyn Shape>` (`self.clone_box()`), which a derived `Clone` of a
    // struct holding one calls. And `Debug`, `Display`, `PartialEq`, .. for one: `{:?}`, `{}`
    // and `==` on a `dyn Shape` call those rather than the boxed value's own.
    if let Some(ast::Type::DynTraitType(d)) = a.ty()
        && impl_parts_trait(imp).is_some_and(|t| DYN_IMPL_TRAITS.contains(&t.as_str()))
    {
        return dyn_key(&d);
    }
    let ast::Type::PathType(inner) = a.ty()? else {
        return None;
    };
    let n = inner.path()?.segment()?.name_ref()?.text().to_string();
    if matches!(n.as_str(), "Box" | "Rc" | "Arc" | "Pin") {
        return boxed_builtin(&inner).or_else(|| boxed_named(&inner, imp));
    }
    let is_param = imp.generic_param_list().is_some_and(|l| {
        l.generic_params().any(|g| {
            matches!(g, ast::GenericParam::TypeParam(tp) if tp.name().is_some_and(|x| x.text() == n.as_str()))
        })
    });
    (!is_param).then_some(n)
}

/// `fmt::UpperHex` and the other traits behind `{:x}` / `{:X}` / `{:o}` / `{:b}` / `{:e}` /
/// `{:E}`. An impl's `fmt` is the method `fmt$<trait>`.
pub fn is_num_fmt_trait(t: &str) -> bool {
    matches!(t, "LowerHex" | "UpperHex" | "Octal" | "Binary" | "LowerExp" | "UpperExp")
}

/// The trait a `{:x}`-style format kind goes through.
pub fn num_fmt_trait(kind: char) -> &'static str {
    match kind {
        'x' => "LowerHex",
        'X' => "UpperHex",
        'o' => "Octal",
        'b' => "Binary",
        'e' => "LowerExp",
        _ => "UpperExp",
    }
}

/// The trait's name of `impl Trait for ..`.
fn impl_parts_trait(imp: &ast::Impl) -> Option<String> {
    match imp.trait_()? {
        ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
        _ => None,
    }
}

/// The extension key of a built-in type's impls (`ext_key`), or `dyn$Shape` for the `From`
/// impls of `Box<dyn Shape>`.
pub fn ext_key_any(name: &str) -> Option<String> {
    ext_key(name)
        .map(str::to_string)
        .or_else(|| name.starts_with("dyn$").then(|| name.to_string()))
}

/// `impl<T: Bound> Trait for T`: (the trait, `T`, `T`'s bounds from the parameter list and the
/// `where` clause).
pub fn blanket_impl(imp: &ast::Impl) -> Option<(String, String, Vec<String>)> {
    let b = blanket_parts(imp)?;
    // (`impl<T: Tr> Tr for &T` is no blanket impl: it forwards, see `forwarding_impl`.)
    if b.2.contains(&b.0) && wrapped_param(imp).is_some() {
        return None;
    }
    Some(b)
}

pub fn blanket_parts(imp: &ast::Impl) -> Option<(String, String, Vec<String>)> {
    let (Some(tr), self_name) = impl_parts(imp) else {
        return None;
    };
    // (`for &T`, `for &mut I`, `for Box<T>`: references and boxes are erased in JS.)
    let self_name = match self_name {
        Some(n) if !matches!(n.as_str(), "Box" | "Rc" | "Arc") => n,
        _ => wrapped_param(imp)?,
    };
    let tp = imp
        .generic_param_list()?
        .generic_params()
        .find_map(|p| match p {
            ast::GenericParam::TypeParam(tp)
                if tp.name().is_some_and(|n| n.text() == self_name.as_str()) =>
            {
                Some(tp)
            }
            _ => None,
        })?;
    // (`impl<T> Trait for T` through a reference too, `for &T`. `?Sized` asks for nothing.)
    let names = |l: ast::TypeBoundList| -> Vec<String> {
        l.bounds()
            .filter(|b| b.question_mark_token().is_none())
            .filter_map(|b| match b.ty()? {
                ast::Type::PathType(p) => Some(p.path()?.segment()?.name_ref()?.text().to_string()),
                _ => None,
            })
            .collect()
    };
    let mut bounds: Vec<String> = tp.type_bound_list().map(names).unwrap_or_default();
    if let Some(wc) = imp.where_clause() {
        for pred in wc.predicates() {
            if let Some(ast::Type::PathType(pt)) = pred.ty()
                && pt
                    .path()
                    .and_then(|p| p.as_single_name_ref())
                    .is_some_and(|n| n.text() == self_name.as_str())
                && let Some(l) = pred.type_bound_list()
            {
                bounds.extend(names(l));
            }
        }
    }
    Some((tr, self_name, bounds))
}

/// `impl<T> Tr for &T` / `&mut T` / `Box<T>` / `Rc<T>` / `Arc<T>`: `T`, a type parameter of the
/// impl (or `dyn Tr` for `Box<dyn Tr>`).
fn wrapped_param(imp: &ast::Impl) -> Option<String> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let mut t = imp.self_ty()?;
    let mut wrapped = false;
    loop {
        t = match t {
            ast::Type::RefType(r) => r.ty()?,
            ast::Type::PathType(ref p)
                if p.path()?.segment()?.name_ref().is_some_and(|n| {
                    matches!(n.text().to_string().as_str(), "Box" | "Rc" | "Arc")
                }) =>
            {
                let args: Vec<ast::GenericArg> = p
                    .path()?
                    .segment()?
                    .generic_arg_list()?
                    .generic_args()
                    .collect();
                match args.as_slice() {
                    [ast::GenericArg::TypeArg(ta)] => ta.ty()?,
                    _ => return None,
                }
            }
            ast::Type::PathType(p) if wrapped => {
                let n = p.path()?.as_single_name_ref()?.text().to_string();
                let is_param = imp.generic_param_list()?.generic_params().any(|g| {
                    matches!(g, ast::GenericParam::TypeParam(tp)
                        if tp.name().is_some_and(|x| x.text() == n.as_str()))
                });
                return is_param.then_some(n);
            }
            // (`impl Tr for Box<dyn Tr>`: "dyn Tr".)
            ast::Type::DynTraitType(d) if wrapped => {
                let b = d.type_bound_list()?.bounds().next()?;
                let ast::Type::PathType(p) = b.ty()? else {
                    return None;
                };
                return Some(format!("dyn {}", p.path()?.segment()?.name_ref()?.text()));
            }
            _ => return None,
        };
        wrapped = true;
    }
}

/// `impl<T: Tr + ?Sized> Tr for &T { fn f(&self) { (**self).f() } }` (or for `&mut T`,
/// `Box<T>`): every method hands the call on to `T`'s impl. References and boxes are erased in
/// JS, so a value of `&T` already is a `T` with that impl: the impl is left out.
fn forwarding_impl(imp: &ast::Impl) -> bool {
    if !wrapping_impl(imp) {
        return false;
    }
    let Some(items) = imp.assoc_item_list() else {
        return true;
    };
    items.assoc_items().all(|item| match item {
        ast::AssocItem::Fn(f) => forwards(&f),
        ast::AssocItem::TypeAlias(_) | ast::AssocItem::Const(_) => true,
        ast::AssocItem::MacroCall(_) => false,
    })
}

/// `impl<T: Tr> Tr for &T` (or `&mut T`, `Box<T>`, ..): the trait for a wrapper of `T` given
/// `T`'s impl of it.
pub fn wrapping_impl(imp: &ast::Impl) -> bool {
    match wrapped_param(imp) {
        Some(d) if d.starts_with("dyn ") => impl_parts(imp).0.is_some_and(|tr| d[4..] == tr),
        Some(_) => blanket_parts(imp).is_some_and(|(tr, _, bounds)| bounds.contains(&tr)),
        None => false,
    }
}

/// `Self::new` / `Box::new` / `Rc::new` / `Arc::new` / `Pin::new` (the path, as a callee or a
/// function value): a constructor of a wrapper that is erased in JS.
fn wrapper_new(e: Option<ast::Expr>) -> Option<()> {
    let mut e = e?;
    while let ast::Expr::ParenExpr(p) = e {
        e = p.expr()?;
    }
    let ast::Expr::PathExpr(p) = e else {
        return None;
    };
    let path = p.path()?;
    let q = path.qualifier()?.segment()?.syntax().text().to_string();
    (path.segment()?.syntax().text() == "new"
        && matches!(q.as_str(), "Self" | "Box" | "Rc" | "Arc" | "Pin"))
    .then_some(())
}

/// `e` through parentheses, `&`, `*` and the views of a `String` or `Vec` that are the same
/// value in JS (`self.as_str()`, `(*self).as_ref()`, `&self[..]`).
pub(crate) fn strip_views(mut e: ast::Expr) -> Option<ast::Expr> {
    use ra_ap_syntax::ast::HasArgList;
    loop {
        e = match e {
            ast::Expr::ParenExpr(p) => p.expr()?,
            ast::Expr::RefExpr(r) => r.expr()?,
            ast::Expr::PrefixExpr(p) if p.op_kind() == Some(ast::UnaryOp::Deref) => p.expr()?,
            ast::Expr::MethodCallExpr(m)
                if m.arg_list().is_some_and(|l| l.args().next().is_none())
                    && m.name_ref().is_some_and(|n| {
                        matches!(
                            n.text().to_string().as_str(),
                            "as_ref"
                                | "as_mut"
                                | "deref"
                                | "deref_mut"
                                | "borrow"
                                | "borrow_mut"
                                | "as_str"
                                | "as_mut_str"
                                | "as_slice"
                                | "as_mut_slice"
                        )
                    }) =>
            {
                m.receiver()?
            }
            // (`Self::new(x)` / `Box::new(x)` / `Pin::new(x)` in an impl for a box or pointer:
            // `x`, the box being erased.)
            ast::Expr::CallExpr(c) if wrapper_new(c.expr()).is_some() => {
                let mut args = c.arg_list()?.args();
                match (args.next(), args.next()) {
                    (Some(a), None) => a,
                    _ => return Some(ast::Expr::CallExpr(c)),
                }
            }
            // (`Borrow::<T>::borrow(self)`, `AsRef::as_ref(self)`: the views above as paths.)
            ast::Expr::CallExpr(c)
                if matches!(c.expr(), Some(ast::Expr::PathExpr(p)) if p.path().and_then(|p| p.segment()).and_then(|s| s.name_ref()).is_some_and(|n| matches!(n.text().to_string().as_str(), "as_ref" | "as_mut" | "borrow" | "borrow_mut" | "deref" | "deref_mut"))) =>
            {
                let mut args = c.arg_list()?.args();
                match (args.next(), args.next()) {
                    (Some(a), None) => a,
                    _ => return Some(ast::Expr::CallExpr(c)),
                }
            }
            // (`r.map(Self::new)`: `r`.)
            ast::Expr::MethodCallExpr(m)
                if m.name_ref().is_some_and(|n| n.text() == "map")
                    && m.arg_list().is_some_and(|l| {
                        let mut args = l.args();
                        matches!((args.next(), args.next()), (Some(a), None) if wrapper_new(Some(a.clone())).is_some())
                    }) =>
            {
                m.receiver()?
            }
            // (`self[..]`: a `String`'s or `Vec`'s whole slice.)
            ast::Expr::IndexExpr(i)
                if matches!(i.index(), Some(ast::Expr::RangeExpr(r))
                    if ast::RangeItem::start(&r).is_none() && ast::RangeItem::end(&r).is_none()) =>
            {
                i.base()?
            }
            // (`self as &[_]`: an array as its slice, the same value.)
            ast::Expr::CastExpr(c) if matches!(c.ty(), Some(ast::Type::RefType(_))) => c.expr()?,
            other => return Some(other),
        };
    }
}

/// `f`'s body as its tokens, with each view of `self` (`self.as_str()`, `(*self).as_ref()`,
/// `&self[..]`) read as `self`: the same for `impl Tr for str` and `impl Tr for String` when they
/// do the same thing.
fn body_shape(f: &ast::Fn) -> Option<String> {
    fn walk(n: &ra_ap_syntax::SyntaxNode, out: &mut String) {
        for el in n.children_with_tokens() {
            match el {
                ra_ap_syntax::NodeOrToken::Token(t) => {
                    if !t.kind().is_trivia() {
                        out.push_str(t.text());
                        out.push(' ');
                    }
                }
                ra_ap_syntax::NodeOrToken::Node(c) => {
                    let is_self = ast::Expr::cast(c.clone())
                        .and_then(strip_views)
                        .is_some_and(|e| matches!(&e, ast::Expr::PathExpr(p) if p.syntax().text() == "self"));
                    if is_self {
                        out.push_str("self ");
                    } else {
                        walk(&c, out);
                    }
                }
            }
        }
    }
    let mut out = String::new();
    walk(f.body()?.syntax(), &mut out);
    Some(out)
}

/// Whether `f`'s body is just the same method of what `self` points at, with `f`'s parameters:
/// `(**self).f(a, b)`, `T::f(self, a)`, `Tr::f(&**self, a)`.
pub(crate) fn forwards(f: &ast::Fn) -> bool {
    use ra_ap_syntax::ast::HasArgList;
    let path_name = |e: ast::Expr| -> Option<String> {
        match strip_views(e)? {
            ast::Expr::PathExpr(p) => Some(p.path()?.as_single_name_ref()?.text().to_string()),
            _ => None,
        }
    };
    let Some(name) = f.name().map(|n| n.text().to_string()) else {
        return false;
    };
    let Some(pl) = f.param_list() else {
        return false;
    };
    let params: Vec<String> = pl
        .params()
        .map(|p| match p.pat() {
            Some(ast::Pat::IdentPat(ip)) => ip.name().map(|n| n.text().to_string()),
            _ => None,
        })
        .collect::<Option<_>>()
        .unwrap_or_else(|| vec![String::new()]);
    // (`self.clone().f()` with `f(self)`: the value `self` points at, by value.)
    let by_value = pl.self_param().is_some_and(|s| s.amp_token().is_none());
    let by_value_clone = |e: ast::Expr| -> ast::Expr {
        if let (true, Some(ast::Expr::MethodCallExpr(m))) = (by_value, strip_views(e.clone()))
            && m.name_ref().is_some_and(|n| n.text() == "clone")
            && m.arg_list().is_some_and(|l| l.args().next().is_none())
            && let Some(r) = m.receiver()
        {
            return r;
        }
        e
    };
    let Some(body) = f.body().and_then(|b| b.stmt_list()) else {
        return false;
    };
    // (The call is the tail, or the only statement: `(**self).consume(buf);`.)
    let stmts: Vec<ast::Stmt> = body.statements().collect();
    let tail = match (body.tail_expr(), stmts.as_slice()) {
        (Some(t), []) => t,
        (None, [ast::Stmt::ExprStmt(s)]) => match s.expr() {
            Some(e) => e,
            None => return false,
        },
        _ => return false,
    };
    // (Through parentheses and `unsafe { .. }`.)
    let mut tail = tail;
    loop {
        tail = match tail {
            ast::Expr::ParenExpr(p) => match p.expr() {
                Some(e) => e,
                None => return false,
            },
            ast::Expr::BlockExpr(b)
                if b.label().is_none()
                    && matches!(
                        b.modifier(),
                        None | Some(ast::BlockModifier::Unsafe(_) | ast::BlockModifier::Const(_))
                    )
                    && b.stmt_list()
                        .is_some_and(|l| l.statements().next().is_none()) =>
            {
                match b.stmt_list().and_then(|l| l.tail_expr()) {
                    Some(e) => e,
                    None => return false,
                }
            }
            _ => break,
        };
    }
    // (Through `Self::new(..)` / `.map(Self::new)`: `Box<T>`'s `parse()` is `T`'s.)
    let Some(tail) = strip_views(tail) else {
        return false;
    };
    let (callee, recv, args): (String, Option<ast::Expr>, Vec<ast::Expr>) = match tail {
        ast::Expr::MethodCallExpr(m) => {
            if pl.self_param().is_none() {
                return false;
            }
            let Some(n) = m.name_ref() else { return false };
            (
                n.text().to_string(),
                m.receiver(),
                m.arg_list().into_iter().flat_map(|l| l.args()).collect(),
            )
        }
        ast::Expr::CallExpr(c) => {
            let Some(ast::Expr::PathExpr(p)) = c.expr() else {
                return false;
            };
            let Some(n) = p
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
            else {
                return false;
            };
            let mut args = c.arg_list().into_iter().flat_map(|l| l.args());
            let recv = if pl.self_param().is_some() {
                args.next()
            } else {
                None
            };
            (n.text().to_string(), recv, args.collect())
        }
        _ => return false,
    };
    callee == name
        && (pl.self_param().is_none() || recv.map(by_value_clone).and_then(path_name).as_deref() == Some("self"))
        && args.len() == params.len()
        && args
            .into_iter()
            .zip(&params)
            .all(|(a, p)| path_name(a).as_deref() == Some(p.as_str()))
}

thread_local! {
    /// Compiling a test build (`compile_tests`, like `rustc --test`).
    static TEST_BUILD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether this is a test build: `cfg(test)` is on and `#[test]` functions are compiled.
pub fn test_build() -> bool {
    TEST_BUILD.with(|t| t.get())
}

/// `f()` as a test build (`on`) or not.
pub fn with_test_build<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = TEST_BUILD.with(|t| t.replace(on));
    let r = f();
    TEST_BUILD.with(|t| t.set(was));
    r
}

/// Whether `filename` is under the top-level `tests/` folder: built as a test build, as Cargo
/// builds its `tests/*.rs` (`run tests/solver.rs` runs the tests in it).
pub fn is_tests_path(filename: &str) -> bool {
    filename.trim_start_matches('/').starts_with("tests/")
}

/// Whether `src` may have code only a test build compiles.
pub fn has_test_code(src: &str) -> bool {
    src.contains("#[test]") || src.contains("cfg(test)") || src.contains("#[tokio::test")
}

/// Whether the token at `offset` in `file` (parsed as written) is in code only a test build
/// compiles. False in a test build, where all of it is.
pub fn test_code_at(file: &ast::SourceFile, offset: usize) -> bool {
    // (A diagnostic past the end of the file, from a prelude, is in no test item.)
    let Ok(at) = u32::try_from(offset) else {
        return false;
    };
    if file.syntax().text_range().end() < at.into() {
        return false;
    }
    file.syntax()
        .token_at_offset(at.into())
        .left_biased()
        .and_then(|t| t.parent())
        .is_some_and(|n| test_only(&n))
}

/// Whether `f` is a test: `#[test]`.
pub fn is_test_fn(f: &ast::Fn) -> bool {
    f.attrs().any(|a| {
        let text: String = a.syntax().text().to_string().split_whitespace().collect();
        text == "#[test]" || text.starts_with("#[tokio::test")
    })
}

/// Whether `node` is (inside) an item that only exists in test builds: `#[cfg(test)]` or
/// `#[test]`. Like `rustc` without `--test`, the compiler leaves those out, except in a test
/// build.
pub fn test_only(node: &ra_ap_syntax::SyntaxNode) -> bool {
    if test_build() {
        return false;
    }
    node.ancestors().filter_map(ast::Item::cast).any(|item| {
        let attrs: Vec<ast::Attr> = match &item {
            ast::Item::Fn(f) => f.attrs().collect(),
            ast::Item::Module(m) => m.attrs().collect(),
            ast::Item::Impl(i) => i.attrs().collect(),
            ast::Item::Struct(s) => s.attrs().collect(),
            ast::Item::Enum(e) => e.attrs().collect(),
            ast::Item::Use(u) => u.attrs().collect(),
            ast::Item::Const(k) => k.attrs().collect(),
            _ => return false,
        };
        attrs.iter().any(|a| {
            let text: String = a.syntax().text().to_string().split_whitespace().collect();
            text == "#[test]" || text == "#[cfg(test)]" || text.starts_with("#[tokio::test")
        })
    })
}

/// The file's items, plus items declared inside function bodies (`fn main() { fn helper() {} }`).
/// Nested items can't use the function's locals, so they behave like top-level ones. Memoized
/// per file: the checker and codegen ask many times.
pub fn all_items(file: &ast::SourceFile) -> Vec<ast::Item> {
    thread_local! {
        static LAST: std::cell::RefCell<Option<(ra_ap_syntax::SyntaxNode, bool, Vec<ast::Item>)>> =
            const { std::cell::RefCell::new(None) };
    }
    LAST.with(|last| {
        // (Keyed by the build too: a test build keeps the `#[test]` items a normal one drops.)
        if let Some((node, test, items)) = &*last.borrow()
            && node == file.syntax()
            && *test == test_build()
        {
            return items.clone();
        }
        let items: Vec<ast::Item> = file
            .syntax()
            .descendants()
            .filter(|n| {
                n.parent().is_some_and(|p| {
                    matches!(p.kind(), SyntaxKind::SOURCE_FILE | SyntaxKind::STMT_LIST)
                })
            })
            .filter(|n| !test_only(n))
            .filter_map(ast::Item::cast)
            .collect();
        // `impl<T: Tr> Tr for &T` handing every call on to `T`'s impl: nothing to do in JS. (A
        // default method it leaves to the trait while `T`'s impl overrides it runs `T`'s
        // override: `&x` is `x`.)
        let items: Vec<ast::Item> = items
            .into_iter()
            .filter(|i| !matches!(i, ast::Item::Impl(imp) if forwarding_impl(imp)))
            .collect();
        // `impl Tr for String` next to `impl Tr for str` (or `Vec<T>` next to `[T]`): one type in
        // JS, so the borrowed type's impl serves and the owned one goes when it hands each call
        // on to it (`self.as_str().f()`). (One that doesn't stays, and the checker reports the
        // two impls.)
        let twin = |imp: &ast::Impl| -> Option<(String, bool)> {
            let tr = imp.trait_()?.syntax().text().to_string();
            let mut t = imp.self_ty()?;
            while let ast::Type::RefType(r) = t {
                t = r.ty()?;
            }
            let owned = match &t {
                ast::Type::PathType(p) => {
                    let n = p.path()?.segment()?.name_ref()?.text().to_string();
                    match n.as_str() {
                        "String" | "Vec" => true,
                        "str" => false,
                        _ => return None,
                    }
                }
                ast::Type::SliceType(_) | ast::Type::ArrayType(_) => false,
                _ => return None,
            };
            let kind = match &t {
                ast::Type::PathType(p)
                    if p.syntax().text().to_string().strip_prefix("Vec").is_some_and(|r| r.is_empty() || r.starts_with('<')) =>
                {
                    "seq"
                }
                ast::Type::SliceType(_) | ast::Type::ArrayType(_) => "seq",
                _ => "str",
            };
            Some((format!("{tr}:{kind}"), owned))
        };
        let borrowed: Vec<(String, ast::Impl)> = items
            .iter()
            .filter_map(|i| match i {
                ast::Item::Impl(imp) => twin(imp)
                    .filter(|(_, owned)| !owned)
                    .map(|(k, _)| (k, imp.clone())),
                _ => None,
            })
            .collect();
        // (Or does what the borrowed one's method of that name does: `fn as_body(&mut self) {
        // .. (*self).as_ref() .. }` in both.)
        let same_as = |f: &ast::Fn, twin: &ast::Impl| -> bool {
            let name = f.name().map(|n| n.text().to_string());
            twin.assoc_item_list()
                .into_iter()
                .flat_map(|l| l.assoc_items())
                .find_map(|item| match item {
                    ast::AssocItem::Fn(g) if g.name().map(|n| n.text().to_string()) == name => {
                        Some(g)
                    }
                    _ => None,
                })
                .is_some_and(|g| body_shape(&g).is_some_and(|b| Some(b) == body_shape(f)))
        };
        let items: Vec<ast::Item> = items
            .into_iter()
            .filter(|i| match i {
                ast::Item::Impl(imp) => {
                    let twin_of = twin(imp)
                        .filter(|(_, owned)| *owned)
                        .and_then(|(k, _)| borrowed.iter().find(|(b, _)| *b == k))
                        .map(|(_, t)| t);
                    !(twin_of.is_some()
                        && imp
                            .assoc_item_list()
                            .into_iter()
                            .flat_map(|l| l.assoc_items())
                            .all(|item| match item {
                                ast::AssocItem::Fn(f) => {
                                    forwards(&f) || twin_of.is_some_and(|t| same_as(&f, t))
                                }
                                ast::AssocItem::TypeAlias(_) | ast::AssocItem::Const(_) => true,
                                ast::AssocItem::MacroCall(_) => false,
                            }))
                }
                _ => true,
            })
            .collect();
        // Impls for types that are one type in JS (`[T; N]` and `[T]`, `X` and `&X`) that repeat or
        // hand on to another impl of their trait: that one serves.
        let items = crate::erased_twins::drop_erased_twins(items);
        *last.borrow_mut() = Some((file.syntax().clone(), test_build(), items.clone()));
        items
    })
}

/// How to read the const parameter `n` back from a value of type `ty` at run time: a JS suffix
/// for the value's expression (`?.length` for `[T; N]`, `?.[0]?.length` for `[[T; N]; M]`,
/// `?.$N` for a struct `Buf<N>`). None when the type doesn't hold it.
pub fn const_path(ty: &ast::Type, n: &str, adts: &Adts) -> Option<String> {
    use ra_ap_syntax::ast::HasGenericArgs;
    match ty {
        ast::Type::RefType(r) => const_path(&r.ty()?, n, adts),
        ast::Type::ParenType(p) => const_path(&p.ty()?, n, adts),
        ast::Type::ArrayType(a) => {
            if a.const_arg()
                .and_then(|c| c.expr())
                .is_some_and(|e| names_const(&e, n))
            {
                return Some("?.length".into());
            }
            Some(format!("?.[0]{}", const_path(&a.ty()?, n, adts)?))
        }
        ast::Type::SliceType(s) => Some(format!("?.[0]{}", const_path(&s.ty()?, n, adts)?)),
        ast::Type::TupleType(t) => t
            .fields()
            .enumerate()
            .find_map(|(i, f)| Some(format!("?.[{i}]{}", const_path(&f, n, adts)?))),
        ast::Type::PathType(p) => {
            let seg = p.path()?.segment()?;
            let name = seg.name_ref()?.text().to_string();
            let args: Vec<ast::GenericArg> = seg
                .generic_arg_list()
                .into_iter()
                .flat_map(|l| l.generic_args())
                .filter(|g| !matches!(g, ast::GenericArg::LifetimeArg(_)))
                .collect();
            let inner = |g: &ast::GenericArg| match g {
                ast::GenericArg::TypeArg(t) => const_path(&t.ty()?, n, adts),
                _ => None,
            };
            if let Some(cps) = adts.const_params.get(&name) {
                let def = adts.defs.get(&name)?;
                return args.iter().enumerate().find_map(|(i, g)| {
                    let pn = def.type_params.get(i)?;
                    (cps.iter().any(|c| &c.name == pn) && generic_arg_names(g, n))
                        .then(|| format!("?.${pn}"))
                });
            }
            match name.as_str() {
                // (Erased: the value itself, or null.)
                "Box" | "Rc" | "Arc" | "Option" => args.iter().find_map(inner),
                "Vec" => Some(format!("?.[0]{}", args.iter().find_map(inner)?)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether a const argument is just the const parameter `n` (`N` or `{ N }`).
pub fn names_const(e: &ast::Expr, n: &str) -> bool {
    match e {
        ast::Expr::PathExpr(p) => p
            .path()
            .and_then(|p| p.as_single_name_ref())
            .is_some_and(|x| x.text() == n),
        ast::Expr::BlockExpr(b) if b.statements().next().is_none() => {
            b.tail_expr().is_some_and(|t| names_const(&t, n))
        }
        _ => false,
    }
}

/// Whether a generic argument is the const parameter `n` (`Buf<N>` parses `N` as a type).
pub fn generic_arg_names(g: &ast::GenericArg, n: &str) -> bool {
    match g {
        ast::GenericArg::TypeArg(t) => matches!(t.ty(), Some(ast::Type::PathType(p))
            if p.path().and_then(|p| p.as_single_name_ref()).is_some_and(|x| x.text() == n)),
        ast::GenericArg::ConstArg(c) => c.expr().is_some_and(|e| names_const(&e, n)),
        _ => false,
    }
}

/// An attribute's text without its comments (`#[derive(Debug, Clone /* , Copy */)]`).
pub fn attr_text(a: &ast::Attr) -> String {
    a.syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| t.kind() != SyntaxKind::COMMENT)
        .map(|t| t.text().to_string())
        .collect()
}

/// The position of the impl's type parameter `param` among its self type's generic arguments
/// (`impl<T> Tr for Wrapping<T>`: `T` is 0).
pub fn impl_type_param_pos(imp: &ast::Impl, param: &str) -> Option<usize> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let declared = imp.generic_param_list()?.generic_params().any(|p| match p {
        ast::GenericParam::TypeParam(tp) => tp.name().is_some_and(|n| n.text() == param),
        _ => false,
    });
    if !declared {
        return None;
    }
    let ast::Type::PathType(p) = imp.self_ty()? else {
        return None;
    };
    p.path()?
        .segment()?
        .generic_arg_list()?
        .generic_args()
        .position(|a| a.syntax().text() == param)
}

/// `impl<T: Tr + ?Sized> Tr for &T` (or `&mut T`, `Box<T>`) whose methods do more than hand each
/// call on to `T`'s: its class's key (`Tr$ref`, `Tr$refmut`, `Tr$box`) and `T`. A generic call
/// whose `T` is a reference (`g(&x)` for `fn g<T: Tr>(t: T)`) reaches it by the class it passes
/// (`κσ.$wrapT("ref", ..)`); references and boxes are erased otherwise.
pub fn wrapper_impl(imp: &ast::Impl) -> Option<(String, String)> {
    // (`impl Tr for Box<str>` next to `impl Tr for String`: likewise, see `boxed_beside_own`.)
    if let Some(kind) = boxed_beside_own(imp) {
        return Some((format!("{}${kind}", impl_parts(imp).0?), String::new()));
    }
    if !wrapping_impl(imp) || forwarding_impl(imp) {
        return None;
    }
    let p = wrapped_param(imp)?;
    if p.starts_with("dyn ") {
        return None;
    }
    let tr = impl_parts(imp).0?;
    let kind = match imp.self_ty()? {
        ast::Type::RefType(r) if r.mut_token().is_some() => "refmut",
        ast::Type::RefType(_) => "ref",
        // (`Box<T>`, `Rc<T>` and `Arc<T>` each their own: `impl<T: Tr> Tr for Rc<T>` next to
        // `Box<T>`'s, told apart by the class a caller passes.)
        ast::Type::PathType(p) => wrapper_kind(&p.path()?.segment()?.name_ref()?.text())?,
        _ => return None,
    };
    Some((format!("{tr}${kind}"), p))
}

/// `impl Inv for &f32` / `impl Target for &mut String`: a trait impl for a reference to a concrete
/// built-in type (not a wrapper of a type parameter, see `wrapper_impl`), which is that type in
/// JS. Its methods go under `m$ref` / `m$refmut` next to the type's own impl's (see
/// `Checker::pick_ref_impl`). "ref" or "refmut".
pub fn concrete_ref_impl(imp: &ast::Impl) -> Option<&'static str> {
    imp.trait_()?;
    let ast::Type::RefType(r) = imp.self_ty()? else {
        return None;
    };
    // (`impl<T> Tr for &T` next to `impl<T> Tr for &mut T`: blankets told apart by the
    // receiver's reference.)
    if !wrapping_impl(imp) && ref_mut_blanket_twin(imp) {
        return Some(if r.mut_token().is_some() { "refmut" } else { "ref" });
    }
    if wrapped_param(imp).is_some() {
        return None;
    }
    let ast::Type::PathType(p) = r.ty()? else {
        return None;
    };
    let n = p.path()?.segment()?.name_ref()?.text().to_string();
    let kind = if r.mut_token().is_some() { "refmut" } else { "ref" };
    // (`impl Tr for &A` next to `impl Tr for A`, for a trait of the file: likewise, see
    // `ref_beside_own`.)
    if ext_key(&n).is_none() && ref_beside_own(imp, &n) {
        return Some(kind);
    }
    // (`impl Tr for &str` is `str`'s impl.)
    if n == "str" || !matches!(ext_key(&n)?, "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" | "i128" | "u128" | "f32" | "f64" | "bool" | "char" | "String") {
        return None;
    }
    Some(kind)
}

/// `impl Tr for Box<str>` (or `Rc<X>` / `Arc<X>` of a type that isn't a parameter) with a sibling
/// impl of `Tr` for what is the same type in JS (`String`, `str`; `PathBuf` for `Box<Path>`;
/// `[T]` for `Box<[T]>`): its kind (`box`, `rc`, `arc`), so it is a wrapper's class of its own
/// (`Tr$box`), reached as `wrapper_impl`'s are.
fn boxed_beside_own(imp: &ast::Impl) -> Option<&'static str> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let ast::Type::PathType(p) = imp.self_ty()? else {
        return None;
    };
    let seg = p.path()?.segment()?;
    let kind = wrapper_kind(&seg.name_ref()?.text())?;
    let [ast::GenericArg::TypeArg(a)] = &seg.generic_arg_list()?.generic_args().collect::<Vec<_>>()[..] else {
        return None;
    };
    let inner = a.ty()?;
    // (Its class in JS: `str` / `String` alike, `Path` / `PathBuf`, slices / arrays / `Vec`.)
    fn class(t: &ast::Type) -> Option<String> {
        Some(match t {
            ast::Type::RefType(r) => return class(&r.ty()?),
            ast::Type::SliceType(_) | ast::Type::ArrayType(_) => "Vec".into(),
            ast::Type::PathType(p) => match p.path()?.segment()?.name_ref()?.text().to_string().as_str() {
                "str" | "String" => "String".into(),
                "Path" | "PathBuf" => "PathBuf".into(),
                "Vec" => "Vec".into(),
                n => n.to_string(),
            },
            _ => return None,
        })
    }
    let c = class(&inner)?;
    if let ast::Type::PathType(ip) = &inner
        && let Some(n) = ip.path().and_then(|p| p.as_single_name_ref())
        && imp
            .generic_param_list()
            .is_some_and(|l| l.generic_params().any(|g| matches!(g, ast::GenericParam::TypeParam(tp) if tp.name().is_some_and(|x| x.text() == n.text()))))
    {
        return None;
    }
    let tr = impl_parts(imp).0?;
    let parent = imp.syntax().parent()?;
    // (Only one such box of this kind per trait: `Box<str>` and `Box<Path>` would be one class.)
    let boxes = parent
        .children()
        .filter_map(ast::Impl::cast)
        .filter(|o| {
            impl_parts(o).0.as_deref() == Some(tr.as_str())
                && matches!(o.self_ty(), Some(ast::Type::PathType(q))
                    if q.path().and_then(|p| p.segment()).and_then(|s| s.name_ref()).and_then(|n| wrapper_kind(&n.text())) == Some(kind)
                        && wrapped_param(o).is_none())
        })
        .count();
    if boxes > 1 {
        return None;
    }
    parent
        .children()
        .filter_map(ast::Impl::cast)
        .any(|o| {
            o.syntax() != imp.syntax()
                && impl_parts(&o).0.as_deref() == Some(tr.as_str())
                && o.self_ty().and_then(|t| class(&t)).as_deref() == Some(c.as_str())
                && !matches!(o.self_ty(), Some(ast::Type::PathType(q)) if q.path().and_then(|p| p.segment()).and_then(|s| s.name_ref()).is_some_and(|n| wrapper_kind(&n.text()).is_some()))
        })
        .then_some(kind)
}

/// Whether `imp` is `impl<T> Tr for &T` (or `&mut T`) with a sibling impl of `Tr` for the other
/// kind of reference to a parameter of its own: two blankets one type in JS.
fn ref_mut_blanket_twin(imp: &ast::Impl) -> bool {
    // (The reference's mutability, when the self type is a reference to a bare parameter.)
    let ref_to_param = |i: &ast::Impl| -> Option<bool> {
        let ast::Type::RefType(r) = i.self_ty()? else {
            return None;
        };
        let ast::Type::PathType(p) = r.ty()? else {
            return None;
        };
        let n = p.path()?.as_single_name_ref()?.text().to_string();
        let is_param = i.generic_param_list()?.generic_params().any(|g| {
            matches!(g, ast::GenericParam::TypeParam(tp) if tp.name().is_some_and(|x| x.text() == n.as_str()))
        });
        is_param.then_some(r.mut_token().is_some())
    };
    let trait_name = |i: &ast::Impl| match i.trait_() {
        Some(ast::Type::PathType(p)) => p.path().and_then(|p| p.segment()).and_then(|s| s.name_ref()).map(|n| n.text().to_string()),
        _ => None,
    };
    let (Some(m), Some(tr), Some(parent)) = (ref_to_param(imp), trait_name(imp), imp.syntax().parent()) else {
        return false;
    };
    // (Twins with the same items are one impl here: `erased_twins` keeps the first.)
    let items = |i: &ast::Impl| {
        i.assoc_item_list()
            .map(|l| l.syntax().text().to_string().chars().filter(|c| !c.is_whitespace()).collect::<String>())
    };
    parent.children().filter_map(ast::Impl::cast).any(|o| {
        o.syntax() != imp.syntax()
            && trait_name(&o).as_deref() == Some(tr.as_str())
            && ref_to_param(&o) == Some(!m)
            && items(&o) != items(imp)
    })
}

/// Whether `imp`, an impl of a trait the file declares for `&n` (or `&mut n`), has a sibling
/// impl of that trait for `n` itself: two impls rustc keeps apart by the receiver's references.
fn ref_beside_own(imp: &ast::Impl, n: &str) -> bool {
    let last = |t: Option<ast::Type>| match t {
        Some(ast::Type::PathType(p)) => p.path().and_then(|p| p.segment()).and_then(|s| s.name_ref()).map(|n| n.text().to_string()),
        _ => None,
    };
    let Some(tr) = last(imp.trait_()) else {
        return false;
    };
    let Some(parent) = imp.syntax().parent() else {
        return false;
    };
    let root = imp.syntax().ancestors().last().unwrap_or_else(|| parent.clone());
    let declared = root
        .descendants()
        .filter_map(ast::Trait::cast)
        .any(|t| t.name().is_some_and(|x| x.text() == tr.as_str()));
    declared
        && parent.children().filter_map(ast::Impl::cast).any(|o| {
            o.syntax() != imp.syntax()
                && last(o.trait_()).as_deref() == Some(tr.as_str())
                && last(o.self_ty()).as_deref() == Some(n)
        })
}

/// The wrapper kind a `Box` / `Rc` / `Arc` is (`Tr$box`, `Tr$rc`, `Tr$arc`).
pub fn wrapper_kind(name: &str) -> Option<&'static str> {
    Some(match name {
        "Box" => "box",
        "Rc" => "rc",
        "Arc" => "arc",
        _ => return None,
    })
}

/// Whether `key` is a `wrapper_impl`'s class key.
pub fn is_wrapper_key(key: &str) -> bool {
    ["$ref", "$refmut", "$box", "$rc", "$arc"].iter().any(|k| key.ends_with(k))
}

/// What a value of `t` looks like at run time, for telling a generic trait's impls apart by
/// their arguments (`κσ.$argAlt`): None when it could be anything a sibling impl takes.
fn run_kind(adts: &Adts, t: &Ty) -> Option<String> {
    Some(match t {
        Ty::Int(_) | Ty::Float { .. } | Ty::IntLit => "num".into(),
        Ty::Str | Ty::Char => "str".into(),
        Ty::Bool => "bool".into(),
        Ty::Vec(_) => "array".into(),
        Ty::Tuple(es) if !es.is_empty() => {
            let ks: Vec<String> = es
                .iter()
                .map(|e| run_kind(adts, e).unwrap_or_else(|| "_".into()))
                .collect();
            format!("({})", ks.join(","))
        }
        // (A struct is an instance of its class; a field-less enum is a number.)
        Ty::Adt(n, _) => match adts.defs.get(n) {
            Some(d) if !d.is_enum => n.clone(),
            Some(_) => return None,
            None => return None,
        },
        _ => return None,
    })
}

/// Whether two run kinds certainly differ (`_` inside a tuple matches anything).
fn kinds_differ(a: &str, b: &str) -> bool {
    match (a.strip_prefix('('), b.strip_prefix('(')) {
        (Some(x), Some(y)) => {
            let xs: Vec<&str> = x.trim_end_matches(')').split(',').collect();
            let ys: Vec<&str> = y.trim_end_matches(')').split(',').collect();
            xs.len() != ys.len()
                || xs.iter().zip(&ys).any(|(p, q)| *p != "_" && *q != "_" && p != q)
        }
        _ => a != b,
    }
}

impl Adts {
    /// For a method that several impls of one generic trait give `ty` (`Scale<f64>` and
    /// `Scale<Feet>` for `Meters`), each impl's key and parameter types, when every two of them
    /// differ in a parameter whose values tell them apart at run time (a struct's class, a
    /// number against a string, a tuple's length): a call through a type parameter or `dyn`
    /// then reaches the right one through `κσ.$argAlt`. None otherwise.
    /// For a method that several impls of one generic trait give `ty`: each impl's key,
    /// parameter types and trait arguments (`Scale<f64>`'s `[f64]`), when the trait's impls for
    /// `ty` line up one to one with the keys. A call through a bound hands the trait arguments'
    /// classes (`trait_arg_names`), which pick the impl where the arguments' values can't
    /// (`Scale<f64>` against `Scale<i32>`, `Conv<u8>` against `Conv<u16>`).
    pub fn alt_trait_args(&self, ty: &str, method: &str) -> Option<Vec<(String, Vec<Ty>, Vec<Ty>)>> {
        let k = format!("{ty}::{method}");
        if self.inherent_alts.contains(&k) || tuple_arity(ty).is_some() {
            return None;
        }
        let keys = self.method_alts.get(&k)?;
        let (tr, _) = self.traits.iter().find(|(n, d)| {
            !d.type_params.is_empty()
                && d.methods.iter().any(|t| t.name == method)
                && self.impl_heads.contains_key(&(ty.to_string(), n.to_string()))
        })?;
        let heads = self.impl_heads.get(&(ty.to_string(), tr.clone()))?;
        if heads.len() != keys.len() {
            return None;
        }
        keys.iter()
            .zip(heads)
            .map(|(alt, (_, ta))| Some((alt.clone(), self.method(ty, alt)?.params.clone(), ta.clone())))
            .collect()
    }

    /// Whether some type has several impls of the generic trait `tr` whose `method` the trait
    /// arguments' classes pick (`alt_trait_args`): `Tr::method(x)` then goes through the
    /// method's dispatcher, not `Tr$method` (one name for all of them).
    pub fn picked_by_trait_args(&self, tr: &str, method: &str) -> bool {
        self.trait_impls.iter().any(|(ty, trs)| {
            trs.iter().any(|t| t == tr)
                && self.impl_heads.get(&(ty.clone(), tr.to_string())).is_some_and(|h| h.len() > 1)
                && self.alt_trait_args(ty, method).is_some()
        })
    }

    pub fn alt_dispatch(&self, ty: &str, method: &str) -> Option<Vec<(String, Vec<Ty>)>> {
        let k = format!("{ty}::{method}");
        if self.inherent_alts.contains(&k) || tuple_arity(ty).is_some() {
            return None;
        }
        let keys = self.method_alts.get(&k)?;
        let sigs: Vec<(String, Vec<Ty>)> = keys
            .iter()
            .map(|alt| Some((alt.clone(), self.method(ty, alt)?.params.clone())))
            .collect::<Option<_>>()?;
        let kinds: Vec<Vec<Option<String>>> = sigs
            .iter()
            .map(|(_, ps)| ps.iter().map(|p| run_kind(self, p)).collect())
            .collect();
        for i in 0..kinds.len() {
            for j in i + 1..kinds.len() {
                let apart = kinds[i].iter().zip(&kinds[j]).any(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => kinds_differ(a, b),
                    _ => false,
                });
                if !apart && kinds[i].len() == kinds[j].len() {
                    return None;
                }
            }
        }
        Some(sigs)
    }
}
