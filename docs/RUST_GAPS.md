# CarciniScript: Rust compatibility gaps

Places where CarciniScript silently behaves differently from rustc, or accepts programs rustc
would reject. The counterpart to RapydScript-NS's `PYTHON_GAPS.md`. Unsupported features (which
produce a compile error) are tracked in [FEATURES.md](FEATURES.md) instead.

1. [What a browser script may run into](#1-what-a-browser-script-may-run-into)
2. [Not planned](#2-not-planned): consequences of one JS thread, a GC and no OS.
3. [Minor differences](#3-minor-differences): edge cases scripts rarely meet.

# 1. What a browser script may run into

## Scripts split over several files

- **Every file is its own crate root.** `mod x;` looks for `x.rs` next to the file first;
  `super::` only works inside inline `mod {}` blocks; `crate::` is this file.
- **Types share one namespace across files.** Clashing names (with another file's, or with a std
  type like `Vec` / `Error`) are mangled in JS (`Shlex__bytes`); diagnostics show the real path. A
  top-level renamed import (`use geo::Point as P;`) can't share a name with the file's own items.
- **Macros come only from files loaded with `mod`**, not transitively. Macro path imports
  (`use crate::my_macro`) are dropped.
- **A `use` inside a function body of a `mod` file is visible to the whole file.**
- **Trait impls a script adds for built-in types land in the shared module registry**: two
  scripts implementing the same trait for the same type see the last one's impl.

## Bundled crates

- **Bundled:** `rand`, `rand_distr`, `itertools`, `anyhow`, `thiserror`, `bitflags`, `once_cell`,
  `lazy_static`, `either`, `cfg_if`, `hashbrown`, `serde`, `serde_json`, `regex`, `rayon`, `log`
  (+ `env_logger` / `simple_logger`), `num`, `tokio`, `futures`, `chrono`, `clap`, `rustc_hash`,
  `smallvec`, `indexmap`, `ordered_float`, `petgraph`, `strsim`, `tap`, `base64`,
  `static_assertions`. Any other crate is an error. See [details](#bundled-crates-details).

## JS globals (the `js` crate)

- **`js_sys` / `wasm_bindgen` map to the `js` crate**, common subset only (`bindings/js.rs`).
  `Date` getters return `i32` (js_sys: `u32`). `dyn_into` checks via `typeof` / `instanceof`.
  `Closure::forget()` is a no-op.
- **DOM values are live handles**: `clone()` copies the handle. JS exceptions throw rather than
  returning `Result`.
- **`JsValue` extensions:** a `JsValue` parameter takes any value without `JsValue::from`, and
  `{}` prints it as `String(v)`. `serde_wasm_bindgen::to_value` makes plain objects, not `Map`s.
- **`JSON` uses the static type**; behind a generic `T` it's JS's `JSON.stringify`. Serde derives
  aren't needed. `with` / `serialize_with` / custom `Serialize` are errors; `borrow` / `bound`
  are ignored.
- **Timer ids are `f64`.** `Promise::all` / `race` take a `Vec` of futures, started when called.
- **`Date` is JS's**: local time and string forms are the browser's.

# 2. Not planned

## Threads and concurrency

- **`std::sync` is single-threaded.** Locks never block or poison, atomics ignore `Ordering`, an
  empty `mpsc` `recv()` returns `Err`. `LockResult` / `TryLockResult` aren't names.
- **rayon runs on one thread.** No `ThreadPoolBuilder`, `rayon::scope` or `par_iter().update`.
- **tokio runs on the JS event loop.** Spawned tasks start immediately; a panicking task ends the
  script (no `JoinError`); `select!` polls in order and can't cancel a losing `async fn`; a held
  `Mutex` doesn't block other tasks. `use tokio::time;` then `time::timeout` needs the full path.
- **Async fns are JS promises**: they start when called, and polling one by hand is `Pending`
  until it settles, so a hand-written `block_on` spins forever. `std::task::Wake` and `RawWaker`
  aren't there.

## Raw pointers

- **Pointers have no addresses.** Pointer ↔ integer casts, `addr`, `byte_add` and casts between
  unrelated pointee types are errors; `transmute` only works between same-size numbers, `char`
  and `bool`.
- **Pointer arithmetic only works within one Vec / array / slice**; elsewhere it panics. Reading
  past the end panics; writing past it goes into spare capacity.
- **`ptr::read` / `copy` of a non-`Copy` struct is shallow**: the copy and original share their
  `Vec` / `String` / `Box` fields.
- **Dangling pointers still read the last value.** Null and `NonNull::dangling()` reads panic.
- **`write_bytes` only zeroes** (except into `u8` / `i8` buffers). `String::as_ptr` points at a
  copy; `as_mut_ptr` on a string is an error.
- **`MaybeUninit` read before write is `undefined`**; its `as_ptr` / `as_mut_ptr` and
  `UnsafeCell::raw_get` are missing. `size_of` follows rustc's 64-bit layout, but some multi-variant
  niche layouts come out larger, and generic / `HashMap` / `dyn` types are errors.
- **`{:p}` prints a made-up address**, stable per object but not for numbers or strings.
- **`catch_unwind`'s `Err` is the message string**, not a `Box<dyn Any>` (`downcast_ref::<&str>`
  still works).
- **`CStr` / `CString` have no `as_ptr()`.**

## Garbage-collected memory

- **`Rc` is erased**: no `strong_count` / `weak_count`; a `Drop` value inside drops with the
  first `Rc`, not the last; `.clone()` on a non-`Clone` struct shares it.
- **`Weak::upgrade()` never returns `None`.**

## No OS

- **`std::fs` and `process::Command` always fail**: reads give `NotFound`, everything else
  `Unsupported`. Use `ns.read` / `ns.write`.
- **`stdin()` is always empty.**
- **`process::exit` unwinds**, so `Drop` impls still run.
- **`Path` and `PathBuf` are one type**, always `/`-separated; `exists()` / `is_file()` /
  `is_dir()` are `false`; comparison is textual (`a//b != a/b`).
- **`OsStr` / `OsString` are `String`.** `into_string()` never fails; `from_bytes` replaces
  invalid UTF-8 with U+FFFD. `OsString::push` on a field or element is `String::push`.
- **`env!` is an error, `option_env!` is `None`**, except Cargo variables (`CARGO_PKG_NAME` is
  `"script"`, `CARGO_PKG_VERSION` `"0.1.0"`).
- **`cfg`: features and OSes are off; target is wasm32 with 64-bit `usize`.**
  `#[cfg(feature)]` items are kept unless two alternatives clash. `#[cfg_attr(feature, ..)]` is
  dropped. `#[cfg]` inside macro arguments isn't evaluated.
- **`Instant` has browser resolution** and counts from page load. `SystemTime` is whole
  milliseconds.

## Types erased at run time

- **`dyn Any` checks the JS value**: a boxed `5u8` is also an `i32` / `u64` / `f64`; `String` and
  `&str` (and a one-char string and `char`) match each other; `Option` / `Result` / closures are
  errors. `type_id()` of a `dyn Any` and `TypeId::of::<T>()` for generic `T` are errors.
  `type_name` ignores `mod` paths.
- **`PhantomData`'s `{:?}` is `PhantomData<_>`.**
- **Strings are UTF-16**: ordering differs from Rust for chars above U+FFFF vs U+E000–U+FFFF.
  `Cow::to_mut()` can't edit a string in place. `Cow::from(String)` is `Borrowed`.

# 3. Minor differences

## Type checking

- **Borrow checking is rustc's NLL but blind to other modules and bundled crates**, whose
  results it treats as owned. Generic `T` holding a reference is treated as owned. It errs toward
  silence. `setStrictBorrows(false)` turns errors into warnings.
- **Use-after-move is checked only for locals known to own their value**; a non-`move` closure
  returning a capture (`|| s`) isn't seen as moving it. `let (a, b);` isn't checked for use
  before init.
- **An owned value passed for `&T` is only flagged when ownership is certain**; `v[i]`, fields
  and match bindings pass silently.
- **"Type annotations needed" only for `let`s.** `sum()` / `product()` default to the element type.
- **Closures accept `|x|`, `|&x|` and `|&&x|` interchangeably.** A written parameter type
  (`|x: &i32|`) is checked against an iterator method only when the items are certainly values
  (a range, `chars()`, `enumerate()`, ..) or the `&` is missing before a type that can't be one.
- **Exhaustiveness gives up on very large matches** and isn't checked for unbundled crates' enums.
- **`T::Error` of `T: TryFrom<X>` is only checked for `Debug` / `Display`.**
- **`RefCell` only tracks guards held by `let`.** Guards in fields, returned, pattern-bound, or
  temporaries kept alive by `if let` / `match` don't count, so some rustc panics don't happen.

## Diagnostics

- **Suggestions are partial.** Many errors give a `= help:` line instead of rustc's patch, some
  rustc labels/notes are missing, and rarer errors have no code. std source notes exist only for
  `into_iter` and a few `push` methods.
- **Missing warnings:** unread tuple-struct fields, unused trait methods, `unused_macros`,
  `unused_labels`, `unused_braces`, `unused_doc_comments`, dead code in `pub` items of module
  files and in test builds, overlapping range patterns. Dead code goes by name.
- **Unsupported features give errors rustc wouldn't.**

## Vec, arrays and slices

- **`[T; N]` is a growable JS array**, the same as `Vec<T>`. Copies through generics or closure
  captures aren't tracked.
- **Array lengths are only known where written**: `let [a, b] = f();` needs an annotation.
- **`v[a..b].sort()` and friends copy the range and write it back**; `&mut v[a..b]` is a live
  (slower) `Proxy`.
- **Shared slices are copies**, except when passed to the file's own read-only `&[T]` params.
- **`windows` / `chunks` yield copies.**
- **`split_first_mut` / `split_last_mut` reject numbers, strings and bools.** `get_disjoint_mut`
  over them must be destructured into names (`if let Ok([a, b]) = ..`, a `match` arm, or
  `let [a, b] = ...unwrap();`).
  `first_chunk` / `last_chunk` / `split_first_chunk` / `as_chunks` need a turbofish length.
- **`select_nth_unstable` leaves the elements in rustc's order** only for elements of up to 96 bytes;
  for larger ones std partitions differently.
- **`capacity()` is std's only along the way std's growth can be replayed**: from what
  `with_capacity` / `reserve` / `shrink_to` set, doubling as pushes pass it. A `Vec` built any
  other way (`Vec::new()`, `vec![..]`, `collect`) has capacity `len()`; growth worked out when
  `capacity()` is read misses a `truncate` in between; elements over 1 KiB reserve too much. A
  `String`'s capacity is tracked only for a `let` binding whose capacity the same block reads or
  sets; any other `String` (a field, a parameter, a moved value) has capacity `len()`.

## Collections

- **Tuples are JS arrays**, copied at value boundaries, but not inside NS-returned objects.
- **`HashMap` / `HashSet` iterate in insertion order.**
- **`BTreeMap` / `BTreeSet` inserts are O(n)** (sorted array). `VecDeque` is a ring buffer.
- **`VecDeque::as_slices()` returns everything in the first slice**; `capacity()` is `len()`.
- **`Cow::from(&path)` is `Owned`.** `Cell` and `RefCell` are one type.
- **Hashers are ignored**: `with_hasher` keys compare by value, all `RandomState`s hash alike,
  `DefaultHasher` is FNV-1a (not SipHash).
- **Custom `Hash` only keys maps with a custom `PartialEq`.** Integers hash as 8 bytes.

## Iterators and closures

- **`rev()`, `next_back`, `rfind`, `rfold` and `len()` collect first**: wrong for side-effecting
  or endless iterators, and a `next` / `next_back` loop is quadratic. `len()` works on any iterator.
- **`peek` works on any iterator.** Cloning one collects the rest.
- **`{:?}` of any iterator prints as `Iter([..])` / `IterMut([..])`.**
- **`size_hint()` on std iterators is exact.**
- **A `&mut` callback writes back only via collections**: `retain`, `and_modify`,
  `iter_mut().for_each`; a `fn(&mut i32)` given to `iter_mut().map` gets a copy.
- **`iter_mut()` over numbers yields slot objects**; passing a slot to a `&mut i32` function
  passes a copy. A generic wrapper's `values_mut()` over numbers throws a `TypeError` on write.
- **`a..b` is an iterator unless a `Range` is required**, so `(0..5).start` fails.

## Structs, enums, Option and references

- **Non-`Copy` structs are shared by reference in JS**; only visible where rustc's borrow checker
  would have rejected the code.
- **`None` is `null`, `Some(x)` is `x`**, with marker objects for `Some(None)`. JS `undefined`
  reads as `None`. `take_if` on an `Option` that isn't a place (a call's result) gives its
  closure a copy of a number, string or bool.
- **`&mut` to a number / string / bool / `Option` inside a struct is a slot object.** A generic
  `-> &mut T` from a map (`get_mut`) returns a copy for numbers. Trait methods (`deref_mut`,
  `index_mut`) don't get slots.
- **A map of `&mut` numbers / strings / bools holds slots** when it's a local, parameter or field
  written `HashMap<K, &mut T>` (`BTreeMap`, `IndexMap`), or a local given `m.insert(k, &mut x)`.
  One reached some other way (returned from a function, filled by `entry(k).or_insert(&mut x)`)
  holds copies, so writes through it don't reach the places.
- **`NonZeroU32` etc. are plain integers**: arithmetic type-checks and a 0 isn't prevented. Files
  implementing a trait for both `u8` and `NonZeroU8` get struct types instead, which don't mix
  with other files and lack hex / binary formatting and `FromStr`.

## Generics

- **Generics are erased, not monomorphized.** Operators on `T` dispatch on a runtime class; a
  struct built where `T` is unknown divides like a float. Overflow on `T` always wraps.
  `T: TryFrom<X>` without an impl fails at run time.
- **`T::f()` is an error where `T`'s class can't be passed** (trait params only named by
  arguments).
- **Each `Fn`-bounded type parameter is one concrete closure type.**
- **`T: Into<PathBuf>` (non-number `Into`) requires `T` to be the target type.**
- **`T: DeserializeOwned` can't be a generic struct.**
- **Impls differing only by references** (`TryFrom<&str>` vs `TryFrom<String>`) are picked by how
  the argument is written; a plain variable gets the first.
- **Const generics aren't inferred from an array type alone** (`zeros::<4>()` needed), and length
  mismatches aren't errors. Another crate's `const fn` can't be a const argument.
- **Associated types through `impl<T>` params or `dyn` aren't checked.**
- **An operator bound's `Output` defaults to the left operand's type.**
- **`T: PartialEq<R>` reaches only the first such impl.**

## Traits on built-in types

- **Traits on two number types** dispatch by the caller's class or `dyn` tag; with neither, a
  whole number goes to the integer impl.
- **Tuples, slices, arrays and `Vec` are all JS arrays**; without a class, a tuple impl takes any
  array of its length.
- **`Option` through `T: Trait`** falls back to the value's own impl when no class is passed.
- **`impl Tr for fn(..)` is one class for all signatures**, closures included.
- **`impl Tr for <iterator type>` is one class for all iterators.** `Cell` shares `RefCell`'s.
- **`str` / `String` (and `[T]` / `Vec<T>`) impls that differ** are picked by how the receiver is
  written; an ambiguous receiver is an error.
- **Impls for types that are one in JS** (`[u8; 1]` / `[u8; 2]`, `X` / `&X`, `&T` / `&mut T`,
  `Rc` / `Box`) conflict unless equivalent. Generic instantiations (`W<u8>` / `W<u16>`) through
  `dyn` run the first impl.
- **Arrays share `Vec`'s impls.** Slice impls are picked by element type, or by the first
  element's value through `dyn`.
- **`impl Tr for &T` / `Box<T>` is reached only through a type parameter.** Forwarding impls
  are dropped; a default method `T` overrides runs `T`'s override.
- **`==` on `Box<dyn Tr>` doesn't move the right operand.** `Ord` / `Hash` impls on it don't
  drive sorting or hashing.
- **`Box<dyn Error>` from a string is a plain string** to `downcast_ref`.
- **Traits are matched by last path segment**: your `trait Write` collides with `fmt::Write`.
- **`&mut dyn fmt::Write` is a type parameter**; a stored writer isn't downcastable to `String`.
- **A generic trait implemented several times picks its impl at run time**; with two bounds and
  nothing to settle it, the first bound wins (rustc wants an annotation).
- **A `use` inside a function makes a trait visible to the whole module.** Modules with macro
  calls among their items aren't checked for trait scope.

## Formatting

- **`{:?}` of a generic value with no caller type** prints `Some(x)` as `x` and `1.0` as `1`.
- **`self.0.fmt(f)` on a generic** picks `Display` / `Debug` by the enclosing impl and ignores
  precision for whole floats.
- **A width on `{:?}` pads numbers inside a hand-written `Debug` too.**
- **`{:>10}` ignores the width for `Display` impls** (also when the impl uses `f.pad`).
- **`{:x?}` is an error on structs, enums and generics.**
- **`{:#?}` re-indents a hand-written `Debug`'s output.**
- **`fmt::Arguments` is a `String`.**
- **`{:x}` / `{:b}` / `{:o}` of a negative generic** print as 32-bit (`-1i8` → `ffffffff`).

## Drop

- **`Drop` follows the moves the move checker sees.** `clear()`, `truncate()` and field
  reassignment don't drop the old values. On panic, drops run before the message prints.

## std::io

- **`write_vectored` writes every buffer.** `read_vectored` on slices / `Cursor` / `BufReader`
  fills buffer after buffer.
- **`fill_buf` returns a copy; `lines()` / `split()` / `bytes()` read eagerly.** A `Cursor` over a
  `String` accepts (and discards) writes.
- **`&[u8]` passed as `R: Read` by value doesn't advance the caller's slice**; `&mut slice` for a
  by-value param is an error. `Vec<u8>` accepts `read` / `read_line` (rustc doesn't).
- **No `Read::by_ref()`.** Use `read_exact` into a sized buffer.

## std::time

- **`Duration` / `Instant` panics point into `<std>`**, not the caller's line.
- **`2 * duration` isn't supported**: write `duration * 2`.
- **Declaring your own `Duration` / `Instant` / `SystemTime` hides std's.**

## Bundled crates' details

- **serde_json:** whole-text parse, so a later syntax error beats an earlier type error. Errors
  have no line/column. `Value` objects are key-sorted. Non-UTF-8 input fails without a position.
  Integers past 2^53 round as `u64` / `i64`; past `u64` they're rejected.
- **regex:** JS regexes. Inline flags only at the start; no `x` mode, `[a&&b]` or negated POSIX
  classes; `\b` is ASCII-only. `replace` returns `String`. No `Match::range()`, `RegexBuilder`,
  `RegexSet` or `regex::bytes`.
- **rand:** seeded `StdRng` / `SmallRng` match rand 0.8, except 64-bit values round past 2^53.
  `powf`-based `rand_distr` distributions may differ in the last bit. `thread_rng()` is unseeded.
  Built-in distributions don't implement `Distribution`; `Uniform::from(range)`,
  `update_weights`, `Slice`, `Dirichlet`, `Zipf`, `Hypergeometric` and unit shapes are missing.
  `sample_iter` doesn't move `rng`.
- **static_assertions:** `assert_not_impl_*`, `assert_impl_any` / `one`, `assert_type_ne_all`,
  `assert_trait_*` and `assert_cfg` aren't checked.
- **itertools:** `ExactlyOneError<T>` is generic over items. `izip!` / `iproduct!` take up to six.
  Enum variants must be imported on their own `use` line. `tuple_windows` / `collect_tuple`
  default to pairs unless the size is visible.
- **once_cell / lazy_static / `LazyLock`:** initialized at script load, not first use.
  `OnceLock` / `OnceCell` have no `take` / `into_inner`.
- **anyhow:** `ensure!(a == b)` doesn't append the values.
- **num:** `BigUint` / `BigInt` are JS BigInts. `magnitude()` returns a `BigUint`, not a
  reference. `to_u64()` rounds past 2^53, as a `u64` does. No `Rational`, `Complex`,
  `RandBigInt`, byte or digit conversions (`to_bytes_be`, `to_u32_digits`).
- **ordered_float:** `{}` of an `f32` wrapper prints `f64` digits. No `Sum` / `Product`, mixed
  arithmetic or comparison with plain floats, `NotNan::try_from` or serde.
- **tap:** no `TryConv` or the `Borrow` / `AsRef` / `Deref` variants.
- **strsim:** `generic_*` functions take two slices of one element type.
- **indexmap:** `map[k]` with a reference-typed `k` indexes by position.
- **log:** `[LEVEL] message` to stderr, no timestamp, no `RUST_LOG` (`env_logger::init()` logs
  errors only).
- **chrono:** `Local` and chrono-tz use the browser's tz data and `Intl` abbreviations.
  `format()` returns `String`. No leap seconds, `ParseResult`, `Date<Tz>`, `DurationRound` or
  serde. `parse_from_str` handles the common specifiers only.
- **clap:** `version` defaults to `0.1.0`. No help wrapping or color, `ArgGroup`,
  `conflicts_with` / `requires`, `env`, `global`, `num_args`, `arg!` / `command!`,
  `value_parser` ranges or nested subcommand variants.
- **petgraph:** index types are always `u32`; no generic `Ix`. Missing `MatrixGraph`, `Csr`,
  graph `{:?}`, `map` / `filter_map` / `retain_*`, `Walker::iter`, and most `algo` functions
  beyond the common ones. Algorithms don't take `Reversed(&g)`. Iterators are collected eagerly.
  `*_weight_mut` writes through only for struct weights. `from_edges` reads pairs only from a
  literal list. Your own `fn next(&mut self, x)` gets rewritten as a walker call.

## Netscript without bindings

- **Without `setNsBindings`, `NS` is untyped** and snake_case maps to camelCase.

## Macros and proc macros

- **`macro_rules!` hygiene covers local bindings only**; items resolve at the call site.
- **Fragment captures that rust-analyzer's parser rejects fall back to a token scan.**
- **A trailing `;` in an expression-position expansion is dropped** (rustc denies it).
- **Recursion limit is 128** (or `recursion_limit`), hard-capped at 1024; very deep expansions
  can overflow the JS stack.
- **Of several `#[cfg]`-gated `macro_rules!` of one name**, the last one whose `cfg` holds wins;
  unknown `cfg`s count as off.
- **A crate's own `debug!` etc. hides the bundled `log` macro of that name.**
- **A macro named `safe` is renamed `Safe`** before parsing.
- **`TokenStream` is text** with the source's spacing; `to_string()` lacks rustc's line breaks.
- **`quote!` only splices types with a `ToTokens`.**
- **`syn` is a subset of syn 2.** Uncommon `Type` / `Expr` shapes are `Verbatim`; `impl` / `dyn`
  / `fn` types are tokens only. No `Path::leading_colon`. `parse::<Expr>()` stops at a top-level
  `,` `;` `=>`; `Type` also at `=` `>` `{`. `peek2` / `peek3` count `::` as two. Errors point at the
  invocation, not the token.
- **Proc macro output is spliced as text**, so it can clash with caller names; no
  `Span::mixed_site()` hygiene.
- **Derive helper attributes are left on the item and ignored.**

## Editions

- **Everything parses as edition 2021.** 2015-only syntax (`dyn` / `async` as names, anonymous
  trait params) doesn't parse; `try!` works.

## Evaluation order

- **Block-like expressions (`if`, `loop`, `{}`) inside a larger expression are hoisted**, so
  their side effects can run before earlier operands'.
