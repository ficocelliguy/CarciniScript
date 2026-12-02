# Changelog

All notable changes to CarciniScript are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## 0.1.4

- **`num::BigUint` / `BigInt`** (num-bigint), exact at any size: operators, `pow`, `modpow`,
  roots, parsing and formatting, `Integer`, `ToPrimitive`, `Sum` / `Product`.
- **More std:** slice `chunk_by`, `rchunks`, `splitn` / `rsplitn` with a predicate,
  `select_nth_unstable`, `split_first_chunk` / `split_last_chunk`, `as_chunks`,
  `get_disjoint_mut`, `extract_if`; `VecDeque::rotate_*` / `range` / `range_mut`;
  `Option::xor` / `take_if`; `midpoint`, `ilog`, `checked_ilog*`, `round_ties_even`;
  `Ordering as i32`; `[..].into()` as a `HashSet` / `HashMap`; `std::process::id()`.
- **`Vec::capacity()` and `String::capacity()`** follow std from `with_capacity` / `reserve` /
  `shrink_to`, doubling as pushes pass it (they were always `len()`).
- **Closure parameters with the wrong number of `&`s** for an iterator method
  (`(1..5).filter(|x: i32| ..)`) are rustc's E0631 where the item type is certain.
- **Editor support:** hover docs and completions for about 200 more std methods.
- **Fixes:** writes through `get_disjoint_mut`, `VecDeque::range_mut` and `take_if`'s closure
  reach the collection; `select_nth_unstable` orders elements as rustc does, and the borrow
  checker follows its references; `f64::max` / `min` ignore NaN; `usize` `wrapping_sub` below
  zero wraps; `i32::MIN.wrapping_neg()` no longer emits invalid JS; `fmt::LowerHex` / `Octal` /
  .. impl bodies are type-checked.

## 0.1.3

- **New bundled crates:** `base64`, `strsim`, `tap` and `static_assertions` (its assertions are
  compile errors; a `const` item's `assert!` is checked at compile time too).
- **wasm-bindgen and js_sys:** `JsCast`, `Closure`, and js_sys's `Array`, `Object`, `Reflect`,
  `Function`, `JsString`, `Math` and `Date`.
- **serde:** `transparent`, `from` / `try_from` / `into`, `skip_serializing_if`, `alias` and
  `deny_unknown_fields`.
- **Modules:** generic type aliases, renamed re-exports and same-named traits across `mod` files,
  imports of inline modules, and renamed imports inside blocks. Proc-macro crates can be split
  over `mod` files.
- **Proc macros:** syn's `Type` and `Expr` are enums (`Type::Path` with `PathArguments`,
  `Type::Reference`, `Expr::Lit`, `Expr::Binary`, `Expr::Call`, ..), so `match`ing on them works.
- **`setIterationGuards(true)`:** a `for` loop over a Vec, set or map panics when the collection
  changes length while it runs, instead of carrying on.
- **More std coverage:** `array::from_fn`, `Read::take` / `chain`, `BufRead` on slices, hex /
  octal / binary formatting traits, `{:?}` widths, and many smaller methods and conversions.
- **Fixes:** panics and length checks now match rustc (underflowed indexes, `try_into()` to
  arrays), writes through `&mut` bindings and iterators reach the original (also through a map
  of `&mut` values, `HashMap<K, &mut i32>`, which held copies), and fewer false
  borrow-checker and lint warnings.
- **Faster** compiles of large array literals.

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
