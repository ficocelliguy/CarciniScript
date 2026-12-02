# Rust feature support

CarciniScript compiles Rust to JavaScript. You can assume a Rust feature works unless this page says
otherwise. That covers the language (traits, generics, closures, pattern matching, `async`,
`macro_rules!`, modules), most of `std`, and rustc's checks (types, moves, NLL borrow checking,
lints), with rustc's error messages.

## At a glance

| Feature                                                                                                  | Status |
|----------------------------------------------------------------------------------------------------------|---|
| Structs, enums with data, `match` (guards, bindings, slice patterns), `if let` / `let else` / let-chains | ✅ Exhaustiveness-checked like rustc |
| Borrow checker (NLL) and move checking                                                                   | ✅ rustc's errors (E0499, E0502, E0382, ...) |
| `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]`                           | ✅ |
| `macro_rules!` and your own proc macros                                                                  | ✅ |
| Traits, generics, associated types, const generics, `dyn Trait`, blanket impls                           | ✅ |
| Closures, iterators and adapter chains, `?` on `Result` / `Option`                                       | ✅ |
| Operator overloading, `Deref`, `Index`, `From` / `Into`, `Display` / `Debug`                             | ✅ |
| `async` / `.await`, `tokio`                                                                              | ✅ On the JS event loop |
| Modules (`mod foo;`, inline `mod`, `use`, visibility)                                                    | ✅ |
| `Drop` (RAII)                                                                                            | ✅ Runs at scope end, as in Rust |
| Type inference and type errors                                                                           | ✅ |
| rustc's lints (`unused_*`, `dead_code`, naming)                                                          | ✅ |
| Error messages in rustc's format                                                                         | ✅ |
| Panics with `file:line:col`                                                                              | ✅ |
| `#[test]` and test builds                                                                                | ✅ libtest's report |
| Source maps (v3)                                                                                         | ✅ |
| Editor support (hover, completion, go to definition, rename)                                             | ✅ For Monaco |
| Common std collections, `String`, `Rc` / `RefCell`, `std::time`                                          | ✅ |
| Popular crates (`serde`, `rand`, `regex`, `itertools`, `anyhow`, ...)                                    | ✅ [Bundled](#bundled-crates) |
| Threads, file system, FFI, and other features that do not translate to a browser                         | ❌ [Not supported](#not-supported) |

This page lists what isn't supported, what behaves differently from native Rust, the bundled
crates, and the JS-specific additions. Smaller gaps, each with a workaround, are in
[RUST_GAPS.md](RUST_GAPS.md). Open work is in [PLAN.md](PLAN.md).

## Not supported

| Feature | What happens |
|---|---|
| External crates other than the [bundled ones](#bundled-crates), including crates.io proc macros | Compile error. Proc macros you write yourself work (see below) |
| Threads (`std::thread::spawn`) | Compile error. A script runs on one thread; see [Single-threaded](#single-threaded) for locks, atomics and channels |
| Files, processes and sockets at run time | `std::fs`, `std::process::Command` and `std::net` sockets compile but return an `io::Error` (`NotFound` for reads, `Unsupported` otherwise). Use the host's APIs instead |
| Memory layout: pointer ↔ integer casts, casts between unrelated pointee types (`*const u8` to `*const u16`), byte offsets, `union`, layout-dependent `transmute`, `extern "C"` / FFI | Compile error. The rest of [unsafe Rust](#unsafe-rust) works: raw pointers, `NonNull`, pointer arithmetic inside one buffer, `from_raw_parts`, `ptr::copy` and the rest |
| `Rc::strong_count` / `weak_count` | Compile error: JS has no reference counts |
| `super::` from a module *file* | Compile error: each file compiles on its own. `super::` inside inline `mod { }` blocks works |
| `TypeId::of::<T>()` for a generic `T` | Compile error: types are erased. Concrete types work |
| `&mut s[a..b]` on a `String` | Compile error. `&mut v[a..b]` on a `Vec` or slice works |
| `#[serde(with = ..)]`, `serialize_with`, `deserialize_with` | Compile error. The other common `#[serde]` attributes work |
| Benchmarks, doctests | Not run. `#[test]` works |
| React class components | Not planned. Function components and hooks work |

### Planned

- Re-exporting a `mod` file's item from an inline module (`mod prelude { pub use crate::geo::Point; }`).
- Proc macros: `Span`s with source positions (they carry none).
- Borrow checking beyond NLL: Polonius, drop-check, `dyn Trait + 'a` defaults, `T: 'a` on struct
  definitions. Borrows returned by functions from other modules or bundled crates aren't tracked.
- Two impls that look identical in JS but have different bodies, in a few remaining cases
  (`Cell<*mut T>` beside `Cell<u8>`, std iterator types).

## Differences from native Rust

### Numbers

- **`i64` / `u64` / `usize` / `isize` are JS numbers**, exact up to 2^53. Past that, values round
  and `+ - *` don't wrap at 2^64; `i64::MAX` is 2^53 − 1. Bitwise operators and shifts are exact
  to 64 bits. For 64-bit hashes or RNGs (FNV, xorshift) use `u128`. The `inexact_64bit` warning
  flags code that relies on 64-bit wrapping. An unsigned `wrapping_sub` / `wrapping_add` below
  zero gives a value near 2^64, so `i.wrapping_sub(1) < len` is false as in rustc, but the
  value's low digits are lost.
- `i128` / `u128` are BigInts and match rustc exactly.
- Overflow checks are **off by default** (release-build wrapping). A host can turn on debug-build
  panics with `setOverflowChecks(true)`, which also enables `debug_assert!`.
- `f64::mul_add` isn't fused. Transcendental functions (`atanh`, `sinh`, ..) use JS `Math`, which can
  differ from rustc's libm in the last digit (`0.5f64.atanh()`).

### Single-threaded

- `Mutex`, `RwLock` and tokio's locks never block or poison.
- Atomics are plain cells; every `Ordering` behaves the same.
- `mpsc::Receiver::recv()` on an empty channel returns `Err(RecvError)` (it would otherwise wait forever).
- `rayon` runs sequentially.
- `Arc` is the same as `Rc`.

### Async

- Futures start running when created (like JS promises) instead of when first polled.
- A future that loses `tokio::select!` or `tokio::time::timeout` keeps running, because JS promises
  can't be cancelled. `select!` polls its branches in order instead of at random.
- Your own executor polling hand-written futures (`impl Future`, `block_on` with a no-op waker)
  works as in Rust.

### No operating system

- `stdin()` is empty: `read_line` returns `Ok(0)`.
- `std::env::args()` is whatever the host passes (`["main"]` by default).
- `Path::exists()` / `is_file()` / `is_dir()` return `false`.
- `env!` / `option_env!`: Cargo's variables get placeholders (`CARGO_PKG_NAME` is `"script"`), and
  any other variable is `None` / an error.
- `#[cfg]` answers for the `wasm32-unknown-unknown` target, except that `target_pointer_width` is
  `"64"`. All Cargo features are off.

### Unsafe Rust

Raw pointers (`*const T`, `*mut T`) and `NonNull<T>` are their own types. A pointer is the
place it points at (an element of a Vec, array or slice, a field, a whole value, or a local)
rather than an address, so these work:

- `&x as *const T`, `&raw const` / `&raw mut`, `ptr::addr_of!` / `addr_of_mut!`, `as_ptr()` /
  `as_mut_ptr()` (including `String::as_ptr`, read-only), `Box::into_raw` / `from_raw`,
  `ptr::null()` / `null_mut()`, `NonNull::new` / `new_unchecked` / `from` / `dangling` /
  `as_ptr`.
- `*p`, `p.read()` / `write()` / `replace()` / `swap()` and their `ptr::` functions,
  `_volatile` and `_unaligned` forms, `as_ref()` / `as_mut()`, `is_null()`, `==`, `<`, hashing,
  `{:p}`, and pointers as `HashMap` keys or in `Vec`s and struct fields.
- `add` / `sub` / `offset` / `offset_from` inside one buffer, `get_unchecked(_mut)`,
  `slice::from_raw_parts(_mut)`, `ptr::copy` / `copy_nonoverlapping` / `copy_to` /
  `copy_from`, `write_bytes` (zeroing), `Vec::set_len` / `from_raw_parts`.
- `cast()`, `cast_mut()` / `cast_const()` and `as` casts to the same pointee, to and from a
  transparent wrapper (`MaybeUninit`, `ManuallyDrop`, `UnsafeCell`, `#[repr(transparent)]`), from
  an array to its first element, and `cast::<[T; N]>()` to read `N` elements together (the
  target written or inferred: `fn f(p: *const [u8; 4]) -> *const u8 { p.cast() }`).
- `UnsafeCell`, `ManuallyDrop`, `MaybeUninit`, `mem::zeroed` / `forget`,
  `hint::unreachable_unchecked`, `transmute` between same-size numbers, and `size_of` /
  `align_of` / `needs_drop` (rustc's 64-bit layouts; `size_of`, `size_of_val`, `align_of` and
  `align_of_val` also bare, as the prelude has them).

Out-of-bounds and null reads panic instead of being undefined behavior, and a pointer outlives
what it points at. Details are in [RUST_GAPS.md](RUST_GAPS.md#raw-pointers).

### Smaller differences

- `Weak::upgrade` always succeeds, because nothing is ever freed.
- `DefaultHasher` is FNV-1a, not SipHash. Custom `BuildHasher`s are accepted but ignored; keys
  compare by value.
- `size_hint()` on std iterators is exact.
- `const { .. }` blocks are evaluated when they're reached, not at compile time. A `const` item's
  `assert!` (`const _: () = assert!(N > 2);`) is checked at compile time when its condition is a
  constant integer or `bool` expression.
- An array's length isn't part of its runtime type. Slice-to-array conversions check the length
  only when the target type is written out.
- `#[inline]`, `#[repr]`, `#[non_exhaustive]`, `#[track_caller]` and similar attributes are accepted
  and ignored (`#[repr]` changes only what `size_of` / `align_of` report).
- `pub(crate)` is `pub` (each file is its own crate).
- A `mod` file's `pub type` aliases are importable only if they have no generic parameters.
- Move checking is conservative where ownership isn't certain (see [RUST_GAPS.md](RUST_GAPS.md)).
- A trait implemented for several number types and called through a plain function value picks
  the impl by the value's JS kind (whole numbers go to the integer impl). Through generics or `dyn`
  it picks the right impl.

## Bundled crates

These work with no `Cargo.toml`. Most are diff-tested against the real crates.

| Crate | Notes |
|---|---|
| `rand`, `rand_distr` | Seeded `StdRng` / `SmallRng` produce rand 0.8's exact sequences. `thread_rng()` is seeded from `Math.random` |
| `itertools` | |
| `anyhow`, `thiserror` | |
| `serde`, `serde_json` | Supports the common `#[serde]` attributes (also `skip_serializing_if`, `alias`, `deny_unknown_fields`, `transparent`, `from` / `try_from` / `into`); `with` / `serialize_with` aren't supported |
| `regex` | Runs on JS regular expressions using Rust's syntax; offsets are in bytes |
| `chrono`, `chrono-tz` | Time zones come from the host's `Intl` data |
| `tokio`, `futures` | Runs on the JS event loop; see [Async](#async) |
| `rayon` | Runs sequentially |
| `clap` | Derive and builder APIs; reads `std::env::args()` |
| `log`, `env_logger`, `simple_logger` | |
| `num`, `num-traits`, `num-integer`, `num-bigint` | `BigUint` / `BigInt` are exact at any size (JS BigInts) |
| `petgraph` | |
| `bitflags`, `once_cell`, `lazy_static`, `either`, `cfg_if`, `indexmap`, `ordered-float`, `strsim` | |
| `tap` | `Tap`, `Pipe`, `Conv`, `TapOptional`, `TapFallible`; not `TryConv` |
| `base64` | The `general_purpose` engines and the `prelude`'s `BASE64_*` names: `encode`, `decode`, `encode_string`, `decode_vec`, base64's `DecodeError`s; not custom alphabets or engines |
| `static_assertions` | Checked at compile time; `assert_not_impl_*!`, `assert_impl_any!` / `assert_impl_one!`, `assert_type_ne_all!`, `assert_trait_*_all!` and `assert_cfg!` are accepted unchecked |
| `hashbrown`, `rustc_hash`, `smallvec` | Backed by std's `HashMap` / `HashSet` / `Vec` |
| `react` | `jsx!` and hooks; see below |

`extern crate` works for these and for `std` / `core` / `alloc`.

### Your own proc macros

A file with `#[proc_macro]`, `#[proc_macro_derive]` or `#[proc_macro_attribute]` functions works
as a proc-macro crate. It gets `TokenStream`, `quote!`, `format_ident!` and a `syn` subset
(`DeriveInput`, `ItemFn`, `Parse`, `Punctuated`, `Token![..]`, `parse_macro_input!`, ...). It can
split its code over `mod` files (`mod derives;` loads `mac/derives.rs` or `mac/derives/mod.rs`,
like a crate's `src/`), and a file that only `use`s `syn`, `quote` or `proc_macro2` (such a `mod`
file opened by itself) is checked against the same stand-ins.

```rust
// mac.rs
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro_derive(Hello)]
pub fn hello(input: TokenStream) -> TokenStream {
    let ast = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &ast.ident;
    quote! { impl #name { fn hello() { println!("hi from {}", stringify!(#name)); } } }.into()
}

// main.rs
use mac::Hello;
#[derive(Hello)] struct Pancakes;
```

## JS interop

These are additions to Rust.

| Feature | Example |
|---|---|
| The built-in `js` crate (browser globals) | `js::document().query_selector("#out")`, `js::fetch(url).await`, `js::set_timeout(\|\| .., 100)`, `js::console::log(x)` |
| `JsValue` | `let v: JsValue = "x".into(); v.as_string()` |
| wasm-bindgen and js_sys | `use wasm_bindgen::prelude::*;`, `v.dyn_into::<Array>()`, `Reflect::get(&o, &"k".into())?`, `Closure::new(move \|\| ..)` |
| `serde_wasm_bindgen` | `from_value::<T>(v)`, `to_value(&x)` (maps become plain objects, not JS `Map`s) |
| Host bindings | Extern types and functions declared in Rust, or generated from a `.d.ts` with `tools/dts2rs.mjs`. `undefined` / `null` is `None`, `Promise<T>` is `async`, TS unions are enums |
| `jsx!` (React 17) | `jsx! { <button on_click={move \|_\| set.update(\|n\| n + 1)}>{n}</button> }` |

Bindings relax Rust's rules in three places: trailing optional parameters can be left out,
`...rest` parameters take any number of arguments, and an integer literal is accepted for an `f64`.

The `js` crate covers `Date`, `performance`, `JSON` (serde_json-compatible), `localStorage` /
`sessionStorage`, `document`, `window`, timers (`js::sleep(ms).await`), `console`, `Math`,
`crypto`, `URL` / `URLSearchParams`, `fetch`, `btoa` / `atob`, `structuredClone`, `navigator`,
`location`, `history`, `screen`, `Promise::all` / `race` and `globalThis` (`js::global("name")`).
`js_sys` and `wasm_bindgen` are other names for it (`js_sys::Math::floor(x)`, `js_sys::Date::now()`,
`wasm_bindgen::JsValue`), with js_sys's `Array`, `Object`, `Reflect`, `Function` and `JsString`,
wasm-bindgen's `JsCast` (`dyn_into`, `dyn_ref`, `unchecked_into`, `unchecked_ref`,
`is_instance_of`) and `Closure` (`new` / `wrap` / `once`, `as_ref().unchecked_ref()`, `forget`).
See `bindings/js.rs` for the full surface.

## Tooling

- **Diagnostics** in rustc's format: error codes, spans, labels, `help:` / `note:` lines, and
  rustc's lints with `#[allow]` / `#[deny]` / `#[expect]`.
- Extra warnings: a `loop` with no `.await` (it would hang the page), an un-awaited future, and
  `inexact_64bit`.
- **Test builds**: `compileTests()` behaves like `rustc --test` and prints libtest's report.
  `#[should_panic]`, `#[ignore]`, name filters and `#[tokio::test]` work. Only the file's own tests run.
- **Panics** throw an error whose message is rustc's panic report, with the `file:line:col`.
- **Source maps** (v3).
- **Editor services** for Monaco: diagnostics, hover, completion, signature help, go to
  definition, references and rename, across files.
