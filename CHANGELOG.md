# Changelog

All notable changes to CarciniScript are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## Unreleased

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
