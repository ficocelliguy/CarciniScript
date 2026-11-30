# Changelog

All notable changes to CarciniScript are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## Unreleased

- **wasm-bindgen and js_sys ports compile:** `use wasm_bindgen::prelude::*;` and
  `wasm_bindgen::JsValue` name the `js` crate, as `js_sys` does. js_sys's `Array` (`new`, `of1`..`of5`,
  `from`, `push` / `pop`, `get` / `set`, `length`, `iter()`, `to_vec()`, `join`, `slice`, ..),
  `Object` (`new`, `keys` / `values` / `entries`, `assign`, `freeze`, `has_own_property`, ..),
  `Reflect` (`get` / `set` / `has` / `delete_property` / `own_keys` / `apply`, with a JS
  exception as the `Err`), `Function` (`new_with_args`, `call0`..`call3`, `apply`, `bind`) and
  `JsString` (`String::from(s)`, `s.into()`), with `JsValue`'s methods on each. wasm-bindgen's
  `JsCast` (`dyn_into::<Array>()`, `dyn_ref`, `unchecked_into`, `unchecked_ref`,
  `is_instance_of`) and `Closure` (`new` / `wrap` / `once` / `once_into_js`,
  `as_ref().unchecked_ref::<Function>()`, `forget`). A `&"key".into()` given to a `JsValue`
  parameter converts to one.
- **`#[serde(transparent)]`** writes and reads a one-field struct as its field, and
  **`#[serde(from = "T")]` / `try_from` / `into`** convert through the file's `From` / `TryFrom`
  impls (a `try_from` error's text is serde_json's error, at serde_json's position), where all
  four were ignored.
- **Bundled `strsim` and `tap`:** strsim 0.11's metrics (`levenshtein`, `damerau_levenshtein`,
  `osa_distance`, `jaro`, `jaro_winkler`, `sorensen_dice`, `hamming`, the normalized and
  `generic_*` forms) give its exact distances and scores; tap's `.tap(..)` / `.tap_mut(..)`,
  `.pipe(f)` / `pipe_ref` / `pipe_ref_mut`, `.conv::<T>()` and `tap_some` / `tap_none` /
  `tap_ok` / `tap_err` (with their `_mut` and `_dbg` forms).
- **A `mod` file's generic `pub type` aliases** (`pub type Grid<T> = Vec<Vec<T>>;`) are usable
  from the file that loads it: imported by name, renamed or through a glob, and as
  `geo::Grid<u8>` in types and expressions. Paths in the alias to the module's own types are
  followed.
- **A renamed re-export reaches a glob import:** `use geo::*;` brings in `AreaError` of `pub use
  area::Error as AreaError;` in `geo.rs`, where only a named `use geo::AreaError;` did.
- **A `mod` file's trait named like one of the loading file's** (a `Show` in each) is renamed
  for the loading file like a clashing struct or enum, where it was "defined multiple times";
  its default methods still reach the types that implement it there.
- **A turbofish on a method's own type parameter** settles it for a trait method of a built-in
  type or a blanket impl (`3i32.conv::<f64>()`), where it asked for type annotations.
- **An underflowed `usize` index shows rustc's value** in panics (`the index is
  18446744073709551615`, not `-1`), for indexing, `remove`, `insert`, `swap_remove`,
  `split_off` and slicing a Vec or string.
- **Fixed:** `v.remove(i)`, `v.insert(i, x)`, `v.swap_remove(i)`, `v.split_off(i)` and `&v[i..]`
  / `&s[i..]` with an underflowed `i` (`i - 1` with `i == 0`) acted on the end of the Vec or
  string (JS's negative offsets) instead of panicking.
- **Fixed:** `.enumerate()` over `(&mut s).into_iter()` of your `impl IntoIterator for &'a mut
  S` never ran the loop body; `for e in v.iter_mut().enumerate()` with the item bound whole
  (`*e.1 += 1`) wrote nowhere.
- **Fixed:** `if let Some(ref mut v) = o` (or a `match`) of a generic `Option<T>` local, with
  `v` handed to a closure's `&mut T` parameter, emitted invalid JS.
- **Fixed:** "field is never read" for zero-sized tuple fields (`struct U(());`, `PhantomData`,
  `[T; 0]`), and "variable does not need to be mutable" for a `ref mut` binding; rustc reports
  neither.
- **`impl fmt::UpperHex` / `LowerHex` / `Octal` / `Binary` / `LowerExp` / `UpperExp`:** your
  types format with `{:X}`, `{:x}`, `{:o}`, `{:b}`, `{:e}` and `{:E}` through their impl, which
  gets the width and flags through the Formatter; `fmt::UpperHex::fmt(&self.0, f)` delegates
  with them. A type parameter bounded by these traits formats the same way (`fn f<T:
  fmt::UpperHex>(v: T) { format!("{:X}", v) }`).
- **`Formatter::align()`:** `Some(fmt::Alignment::Left)` and the others for `{:<}` / `{:>}` /
  `{:^}`, `None` without one.
- **`mem::needs_drop::<T>()` of a type parameter** is `true` (rustc allows that answer for any
  type), where it was an error.
- **`try_into()` into a collection of arrays checks the length:** `out.push(s.try_into()?)` with
  `out: Vec<[u8; 4]>` written (or `&mut Vec<[u8; 4]>`, a `VecDeque`, a set, a map's value), also
  as `Ok(a) => out.push(a)`, is an `Err` for a slice of another length, where it was `Ok`. So
  is one pushed into a struct field written so (`self.out.push(a)`), a `.map(|c|
  c.try_into())` closure's items collected into a written `Vec<[u8; 4]>` / `Vec<Result<[u8; 4],
  _>>` / `Result<Vec<[u8; 4]>, _>`, and the `[u8; N]` a `fn f<const N: usize>` returns (`N` as
  the call gave it).
- **A whole item of a `Vec<(usize, &mut i32)>` collected from `iter_mut()`** can be pushed into
  a local Vec (`v.push(&mut rs[1])`) or passed inside a `vec![..]` to your `Vec<&mut (usize,
  &mut i32)>` parameter, where both were errors; writes through it reach the numbers.
- **A width on `{:?}`** pads each number, `bool` and `()` inside a Vec, tuple, `Option`, map or
  derived struct, as Rust does (`{:>4?}` of `vec![1, 22]` is `[   1,   22]`, not `  [1, 22]`),
  and so do `{:+?}` and `{:05?}`; strings, chars and unit variants aren't padded.
- **Fixed:** `o.unwrap_or(default)` skipped `default` for a `Some`, so its side effects (a call,
  a `println!` in a block) didn't happen; Rust evaluates it first.
- **Fixed:** `VecDeque::insert` past the end appended instead of panicking.
- **Fixed:** a `for` loop over your `impl IntoIterator for &'a mut S` whose items are `&mut`
  numbers or strings (`for x in &mut s { *x += 1 }`) crashed with "Assignment to constant
  variable".
- **Fixed:** a `&mut` reader given to a by-value reader parameter (`BufReader::new(&mut c)`, your
  own `fn f<R: Read>(r: R)` given `&mut c`) read a copy, so the caller's reader didn't move on.
  A generic parameter's last use in a function only ever called directly now moves the value
  instead of copying it (the caller copies a `Copy` value it passes).
- **Fixed:** a path-qualified macro call (`types::make!(..)`) inside a same-named macro of
  another module expanded the outer macro again until the recursion limit.
- **Fixed:** "cannot borrow as mutable" on bindings that hold a `&mut`: the by-value `self` of
  `impl IntoIterator for &'a mut S`, and the `&mut`s a tuple pattern binds from an `if` /
  `match` whose branches are tuples of them (`let (it, n) = if c { (&mut a, &mut i) } else {
  .. };`).
- **`size_of` / `align_of` from the prelude:** `size_of::<u32>()`, `size_of_val(&x)`,
  `align_of` and `align_of_val` compile without a `use`, as in Rust 1.80+.
- **`_ = expr;`:** evaluates `expr` and drops the value, also as a hole in a tuple assignment
  (`(a, _) = f();`).
- **Faster large array literals:** a `static` or `const` array of tens of thousands of integer
  literals no longer compiles in quadratic time.
- **`std::array::from_fn`:** `let a: [usize; 5] = array::from_fn(|i| i * i);`, with the length
  from the annotation, a turbofish (`from_fn::<u8, 3, _>`) or an outer `from_fn`'s type.
- **More primitive methods as paths:** `.all(u8::is_ascii_digit)`,
  `.map(u8::to_ascii_lowercase)` and the other `u8` ASCII methods; `leading_ones` /
  `trailing_ones` on integers, also as `u8::leading_ones(x)`.
- **`FromStr::from_str` as a function:** called (`FromStr::from_str(s)`,
  `std::str::FromStr::from_str(s)`) or as a value (`.map(FromStr::from_str)`), as `parse()`
  with the expected target.
- **`Option` methods on a `RefCell` borrow:** `c.borrow_mut().take()`, `.replace(x)`,
  `.insert(x)`, `.get_or_insert(x)` and `.get_or_insert_with(f)` (also in a `thread_local!`'s
  `with`), borrowing the cell once.
- **`Iter::as_slice()`:** of a slice or `Vec` iterator, what it hasn't yielded yet;
  `next_back()` on a slice iterator no longer collects what's left.
- **Rest-only patterns on std variants:** `Some(..)`, `Ok(..)` and `Err(..)` (`matches!(x,
  Some(..))`).
- **`core::marker::PhantomData` / `std::marker::PhantomData` written out as a value.**
- **`.cast()` with an inferred target:** `fn f(p: *const [u8; 4]) -> *const u8 { p.cast() }`
  and `slice::from_raw_parts(p.cast(), n)` take the target pointee from the expected type, where
  they failed with "mismatched types".
- **`include_bytes!` without an `include_str!`:** a file whose only include is
  `include_bytes!("table.bin")` now reads it (it was reported unsupported).
- **`macro_rules!` matchers and typed `self`:** a matcher like `fn $m:ident(self $(: $t:ty)?)`
  now matches `fn get(self: &Self)` (petgraph's `delegate_impl!`). tokio's `join!` /
  `try_join!` take `biased;` and no futures, and `tokio::pin!` takes several names or
  `pin! { let x = fut; }`. A module file in a subfolder, compiled with a relative name, inherits
  the `#[macro_use]` macros of the crate root above it.
- **Kept map entries:** `let e = map.entry(k); e.or_default()` and `.or_insert_with_key(f)`.
- **`clone_from` on `BTreeMap` / `BTreeSet` / `VecDeque`.**
- **`Read::take` and `Read::chain`:** on readers and `R: Read` parameters, with `io::Take`'s
  `limit` / `set_limit` / `into_inner` and `io::Chain`'s `into_inner` / `get_ref`.
- **More std `From` conversions:** `<f64 as From<u8>>::from(x)` (any primitive), `x.into()`
  to a type parameter with a `From<X>` bound, `u32::from('a')` (the code point, where it gave
  the character), and `String::from('x')`.
- **An `Iterator` supertrait's `Item`:** with `trait Ext: Iterator<Item = u32>`, an `I: Ext`
  parameter's items are `u32` (`I::Item` and `i.map(|x| x as usize)` compile).
- **Fixed:** a trait implemented for slices or `Vec`s of different element types (`[u8]` and
  `Vec<String>`) ran the `Vec` impl's method for every `Vec` receiver; each call now picks the
  impl by the element type. And a trait default method naming `Self` inside another type
  (`-> W<Self, R>`) inherited by `Vec<u8>` or a generic struct lost the type arguments, so a
  `{:?}` of the result printed `[1.0]` for `[1]` or `"c"` for `'c'`.
- **`BufRead` for `&[u8]`:** `s.read_line(..)`, `read_until`, `fill_buf` / `consume` and
  `lines()` on a slice binding advance it, and a generic `impl<R: BufRead> BufRead for W<R>`
  over a `&[u8]` works (its `read_line` threw "x[name] is not a function").
- **`IterMut::into_slice()`:** a view of the items not yet taken, so writes reach the slice;
  for numbers and strings too, after `next()` and `next_back()`.
- **`<RandomState as BuildHasher>::Hasher`** as a type: `DefaultHasher`.
- **`Self` in an impl's associated type:** `type W = [Self; Self::ROUNDS];`, `type All =
  Vec<Self>;` ("cannot find type `Self`").
- **Const arguments from `const fn` builders:** `Iso<{ Config::DEFAULT.set(7).encode() }>`
  (time's shape), with `Self { .. }` and `..self` in the bodies, chained methods and an
  associated `const fn` constructor (`Config::new(4).encode()`).
- **A `&mut` to a number or string from an `if let` / `match`:** `let h = if let Some(t) =
  o.as_mut() { t } else { o.insert(4) };` (also through a `&mut Option` parameter or a field)
  is a slot over the `Option`, so `*h += 1` writes it. The `if let` form was a false "cannot
  borrow `h` as mutable"; the `match` form crashed with "Assignment to constant variable".
- **Fixed:** `f(&mut None)` into a `&mut Option<T>` parameter passed `null`, so reading it threw
  "Cannot read properties of null".
- **Fixed:** a `char` range kept as a value (`let r = 'a'..'d';`) printed as `Iter(['a', 'b',
  'c'])` and its `contains` was always `false`; it prints `'a'..'d'` and compares by code point.
- **`slice::from_mut(&mut x)` of a number, string, bool or `Option`:** a one-element slice whose
  item is `x` (it was a compile error, and as a call argument a copy, so `bump(slice::from_mut(&mut
  x))` left `x` unchanged).
- **Fixed:** `Default::default()` of an array type gave `[]` where the array was written as a
  return type, a struct field or a tuple's item (`fn w() -> [u8; 3] { Default::default() }`), or
  as an impl's `type W = [u8; 3]` named `Self::W`. And a trait's default method making its
  `Self::W` (`Default::default()` / `Self::W::default()`) returned `undefined` for any type.
- **`try_into()` to an array checks the length a closure writes:** its return type (`|s| ->
  Option<[u8; 2]> { s.try_into().ok() }`) or the parameter of a local closure it's passed to
  (`let f = |a: [u8; 2]| ..; f(s.try_into()?)`). Both were `Ok` whatever the length.
- **Fixed:** `mem::swap(a, b)`, `mem::replace(r, v)` and `mem::take(r)` through a `&mut`
  binding or parameter to a number, string or `Option` (`fn f(s: &mut String) { mem::take(s); }`,
  `let (p, q) = (&mut x, &mut y); mem::swap(p, q);`) did nothing or threw "Cannot delete
  property '0'".
- **Fixed:** a reborrow `let r2 = &mut *r;` of a `&mut String` / `&mut i32` local copied the
  value, so `r2.push(..)` threw "Assignment to constant variable".
- **Corpus survey:** a std gap in a crate a bundled prelude emulates (rayon's own `.drive()` on
  its `ParallelIterator`, an alias of `Iterator` here) and an `impl Read for ..` whose trait comes
  through `use crate::io::{..}` are filed as external names, not std gaps.
- **serde's `skip_serializing_if`, `alias` and `deny_unknown_fields`** (serde_json and `JSON`):
  a field is left out when `Option::is_none` / `is_some`, a collection's or string's
  `is_empty`, `Not::not` or one of the file's functions says so (another path is a compile
  error); an `alias` key is read like the field's own; and with `deny_unknown_fields` a key no
  field takes is serde's "unknown field `z`, expected one of `x`, `y`" at its position. All
  three were ignored, so `None` fields were written as `null` and aliased keys were "missing
  field". A duplicate field's error is now placed after its key, as serde_json places it.
- **Renamed imports inside a block** (`fn f() { use geo::Point as P; .. }`, `use
  std::collections::HashMap as M;`, a list, a constant, a function, a module) are the block's
  alone, so a file item of that name doesn't clash ("renaming the imported type isn't
  supported .. inside a block") and the name isn't visible past the block.
- **`use geo::shapes;` (or `as sh`) of a `mod` file's inline module**, then `shapes::Circle { .. }`
  or `shapes::unit()`, also in macro arguments and nested (`use geo::a::b;` then `b::X`). It was
  "cannot find struct `shapes::Circle`".
- **Error messages and hover name types as the source does**: `Circle`, not `shapes__Circle`
  (an inline module's type in a `mod` file), and `bytes::Shlex`, not `Shlex__bytes` (a `mod`
  file's type named like one of the file's).
- **`try_into()` to an array checks the length a closure's parameter type writes**:
  `.map(|a: [u8; 2]| ..)`, `.ok().map(..)`, `.and_then(..)`, `.is_ok_and(..)`,
  `.is_some_and(..)`. These were `Ok` whatever the length.
- **Bundled `base64`** (0.22): the `general_purpose` engines (`STANDARD`, `URL_SAFE` and their
  `_NO_PAD` forms) and the `prelude`'s `BASE64_*` names, with `encode` / `encode_string` /
  `decode` / `decode_vec` and base64's padding rules and `DecodeError`s.
- **`js_sys` is the `js` crate**, and `Math` has JS's functions (`Math::floor(x)`,
  `Math::hypot(x, y)`, `clz32`, `imul`, ..) and `Date::new_0()`, as `js_sys` names them.
- **Fixed:** a function used only by a `#[serde(skip_serializing_if = "..")]` or `default =
  ".."` was reported as never used.

## 0.1.2

- **Primitive constants as paths:** `char::MAX`, `char::MIN`, `core::char::MAX` and the integer
  types' `BITS` (`usize::BITS`, `u8::BITS`, ...) now compile.
- **`NonZero*::get` as a function:** `.map(NonZeroUsize::get)` and `NonZeroU32::get(x)` now
  compile.

## 0.1.1

- **Unsafe code:** raw pointers, `NonNull`, and pointer reads and writes into fields, slices and
  locals.
- **Traits and generics:** more impls over types that share one JS representation, `Box<T>`
  receivers, `SliceIndex` outputs, `impl Trait` arguments passed on to generic functions.
- **`&mut` through containers:** `&mut` items kept in tuples, `Vec`s, struct fields and
  `Result<&mut T, E>`, with writes going back to the original.
- **`rand_distr`:** seeded sequences match the real crate for Poisson, Gamma, Beta, ChiSquared,
  StudentT, Binomial and Geometric.
- **Formatting:** `{:.N?}` precision and `{:#?}` of generic `impl Debug`.
- **Fixes:** the borrow checker now accepts `self.x.map(|v| { self.x = None; v })`, E0072 for
  cycles of more than one type now matches rustc's output, plus some silent output differences.

## 0.1.0

The first public release on npm. CarciniScript compiles Rust to JavaScript ES modules, in the
browser or in Node, at runtime, with source maps back to the Rust. Nothing to install beyond the
package: there's no Rust toolchain and no build step.

### Compiler

- **Rust to ES modules, synchronously.** `compile(source, filename, resolve)` returns an ES module
  and a v3 source map in milliseconds. The compiler is Rust (built on rust-analyzer's parser)
  compiled to WebAssembly. Generated code calls a small runtime installed once on `globalThis.κσ`.
- **Source maps everywhere.** Breakpoints, stepping, stack traces and panic messages in devtools
  point at Rust lines, not generated JavaScript.
- **Most of the Rust language.** Structs, enums, traits (default methods, supertraits,
  associated types and consts, blanket impls, impls on built-in types), generics and const
  generics, pattern matching with exhaustiveness checking, closures, iterators, `Result` and `?`,
  operator overloading, `Deref`, `Drop`, `impl Trait` / `dyn Trait`, async/await (including
  hand-written futures), `macro_rules!` and inline modules.
- **Rust's numbers.** Integer types wrap like a release build and divide like Rust. `i64` / `u64`
  are plain JS numbers, exact to 2^53, with a warning when results may be inexact.
  `i128` / `u128` are BigInts.
  `setOverflowChecks(true)` gives debug-build overflow panics.
- **Rust's output.** Programs print the same output and panic with the same messages as when
  built with `rustc`, checked by differential tests against native builds.
- **A large slice of std.** `String` and `str`, `Vec` and slices, `HashMap` / `HashSet` /
  `BTreeMap` / `BTreeSet` / `VecDeque` / `BinaryHeap` / `LinkedList`, `Option` / `Result`
  combinators, the full iterator adapter and consumer set, `Rc` / `Arc` / `RefCell` / `Cell` /
  `Weak`, `Cow`, `std::fmt` (width, precision, fill, alignment, `{:?}` and `{:#?}`),
  `std::io` readers and writers, `std::time`, `std::mem`, `std::any`, paths and more.
  `Mutex`, `RwLock`, atomics, `mpsc` and `thread_local!` work on the one JS thread.

### Checking and diagnostics

- **Type checking and inference** with rustc's rules, including trait bounds on generic code.
- **Borrow checking (NLL)**, move checking and mutability checking. `setStrictBorrows(false)`
  turns borrow errors into warnings.
- **rustc's diagnostic format.** `error[E0308]: mismatched types`, the `-->` line, the code
  underlined with labels, `help:` and `note:` lines and suggestions. Results come both as
  structured data for an editor (`diagnostics`) and as rustc's text for a terminal (`rendered`).
- **Explanations for newcomers.** Many diagnostics carry a `help` field that explains the rule in
  JavaScript terms.
- **rustc's lints**, such as `unused_variables` and `dead_code`, honoring `#[allow]`, `#[deny]`
  and `#![deny(warnings)]`, plus warnings for un-awaited futures and for `loop`s with no `.await`
  that would hang a single-threaded page.

### Editor services

- `hover`, `completions`, `signatureHelp`, `definition`, `references` and `rename`, all working
  on code with syntax errors and across files, with 1-based lines and UTF-16 columns ready for
  Monaco.

### Programs and tooling

- **Multi-file programs.** `mod util;` and `#[path = ".."]` load files through a resolver you
  supply. Each file compiles to its own ES module. `dependencies` lists what a compile read, for
  caching.
- **Unit tests.** `#[test]` and `#[cfg(test)]` work as in Rust. `compileTests` is `rustc --test`
  and prints libtest's report, with name filters, `--exact`, `--ignored` and
  `--include-ignored`. Errors in test code are reported from normal builds as warnings
  (`setTestCodeChecks(false)` skips that check).
- **Proc macros.** `#[proc_macro]`, `#[proc_macro_derive]` and `#[proc_macro_attribute]` crates,
  with built-in stand-ins for `proc_macro2`, `quote` and the common parts of `syn`. They're
  compiled to JavaScript and run during the compile.
- **Bundled crates**, no `Cargo.toml` needed: `rand`, `rand_distr`, `itertools`, `anyhow`,
  `thiserror`, `bitflags`, `once_cell`, `lazy_static`, `either`, `cfg_if`, `hashbrown`, `serde`,
  `serde_json`, `regex`, `rayon` (single-threaded), `log` / `env_logger`, `num`, `tokio` (on the
  JS event loop), `chrono` and `clap`.

### JavaScript interop

- **The `js` crate.** Typed access to `document` and DOM elements (events take Rust closures),
  `window`, `localStorage`, `fetch`, timers and `sleep`, `Promise::all`, `JSON`, `Math`,
  `crypto`, `URL`, `console` and arbitrary globals.
- **Typed host APIs.** Describe the API object your app hands to user code as Rust declarations
  and load them with `setNsBindings(text)`. Calls into it are type-checked ("did you mean ...?",
  wrong arguments, a missing `.await`) and show docs on hover. `snake_case` calls compile to the
  JavaScript names.
- **`carciniscript/dts2rs`** generates those declarations from a TypeScript `.d.ts`.
- **`jsx!` and React.** Markup inside a `jsx!` macro compiles to React element calls, with the
  embedded expressions type-checked and borrow-checked as Rust.
- `JsValue`, `serde_wasm_bindgen::{to_value, from_value}`, and `Option` mapped to
  `undefined` / `null` at the boundary.

### Package

- Entry points: `carciniscript` (ES module for browsers, bundlers and Node, with async
  `initCarciniScript()`), `carciniscript/node` (CommonJS for Node and jest, ready on `require`),
  `carciniscript/runtime` (the runtime helpers) and `carciniscript/dts2rs` (needs TypeScript 5 or 6,
  an optional peer dependency).
- TypeScript declarations for every entry point, for both ES module and CommonJS consumers.

### Known limitations

- Types are erased at run time, so some trait dispatch on built-in types picks the impl by the
  value's JavaScript kind.
- `i64` / `u64` arithmetic past 2^53 is inexact (a warning flags it).
- No files, sockets or processes at run time. Raw pointer tricks, `transmute`, `union` and FFI
  are not supported.
- Threads run on the one JavaScript thread.

See [docs/FEATURES.md](docs/FEATURES.md) for the full support chart and
[docs/RUST_GAPS.md](docs/RUST_GAPS.md) for every known difference from rustc.
