// Built-in bindings for JS globals, merged with the NS bindings. A script reaches them through
// the `js` crate: `js::Date::now()`, `js::document()`, `use js::{console, set_timeout};`.
// (`JSON` and `Promise::all` are built into the compiler: they go by Rust types.)
//
// Beyond the NS bindings' format: a function without `self` is called on the type
// (`Date::now()`) or the crate (`js::alert(..)`), its `#[js]` naming the whole JS callee;
// `#[getter]` is the expression itself rather than a call; `#[array]` makes an array-like
// result (a `NodeList`) a `Vec`. `JsAny` is an unchecked value (for the compiler's own helpers);
// a `JsValue` parameter takes any value, and a `JsValue` result is a typed `JsValue`.

/// A JS `Date`: a moment, as milliseconds since the Unix epoch. `Date::new()` is now,
/// `Date::from_millis(ms)` a given moment, `Date::local(y, m, d, ..)` one in local time.
pub struct Date {}

impl Date {
    /// Now, as milliseconds since the Unix epoch.
    #[js = "globalThis.Date.now"]
    pub fn now() -> f64;
    /// Now.
    #[js = "new globalThis.Date"]
    pub fn new() -> Date;
    /// Now (`js_sys`'s name for `new()`).
    #[js = "new globalThis.Date"]
    pub fn new_0() -> Date;
    /// The moment `ms` milliseconds after the Unix epoch.
    #[js = "new globalThis.Date"]
    pub fn from_millis(ms: f64) -> Date;
    /// A moment in local time; the month counts from 0 (January), as in JS. Fields past their
    /// range carry over.
    #[js = "new globalThis.Date"]
    pub fn local(year: i32, month: i32, #[optional] day: i32, #[optional] hours: i32, #[optional] minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> Date;
    /// Milliseconds since the Unix epoch of a UTC moment (`Date.UTC`); months from 0.
    #[js = "globalThis.Date.UTC"]
    pub fn utc(year: i32, month: i32, #[optional] day: i32, #[optional] hours: i32, #[optional] minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> f64;
    /// Milliseconds since the Unix epoch of a date string (ISO 8601 and others), NaN if it
    /// doesn't parse.
    #[js = "globalThis.Date.parse"]
    pub fn parse(text: &str) -> f64;
    /// The date and time as JS writes it (what `{}` shows).
    #[js = "toString"]
    pub fn to_string(&self) -> String;
    /// Milliseconds since the Unix epoch (NaN for an invalid date).
    #[js = "getTime"]
    pub fn get_time(&self) -> f64;
    /// The year (local time).
    #[js = "getFullYear"]
    pub fn get_full_year(&self) -> i32;
    /// The month, 0 (January) to 11 (local time).
    #[js = "getMonth"]
    pub fn get_month(&self) -> i32;
    /// The day of the month, 1 to 31 (local time).
    #[js = "getDate"]
    pub fn get_date(&self) -> i32;
    /// The day of the week, 0 (Sunday) to 6 (local time).
    #[js = "getDay"]
    pub fn get_day(&self) -> i32;
    /// The hour, 0 to 23 (local time).
    #[js = "getHours"]
    pub fn get_hours(&self) -> i32;
    /// The minutes, 0 to 59 (local time).
    #[js = "getMinutes"]
    pub fn get_minutes(&self) -> i32;
    /// The seconds, 0 to 59 (local time).
    #[js = "getSeconds"]
    pub fn get_seconds(&self) -> i32;
    /// The milliseconds, 0 to 999 (local time).
    #[js = "getMilliseconds"]
    pub fn get_milliseconds(&self) -> i32;
    /// The year (UTC).
    #[js = "getUTCFullYear"]
    pub fn get_utc_full_year(&self) -> i32;
    /// The month, 0 (January) to 11 (UTC).
    #[js = "getUTCMonth"]
    pub fn get_utc_month(&self) -> i32;
    /// The day of the month, 1 to 31 (UTC).
    #[js = "getUTCDate"]
    pub fn get_utc_date(&self) -> i32;
    /// The day of the week, 0 (Sunday) to 6 (UTC).
    #[js = "getUTCDay"]
    pub fn get_utc_day(&self) -> i32;
    /// The hour, 0 to 23 (UTC).
    #[js = "getUTCHours"]
    pub fn get_utc_hours(&self) -> i32;
    /// The minutes, 0 to 59 (UTC).
    #[js = "getUTCMinutes"]
    pub fn get_utc_minutes(&self) -> i32;
    /// The seconds, 0 to 59 (UTC).
    #[js = "getUTCSeconds"]
    pub fn get_utc_seconds(&self) -> i32;
    /// The milliseconds, 0 to 999 (UTC).
    #[js = "getUTCMilliseconds"]
    pub fn get_utc_milliseconds(&self) -> i32;
    /// Minutes between UTC and local time (UTC minus local).
    #[js = "getTimezoneOffset"]
    pub fn get_timezone_offset(&self) -> i32;
    /// Set the time, as milliseconds since the Unix epoch.
    #[js = "setTime"]
    pub fn set_time(&self, ms: f64) -> f64;
    /// Set the year (local time); month and day optional.
    #[js = "setFullYear"]
    pub fn set_full_year(&self, year: i32, #[optional] month: i32, #[optional] day: i32) -> f64;
    /// Set the month, 0 to 11 (local time).
    #[js = "setMonth"]
    pub fn set_month(&self, month: i32, #[optional] day: i32) -> f64;
    /// Set the day of the month (local time).
    #[js = "setDate"]
    pub fn set_date(&self, day: i32) -> f64;
    /// Set the hour (local time); minutes, seconds and milliseconds optional.
    #[js = "setHours"]
    pub fn set_hours(&self, hours: i32, #[optional] minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> f64;
    /// Set the minutes (local time).
    #[js = "setMinutes"]
    pub fn set_minutes(&self, minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> f64;
    /// Set the seconds (local time).
    #[js = "setSeconds"]
    pub fn set_seconds(&self, seconds: i32, #[optional] ms: i32) -> f64;
    /// Set the milliseconds (local time).
    #[js = "setMilliseconds"]
    pub fn set_milliseconds(&self, ms: i32) -> f64;
    /// Set the year (UTC).
    #[js = "setUTCFullYear"]
    pub fn set_utc_full_year(&self, year: i32, #[optional] month: i32, #[optional] day: i32) -> f64;
    /// Set the month, 0 to 11 (UTC).
    #[js = "setUTCMonth"]
    pub fn set_utc_month(&self, month: i32, #[optional] day: i32) -> f64;
    /// Set the day of the month (UTC).
    #[js = "setUTCDate"]
    pub fn set_utc_date(&self, day: i32) -> f64;
    /// Set the hour (UTC).
    #[js = "setUTCHours"]
    pub fn set_utc_hours(&self, hours: i32, #[optional] minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> f64;
    /// Set the minutes (UTC).
    #[js = "setUTCMinutes"]
    pub fn set_utc_minutes(&self, minutes: i32, #[optional] seconds: i32, #[optional] ms: i32) -> f64;
    /// Set the seconds (UTC).
    #[js = "setUTCSeconds"]
    pub fn set_utc_seconds(&self, seconds: i32, #[optional] ms: i32) -> f64;
    /// `2024-03-01T12:00:00.000Z`
    #[js = "toISOString"]
    pub fn to_iso_string(&self) -> String;
    /// `Fri, 01 Mar 2024 12:00:00 GMT`
    #[js = "toUTCString"]
    pub fn to_utc_string(&self) -> String;
    /// `Fri Mar 01 2024` (local time).
    #[js = "toDateString"]
    pub fn to_date_string(&self) -> String;
    /// `12:00:00 GMT+0000 (Coordinated Universal Time)` (local time).
    #[js = "toTimeString"]
    pub fn to_time_string(&self) -> String;
    /// The date and time in the browser's locale (or `locale`, like `"en-US"`).
    #[js = "toLocaleString"]
    pub fn to_locale_string(&self, #[optional] locale: String) -> String;
    /// The date in the browser's locale (or `locale`).
    #[js = "toLocaleDateString"]
    pub fn to_locale_date_string(&self, #[optional] locale: String) -> String;
    /// The time in the browser's locale (or `locale`).
    #[js = "toLocaleTimeString"]
    pub fn to_locale_time_string(&self, #[optional] locale: String) -> String;
}

/// Why `JSON::parse` failed: the message, as serde_json words it (without a position).
pub struct JsonError {}

impl JsonError {
    /// The message (also what `{}` shows).
    #[js = "message"]
    pub fn message(&self) -> String;
    #[js = "toString"]
    pub fn to_string(&self) -> String;
}

// ---- time, randomness, logging

/// The browser console (the devtools, not the script log): `console::log(&x)`.
pub struct console {}

impl console {
    #[js = "console.log"]
    pub fn log(#[variadic] values: JsValue);
    #[js = "console.info"]
    pub fn info(#[variadic] values: JsValue);
    #[js = "console.warn"]
    pub fn warn(#[variadic] values: JsValue);
    #[js = "console.error"]
    pub fn error(#[variadic] values: JsValue);
    #[js = "console.debug"]
    pub fn debug(#[variadic] values: JsValue);
    /// A table of an array or object.
    #[js = "console.table"]
    pub fn table(value: JsValue);
    #[js = "console.clear"]
    pub fn clear();
    /// Start a timer called `label`; `time_end(label)` logs the time since.
    #[js = "console.time"]
    pub fn time(label: &str);
    #[js = "console.timeEnd"]
    pub fn time_end(label: &str);
    #[js = "console.group"]
    pub fn group(#[variadic] label: JsValue);
    #[js = "console.groupEnd"]
    pub fn group_end();
}

/// JS's `Math`: `Math::random()` (what Rust's `rand` crate would be for), and the functions
/// `js_sys::Math` has (`Math::floor(x)`, `Math::hypot(x, y)`, ..), which are `f64`'s methods too.
pub struct Math {}

impl Math {
    /// A random number in [0, 1).
    #[js = "Math.random"]
    pub fn random() -> f64;
    // (JS's other `Math` functions, as `js_sys::Math` has them.)
    #[js = "Math.abs"]
    pub fn abs(x: f64) -> f64;
    #[js = "Math.acos"]
    pub fn acos(x: f64) -> f64;
    #[js = "Math.acosh"]
    pub fn acosh(x: f64) -> f64;
    #[js = "Math.asin"]
    pub fn asin(x: f64) -> f64;
    #[js = "Math.asinh"]
    pub fn asinh(x: f64) -> f64;
    #[js = "Math.atan"]
    pub fn atan(x: f64) -> f64;
    #[js = "Math.atanh"]
    pub fn atanh(x: f64) -> f64;
    #[js = "Math.cbrt"]
    pub fn cbrt(x: f64) -> f64;
    #[js = "Math.ceil"]
    pub fn ceil(x: f64) -> f64;
    #[js = "Math.cos"]
    pub fn cos(x: f64) -> f64;
    #[js = "Math.cosh"]
    pub fn cosh(x: f64) -> f64;
    #[js = "Math.exp"]
    pub fn exp(x: f64) -> f64;
    #[js = "Math.expm1"]
    pub fn expm1(x: f64) -> f64;
    #[js = "Math.floor"]
    pub fn floor(x: f64) -> f64;
    #[js = "Math.fround"]
    pub fn fround(x: f64) -> f64;
    #[js = "Math.log"]
    pub fn log(x: f64) -> f64;
    #[js = "Math.log10"]
    pub fn log10(x: f64) -> f64;
    #[js = "Math.log1p"]
    pub fn log1p(x: f64) -> f64;
    #[js = "Math.log2"]
    pub fn log2(x: f64) -> f64;
    #[js = "Math.round"]
    pub fn round(x: f64) -> f64;
    #[js = "Math.sign"]
    pub fn sign(x: f64) -> f64;
    #[js = "Math.sin"]
    pub fn sin(x: f64) -> f64;
    #[js = "Math.sinh"]
    pub fn sinh(x: f64) -> f64;
    #[js = "Math.sqrt"]
    pub fn sqrt(x: f64) -> f64;
    #[js = "Math.tan"]
    pub fn tan(x: f64) -> f64;
    #[js = "Math.tanh"]
    pub fn tanh(x: f64) -> f64;
    #[js = "Math.trunc"]
    pub fn trunc(x: f64) -> f64;
    #[js = "Math.atan2"]
    pub fn atan2(y: f64, x: f64) -> f64;
    #[js = "Math.hypot"]
    pub fn hypot(x: f64, y: f64) -> f64;
    #[js = "Math.max"]
    pub fn max(x: f64, y: f64) -> f64;
    #[js = "Math.min"]
    pub fn min(x: f64, y: f64) -> f64;
    #[js = "Math.pow"]
    pub fn pow(base: f64, exponent: f64) -> f64;
    #[js = "Math.clz32"]
    pub fn clz32(x: i32) -> u32;
    #[js = "Math.imul"]
    pub fn imul(x: i32, y: i32) -> i32;
}

/// High-resolution time.
pub struct performance {}

impl performance {
    /// Milliseconds (with fractions) since the page started: for timing code.
    #[js = "globalThis.performance.now"]
    pub fn now() -> f64;
    /// When the page started, as milliseconds since the Unix epoch.
    #[js = "globalThis.performance.timeOrigin"]
    #[getter]
    pub fn time_origin() -> f64;
    /// Record a named moment for `measure`.
    #[js = "globalThis.performance.mark"]
    pub fn mark(name: &str);
    /// Record the time between two marks (or since the start).
    #[js = "globalThis.performance.measure"]
    pub fn measure(name: &str, #[optional] start_mark: &str, #[optional] end_mark: &str);
}

/// Cryptographically strong randomness.
pub struct crypto {}

impl crypto {
    /// A random version 4 UUID (`36b8f84d-df4e-4d49-b662-bcde71a8764f`).
    #[js = "globalThis.crypto.randomUUID"]
    pub fn random_uuid() -> String;
    /// `n` random bytes.
    #[js = "κσ.$randomBytes"]
    pub fn random_bytes(n: usize) -> Vec<u8>;
    /// The hash of `data` (`.await` it) by `crypto.subtle.digest`: `algorithm` is `"SHA-1"`,
    /// `"SHA-256"`, `"SHA-384"` or `"SHA-512"`. Hash a string with `s.as_bytes()`.
    #[js = "κσ.$digest"]
    pub async fn digest(algorithm: &str, data: &[u8]) -> Vec<u8>;
}

// ---- timers and dialogs

/// Wait `ms` milliseconds (`.await` it). In a Bitburner script, prefer `ns.sleep`.
#[js = "κσ.$sleep"]
pub async fn sleep(ms: f64);
/// Run `handler` after `ms` milliseconds; returns an id for `clear_timeout`.
#[js = "globalThis.setTimeout"]
pub fn set_timeout(handler: impl Fn(), ms: f64) -> f64;
#[js = "globalThis.clearTimeout"]
pub fn clear_timeout(id: f64);
/// Run `handler` every `ms` milliseconds; returns an id for `clear_interval`.
#[js = "globalThis.setInterval"]
pub fn set_interval(handler: impl Fn(), ms: f64) -> f64;
#[js = "globalThis.clearInterval"]
pub fn clear_interval(id: f64);
/// Run `handler` before the next repaint, with the time (`performance::now()`).
#[js = "globalThis.requestAnimationFrame"]
pub fn request_animation_frame(handler: impl Fn(f64)) -> f64;
#[js = "globalThis.cancelAnimationFrame"]
pub fn cancel_animation_frame(id: f64);
/// Run `handler` when the browser is idle, or after `timeout` milliseconds at the latest; it
/// gets an `IdleDeadline` saying how long it may run. Returns an id for `cancel_idle_callback`.
#[js = "κσ.$requestIdle"]
pub fn request_idle_callback(handler: impl Fn(IdleDeadline), #[optional] timeout: f64) -> f64;
#[js = "globalThis.cancelIdleCallback"]
pub fn cancel_idle_callback(id: f64);
/// Run `handler` once the current script step finishes.
#[js = "globalThis.queueMicrotask"]
pub fn queue_microtask(handler: impl Fn());
/// A message box.
#[js = "globalThis.alert"]
pub fn alert(message: &str);
/// An OK / Cancel box: whether OK was chosen.
#[js = "globalThis.confirm"]
pub fn confirm(message: &str) -> bool;
/// A text box: the text, or `None` if cancelled.
#[js = "globalThis.prompt"]
pub fn prompt(message: &str, #[optional] default: &str) -> Option<String>;

// ---- text encoding

/// (The bundled `regex`'s engine: "" if `pattern` compiles, else why not.)
#[js = "κσ.$regex.check"]
pub fn __regex_check(pattern: &str) -> String;
/// (The names of `pattern`'s groups, "" for unnamed ones, the whole match first.)
#[js = "κσ.$regex.names"]
pub fn __regex_names(pattern: &str) -> Vec<String>;
/// (The first match at or after byte `start`: each group's start and end bytes, -1 for a group
/// that didn't take part; empty for no match.)
#[js = "κσ.$regex.find"]
pub fn __regex_find(pattern: &str, hay: &str, start: usize) -> Vec<i32>;
/// (How many bytes the character at byte `at` takes.)
#[js = "κσ.$regex.charLen"]
pub fn __regex_char_len(hay: &str, at: usize) -> usize;

/// (`Cow::to_mut`: the cow made `Owned` in place, and its data.)
#[js = "κσ.$cowToMut"]
pub fn __cow_to_mut(cow: JsAny) -> JsAny;

/// (A `std::io::Cursor`'s data as bytes: a string's UTF-8, or the `Vec<u8>` itself, so writes
/// reach it.)
#[js = "κσ.$ioBytes"]
pub fn __io_bytes(data: JsAny) -> Vec<u8>;

/// Print `text` (to stdout or stderr) and end the program with `code`; a Netscript script shows
/// the text in the terminal (for the bundled `clap`'s `Error::exit`).
#[js = "κσ.$exitWith"]
pub fn __exit_with(code: i32, text: &str, to_stdout: bool) -> !;

// ---- num-bigint (for the bundled `num`'s `BigUint` / `BigInt`: a JS BigInt in `__v`)

/// (An operand as a BigInt: a number, a BigInt, or a `BigUint` / `BigInt`.)
#[js = "κσ.$bn.of"]
pub fn __bn_of(x: JsAny) -> u128;
/// (`a op b`: `+ - * / % & | ^ << >>`, or `neg`; unsigned results below zero panic.)
#[js = "κσ.$bn.op"]
pub fn __bn_op(op: &str, a: JsAny, b: JsAny, signed: bool) -> u128;
/// (`sqrt`, `cbrt`, `nth_root`, `pow`, `abs`, `signum`, `gcd`, `lcm`, `div_floor`, `mod_floor`, `div_ceil`.)
#[js = "κσ.$bn.fn"]
pub fn __bn_fn(name: &str, a: JsAny, b: JsAny, signed: bool) -> u128;
/// (`a.modpow(e, m)`, floored as num-bigint's.)
#[js = "κσ.$bn.modpow"]
pub fn __bn_modpow(a: JsAny, e: JsAny, m: JsAny, signed: bool) -> u128;
/// (`bits`, `count_ones`.)
#[js = "κσ.$bn.num"]
pub fn __bn_num(name: &str, a: JsAny) -> u64;
/// (`trailing_zeros`: `None` for zero.)
#[js = "κσ.$bn.num"]
pub fn __bn_num_opt(name: &str, a: JsAny) -> Option<u64>;
/// (Bit `i` of the two's complement value.)
#[js = "κσ.$bn.bit"]
pub fn __bn_bit(a: JsAny, i: u64) -> bool;
/// (`a` with bit `i` set or cleared.)
#[js = "κσ.$bn.setBit"]
pub fn __bn_set_bit(a: JsAny, i: u64, value: bool) -> u128;
/// (The value as a number when it's within [lo, hi].)
#[js = "κσ.$bn.to"]
pub fn __bn_to(a: JsAny, lo: i128, hi: u128) -> Option<f64>;
/// (As `__bn_to`, for `to_u64` / `to_usize`: exact to 2^53, as a `u64` is.)
#[js = "κσ.$bn.to"]
pub fn __bn_to_u64(a: JsAny, lo: i128, hi: u128) -> Option<u64>;
/// (As `__bn_to`, for `to_i64` / `to_isize`.)
#[js = "κσ.$bn.to"]
pub fn __bn_to_i64(a: JsAny, lo: i128, hi: u128) -> Option<i64>;
/// (The nearest `f64`.)
#[js = "κσ.$bn.toF64"]
pub fn __bn_to_f64(a: JsAny) -> f64;
/// (`to_biguint()`: `None` below zero.)
#[js = "κσ.$bn.toUnsigned"]
pub fn __bn_to_unsigned(x: JsAny) -> Option<u128>;
/// (`to_bigint()`: `None` for a float that isn't finite.)
#[js = "κσ.$bn.toSigned"]
pub fn __bn_to_signed(x: JsAny) -> Option<u128>;
/// (`from_str_radix`: `None` when it fails.)
#[js = "κσ.$bn.parse"]
pub fn __bn_parse(s: &str, radix: u32, signed: bool) -> Option<u128>;
/// (Whether a failed parse was of an empty string.)
#[js = "κσ.$bn.parseEmpty"]
pub fn __bn_parse_empty(s: &str, signed: bool) -> bool;
/// (`to_str_radix`.)
#[js = "κσ.$bn.str"]
pub fn __bn_str(a: JsAny, radix: u32) -> String;
/// (Writes the value to a `Formatter` in `radix`, `prefix` with `{:#}`.)
#[js = "κσ.$bn.fmt"]
pub fn __bn_fmt(f: JsAny, a: JsAny, radix: u32, prefix: &str, upper: bool);

// ---- React (for the bundled `react` crate and `jsx!`)

/// A React node: what `jsx!` and `react::h` make, and what `ns.print_raw` shows.
pub struct ReactNode {}

/// (`React.createElement(tag, props, ...children)`: `tag` a string or a component.)
#[js = "κσ.$react.h"]
pub fn __react_h(tag: JsAny, props: JsAny, children: JsAny) -> ReactNode;
/// (Text, a number, `null` or an array as a node.)
#[js = "κσ.$react.node"]
pub fn __react_node(value: JsAny) -> ReactNode;
/// (A component: `f` called with its props' values in `names` order, kept per function.)
#[js = "κσ.$react.component"]
pub fn __react_component(f: JsAny, names: JsAny) -> JsAny;
/// (`React.useState(init)`: `[value, setter]`.)
#[js = "κσ.$react.useState"]
pub fn __react_use_state(init: JsAny) -> JsAny;
/// (`React.useEffect(f, deps)`.)
#[js = "κσ.$react.useEffect"]
pub fn __react_use_effect(f: JsAny, deps: JsAny);
/// (`React.useRef(init)`.)
#[js = "κσ.$react.useRef"]
pub fn __react_use_ref(init: JsAny) -> JsAny;
/// (Any value, as a typed `JsValue`.)
#[js = "κσ.$react.any"]
pub fn __react_any(value: JsAny) -> JsValue;
/// (Children written out in `jsx!`, marked so React doesn't ask them for keys.)
#[js = "κσ.$react.static"]
pub fn __react_static(nodes: Vec<ReactNode>) -> Vec<ReactNode>;
/// (`f(arg)` for a JS function value.)
#[js = "κσ.$react.call"]
pub fn __react_call(f: JsAny, arg: JsAny) -> JsAny;
/// (A `useState` setter called with the new state.)
#[js = "κσ.$react.setState"]
pub fn __react_set_state(f: JsAny, v: JsAny);
/// (A `useState` setter called with an updater of the state.)
#[js = "κσ.$react.updateState"]
pub fn __react_update_state(f: JsAny, g: JsAny);
/// (`r.current`.)
#[js = "κσ.$react.get"]
pub fn __react_get(r: JsAny) -> JsAny;
/// (`r.current = v`.)
#[js = "κσ.$react.set"]
pub fn __react_set(r: JsAny, v: JsAny);
/// (`React.useMemo(f, deps)`.)
#[js = "κσ.$react.useMemo"]
pub fn __react_use_memo(f: JsAny, deps: JsAny) -> JsAny;
/// (`React.useCallback(f, deps)`.)
#[js = "κσ.$react.useCallback"]
pub fn __react_use_callback(f: JsAny, deps: JsAny) -> JsAny;
/// (`React.useReducer(reducer, init)`: `[state, dispatch]`.)
#[js = "κσ.$react.useReducer"]
pub fn __react_use_reducer(reducer: JsAny, init: JsAny) -> JsAny;
/// (`React.createContext(default)`.)
#[js = "κσ.$react.createContext"]
pub fn __react_create_context(default: JsAny) -> JsAny;
/// (`React.useContext(ctx)`.)
#[js = "κσ.$react.useContext"]
pub fn __react_use_context(ctx: JsAny) -> JsAny;
/// (`<ctx.Provider value={value}>children</ctx.Provider>`.)
#[js = "κσ.$react.provide"]
pub fn __react_provide(ctx: JsAny, key: JsAny, value: JsAny, children: JsAny) -> ReactNode;

/// An IANA zone's offset from UTC, in seconds, at `ms` (for the bundled `chrono-tz`).
#[js = "κσ.$tzOffset"]
pub fn __tz_offset(zone: &str, ms: f64) -> i32;

/// Its abbreviation then (`BST`, `EDT`, or `+04` where there's none).
#[js = "κσ.$tzAbbr"]
pub fn __tz_abbr(zone: &str, ms: f64) -> String;

/// Whether the host knows the zone.
#[js = "κσ.$tzValid"]
pub fn __tz_valid(zone: &str) -> bool;

/// A zone's number in the runtime's list (`UTC` is 0).
#[js = "κσ.$tzIntern"]
pub fn __tz_intern(zone: &str) -> u32;

/// The zone with that number.
#[js = "κσ.$tzName"]
pub fn __tz_name(id: u32) -> String;

/// A float as serde_json writes it (for the bundled `serde_json`).
#[js = "κσ.$ryu"]
pub fn __json_float(x: f64) -> String;

/// Base64 of a string of Latin-1 characters.
#[js = "globalThis.btoa"]
pub fn btoa(data: &str) -> String;
/// The text a base64 string encodes.
#[js = "globalThis.atob"]
pub fn atob(base64: &str) -> String;
/// `a b&c` → `a%20b%26c`
#[js = "globalThis.encodeURIComponent"]
pub fn encode_uri_component(text: &str) -> String;
#[js = "globalThis.decodeURIComponent"]
pub fn decode_uri_component(text: &str) -> String;

// ---- JsValue

/// Any JS value, as in wasm-bindgen: what untyped NS functions return (`ns.args`, port reads,
/// `codingcontract.get_data`), `js::global(..)` and `JSON::parse::<JsValue>(..)`. Read it with
/// `as_string()`, `as_f64()` or `as_bool()`; turn it into a typed value with
/// `serde_wasm_bindgen::from_value(v)`. (Its methods are the runtime's `κσ.$jsv` helpers.)
pub struct JsValue {}

impl JsValue {
    /// The string, if the value is one.
    #[js = "asString"]
    pub fn as_string(&self) -> Option<String>;
    /// The number, if the value is one.
    #[js = "asF64"]
    pub fn as_f64(&self) -> Option<f64>;
    /// The boolean, if the value is one.
    #[js = "asBool"]
    pub fn as_bool(&self) -> Option<bool>;
    /// Whether the value is a string.
    #[js = "isString"]
    pub fn is_string(&self) -> bool;
    /// Whether the value is `undefined`.
    #[js = "isUndefined"]
    pub fn is_undefined(&self) -> bool;
    /// Whether the value is `null`.
    #[js = "isNull"]
    pub fn is_null(&self) -> bool;
    /// Whether the value is `null` or `undefined`.
    #[js = "isNullOrUndefined"]
    pub fn is_null_or_undefined(&self) -> bool;
    /// Whether the value is an object (not `null`): arrays and NS objects too.
    #[js = "isObject"]
    pub fn is_object(&self) -> bool;
    /// Whether the value is an array.
    #[js = "isArray"]
    pub fn is_array(&self) -> bool;
    /// Whether the value is a function.
    #[js = "isFunction"]
    pub fn is_function(&self) -> bool;
    /// Whether the value is a BigInt.
    #[js = "isBigint"]
    pub fn is_bigint(&self) -> bool;
    /// Whether the value is a symbol.
    #[js = "isSymbol"]
    pub fn is_symbol(&self) -> bool;
    /// Whether JS counts the value as true (`!!v`).
    #[js = "isTruthy"]
    pub fn is_truthy(&self) -> bool;
    /// Whether JS counts the value as false (`!v`).
    #[js = "isFalsy"]
    pub fn is_falsy(&self) -> bool;
    /// JS's `==`.
    #[js = "looseEq"]
    pub fn loose_eq(&self, other: &JsValue) -> bool;
    /// A description of the value for debugging (`"a"`, `5`, `[1, 2]`, `{"x":1}`).
    #[js = "asDebugString"]
    pub fn as_debug_string(&self) -> String;
    /// A JS string.
    #[js = "globalThis.String"]
    pub fn from_str(s: &str) -> JsValue;
    /// A JS number.
    #[js = "globalThis.Number"]
    pub fn from_f64(n: f64) -> JsValue;
    /// A JS boolean.
    #[js = "globalThis.Boolean"]
    pub fn from_bool(b: bool) -> JsValue;
    /// Any value as a JS value: numbers, strings and bools as themselves, a `Vec` as an array.
    #[js = "κσ.$jsv.$from"]
    pub fn from(value: JsAny) -> JsValue;
}

// ---- js_sys's typed wrappers and wasm-bindgen's `Closure`
//
// The same JS values a `JsValue` holds, typed as js_sys types them. A wrapper has `JsValue`'s
// methods too (as js_sys's `Deref`), a `JsValue` parameter takes it as it is, and
// `v.dyn_into::<Array>()` / `unchecked_into` / `dyn_ref` / `is_instance_of` convert between
// them (wasm-bindgen's `JsCast`, built into the compiler). Their `#[runtime]` methods and
// fallible functions are the runtime's `κσ.$jsv` helpers: a JS exception is the `Err`.

/// A JS array (`js_sys::Array`): items are `JsValue`s.
pub struct Array {}

impl Array {
    /// An empty array.
    #[js = "κσ.$jsv.$arrNew"]
    pub fn new() -> Array;
    /// An array of `length` `undefined`s.
    #[js = "κσ.$jsv.$arrNewLen"]
    pub fn new_with_length(length: u32) -> Array;
    /// An array of one value.
    #[js = "globalThis.Array.of"]
    pub fn of1(a: &JsValue) -> Array;
    /// An array of two values.
    #[js = "globalThis.Array.of"]
    pub fn of2(a: &JsValue, b: &JsValue) -> Array;
    /// An array of three values.
    #[js = "globalThis.Array.of"]
    pub fn of3(a: &JsValue, b: &JsValue, c: &JsValue) -> Array;
    /// An array of four values.
    #[js = "globalThis.Array.of"]
    pub fn of4(a: &JsValue, b: &JsValue, c: &JsValue, d: &JsValue) -> Array;
    /// An array of five values.
    #[js = "globalThis.Array.of"]
    pub fn of5(a: &JsValue, b: &JsValue, c: &JsValue, d: &JsValue, e: &JsValue) -> Array;
    /// An array of an iterable's or array-like's items (`Array.from`).
    #[js = "κσ.$jsv.$arrFrom"]
    pub fn from(value: &JsValue) -> Array;
    /// Whether the value is an array.
    #[js = "globalThis.Array.isArray"]
    pub fn is_array(value: &JsValue) -> bool;
    /// How many items it has.
    #[js = "length"]
    #[getter]
    pub fn length(&self) -> u32;
    /// The item at `index` (`undefined` past the end).
    #[js = "arrGet"]
    #[runtime]
    pub fn get(&self, index: u32) -> JsValue;
    /// Set the item at `index`.
    #[js = "arrSet"]
    #[runtime]
    pub fn set(&self, index: u32, value: JsValue);
    /// Remove the item at `index` (leaving a hole, as JS's `delete`).
    #[js = "arrDelete"]
    #[runtime]
    pub fn delete(&self, index: u32);
    /// Add an item at the end; the new length.
    #[js = "push"]
    pub fn push(&self, value: &JsValue) -> u32;
    /// Remove the last item (`undefined` when empty).
    #[js = "pop"]
    pub fn pop(&self) -> JsValue;
    /// Remove the first item (`undefined` when empty).
    #[js = "shift"]
    pub fn shift(&self) -> JsValue;
    /// Add an item at the start; the new length.
    #[js = "unshift"]
    pub fn unshift(&self, value: &JsValue) -> u32;
    /// Whether an item is `value` (from `from_index` on).
    #[js = "includes"]
    pub fn includes(&self, value: &JsValue, from_index: i32) -> bool;
    /// The index of the first item that is `value` (from `from_index` on), or -1.
    #[js = "indexOf"]
    pub fn index_of(&self, value: &JsValue, from_index: i32) -> i32;
    /// The index of the last item that is `value` (from `from_index` back), or -1.
    #[js = "lastIndexOf"]
    pub fn last_index_of(&self, value: &JsValue, from_index: i32) -> i32;
    /// The items as text, between `delimiter`s.
    #[js = "join"]
    pub fn join(&self, delimiter: &str) -> JsString;
    /// The items from `start` to `end` (exclusive), as a new array.
    #[js = "slice"]
    pub fn slice(&self, start: u32, end: u32) -> Array;
    /// Remove `delete_count` items at `start` and put `item` there; the removed items.
    #[js = "splice"]
    pub fn splice(&self, start: u32, delete_count: u32, item: &JsValue) -> Array;
    /// This array's items, then `array`'s, as a new array.
    #[js = "concat"]
    pub fn concat(&self, array: &Array) -> Array;
    /// Reverse the items in place; the same array.
    #[js = "reverse"]
    pub fn reverse(&self) -> Array;
    /// Sort the items in place as JS does (by their text); the same array.
    #[js = "sort"]
    pub fn sort(&self) -> Array;
    /// Set every item to `value`, from `start` to `end`; the same array.
    #[js = "fill"]
    pub fn fill(&self, value: &JsValue, start: u32, end: u32) -> Array;
    /// The nested arrays' items, `depth` levels down, as a new array.
    #[js = "flat"]
    pub fn flat(&self, depth: i32) -> Array;
    /// The items, in order.
    #[js = "arrIter"]
    #[runtime]
    pub fn iter(&self) -> JsIter;
    /// The items as a `Vec`.
    #[js = "arrToVec"]
    #[runtime]
    pub fn to_vec(&self) -> Vec<JsValue>;
    /// The items as text, between commas.
    #[js = "toString"]
    pub fn to_string(&self) -> JsString;
}

/// A JS object (`js_sys::Object`).
pub struct Object {}

impl Object {
    /// An empty object, `{}`.
    #[js = "κσ.$jsv.$objNew"]
    pub fn new() -> Object;
    /// Its own enumerable keys, as strings.
    #[js = "globalThis.Object.keys"]
    pub fn keys(object: &JsValue) -> Array;
    /// Its own enumerable values.
    #[js = "globalThis.Object.values"]
    pub fn values(object: &JsValue) -> Array;
    /// Its own enumerable `[key, value]` pairs.
    #[js = "globalThis.Object.entries"]
    pub fn entries(object: &JsValue) -> Array;
    /// An object of `[key, value]` pairs (fails on a value that isn't an iterable of pairs).
    #[js = "κσ.$jsv.$objFromEntries"]
    pub fn from_entries(entries: &JsValue) -> Result<Object, JsValue>;
    /// Copy `source`'s own enumerable properties into `target`; `target`.
    #[js = "globalThis.Object.assign"]
    pub fn assign(target: &JsValue, source: &JsValue) -> Object;
    /// Copy two sources' properties into `target`; `target`.
    #[js = "globalThis.Object.assign"]
    pub fn assign2(target: &JsValue, source1: &JsValue, source2: &JsValue) -> Object;
    /// A new object whose prototype is `prototype`.
    #[js = "globalThis.Object.create"]
    pub fn create(prototype: &JsValue) -> Object;
    /// Make the object's properties read-only; the same object.
    #[js = "globalThis.Object.freeze"]
    pub fn freeze(value: &JsValue) -> Object;
    /// Whether the object is frozen.
    #[js = "globalThis.Object.isFrozen"]
    pub fn is_frozen(value: &JsValue) -> bool;
    /// Stop properties being added or removed; the same object.
    #[js = "globalThis.Object.seal"]
    pub fn seal(value: &JsValue) -> Object;
    /// JS's `Object.is` (`===`, except that NaN is NaN and 0 isn't -0).
    #[js = "globalThis.Object.is"]
    pub fn is(a: &JsValue, b: &JsValue) -> bool;
    /// The object's prototype.
    #[js = "globalThis.Object.getPrototypeOf"]
    pub fn get_prototype_of(value: &JsValue) -> Object;
    /// Whether the object has its own property `property`.
    #[js = "objHasOwn"]
    #[runtime]
    pub fn has_own_property(&self, property: &JsValue) -> bool;
    /// `"[object Object]"`, or the object's own `toString`.
    #[js = "toString"]
    pub fn to_string(&self) -> JsString;
}

/// JS's `Reflect` (`js_sys::Reflect`): properties by key, failing as JS would.
pub struct Reflect {}

impl Reflect {
    /// The property `key` of `target` (`undefined` when missing); `Err` when `target` isn't
    /// an object.
    #[js = "κσ.$jsv.$reflectGet"]
    pub fn get(target: &JsValue, key: &JsValue) -> Result<JsValue, JsValue>;
    /// The item at `index` of `target`.
    #[js = "κσ.$jsv.$reflectGet"]
    pub fn get_u32(target: &JsValue, index: u32) -> Result<JsValue, JsValue>;
    /// The item at `index` of `target`.
    #[js = "κσ.$jsv.$reflectGet"]
    pub fn get_f64(target: &JsValue, index: f64) -> Result<JsValue, JsValue>;
    /// Set the property `key` of `target`; whether it was set.
    #[js = "κσ.$jsv.$reflectSet"]
    pub fn set(target: &JsValue, key: &JsValue, value: &JsValue) -> Result<bool, JsValue>;
    /// Set the item at `index` of `target`; whether it was set.
    #[js = "κσ.$jsv.$reflectSet"]
    pub fn set_u32(target: &JsValue, index: u32, value: &JsValue) -> Result<bool, JsValue>;
    /// Set the item at `index` of `target`; whether it was set.
    #[js = "κσ.$jsv.$reflectSet"]
    pub fn set_f64(target: &JsValue, index: f64, value: &JsValue) -> Result<bool, JsValue>;
    /// Whether `target` has the property `key` (its own or inherited).
    #[js = "κσ.$jsv.$reflectHas"]
    pub fn has(target: &JsValue, key: &JsValue) -> Result<bool, JsValue>;
    /// Remove the property `key` of `target`; whether it's gone.
    #[js = "κσ.$jsv.$reflectDelete"]
    pub fn delete_property(target: &JsValue, key: &JsValue) -> Result<bool, JsValue>;
    /// `target`'s own keys, strings and symbols.
    #[js = "κσ.$jsv.$reflectOwnKeys"]
    pub fn own_keys(target: &JsValue) -> Result<Array, JsValue>;
    /// `target`'s prototype.
    #[js = "κσ.$jsv.$reflectProto"]
    pub fn get_prototype_of(target: &JsValue) -> Result<Object, JsValue>;
    /// Call `target` with `this_argument` as `this` and the items of `arguments_list`.
    #[js = "κσ.$jsv.$reflectApply"]
    pub fn apply(target: &JsValue, this_argument: &JsValue, arguments_list: &JsValue) -> Result<JsValue, JsValue>;
    /// `new target(..arguments_list)`.
    #[js = "κσ.$jsv.$reflectConstruct"]
    pub fn construct(target: &JsValue, arguments_list: &JsValue) -> Result<JsValue, JsValue>;
}

/// A JS function (`js_sys::Function`).
pub struct Function {}

impl Function {
    /// A function with no parameters, of JS source.
    #[js = "new globalThis.Function"]
    pub fn new_no_args(body: &str) -> Function;
    /// A function of JS source, its parameters written `"a, b"`.
    #[js = "new globalThis.Function"]
    pub fn new_with_args(args: &str, body: &str) -> Function;
    /// Call it with `context` as `this` and no arguments; `Err` of what it throws.
    #[js = "fnCall"]
    #[runtime]
    pub fn call0(&self, context: &JsValue) -> Result<JsValue, JsValue>;
    /// Call it with one argument.
    #[js = "fnCall"]
    #[runtime]
    pub fn call1(&self, context: &JsValue, arg1: &JsValue) -> Result<JsValue, JsValue>;
    /// Call it with two arguments.
    #[js = "fnCall"]
    #[runtime]
    pub fn call2(&self, context: &JsValue, arg1: &JsValue, arg2: &JsValue) -> Result<JsValue, JsValue>;
    /// Call it with three arguments.
    #[js = "fnCall"]
    #[runtime]
    pub fn call3(&self, context: &JsValue, arg1: &JsValue, arg2: &JsValue, arg3: &JsValue) -> Result<JsValue, JsValue>;
    /// Call it with the items of `args`.
    #[js = "fnApply"]
    #[runtime]
    pub fn apply(&self, context: &JsValue, args: &Array) -> Result<JsValue, JsValue>;
    /// A copy with `this` fixed to `context`.
    #[js = "bind"]
    pub fn bind(&self, context: &JsValue) -> Function;
    /// How many parameters it declares.
    #[js = "length"]
    #[getter]
    pub fn length(&self) -> u32;
    /// Its name.
    #[js = "name"]
    #[getter]
    pub fn name(&self) -> JsString;
}

/// A JS string (`js_sys::JsString`). `String::from(s)` / `s.into()` / `s.as_string()` make a
/// Rust `String` of it.
pub struct JsString {}

impl JsString {
    /// A JS string of a Rust one (or of a `char`).
    #[js = "globalThis.String"]
    pub fn from(s: JsAny) -> JsString;
    /// Its length in UTF-16 units.
    #[js = "length"]
    #[getter]
    pub fn length(&self) -> u32;
    /// Whether it's empty.
    #[js = "strIsEmpty"]
    #[runtime]
    pub fn is_empty(&self) -> bool;
    /// The text, upper-cased.
    #[js = "toUpperCase"]
    pub fn to_upper_case(&self) -> JsString;
    /// The text, lower-cased.
    #[js = "toLowerCase"]
    pub fn to_lower_case(&self) -> JsString;
    /// The text without leading and trailing whitespace.
    #[js = "trim"]
    pub fn trim(&self) -> JsString;
    /// Whether it contains `search` (from `position` on).
    #[js = "includes"]
    pub fn includes(&self, search: &str, position: i32) -> bool;
    /// Whether it starts with `search` (at `position`).
    #[js = "startsWith"]
    pub fn starts_with(&self, search: &str, position: u32) -> bool;
    /// Whether it ends with `search` (counting `length` units).
    #[js = "endsWith"]
    pub fn ends_with(&self, search: &str, length: i32) -> bool;
    /// The index of `search` (from `from_index` on), or -1.
    #[js = "indexOf"]
    pub fn index_of(&self, search: &str, from_index: i32) -> i32;
    /// The UTF-16 units from `start` to `end` (exclusive).
    #[js = "slice"]
    pub fn slice(&self, start: u32, end: u32) -> JsString;
    /// The pieces between `separator`s.
    #[js = "split"]
    pub fn split(&self, separator: &str) -> Array;
    /// This text, then `other`.
    #[js = "concat"]
    pub fn concat(&self, other: &JsValue) -> JsString;
    /// The text (`String::from(s)`).
    #[js = "strText"]
    #[runtime]
    pub fn to_string(&self) -> String;
}

/// A Rust closure handed to JS (`wasm_bindgen::closure::Closure`). Here it's the JS function
/// itself: JS's garbage collector keeps it alive, so `forget()` does nothing and dropping it
/// doesn't invalidate it.
pub struct Closure {}

impl Closure {
    /// The closure as a JS function.
    #[js = "κσ.$jsv.$from"]
    pub fn new(f: JsAny) -> Closure;
    /// A boxed closure (`Box::new(|x| ..) as Box<dyn FnMut(JsValue)>`) as a JS function.
    #[js = "κσ.$jsv.$from"]
    pub fn wrap(f: JsAny) -> Closure;
    /// A closure called at most once.
    #[js = "κσ.$jsv.$from"]
    pub fn once(f: JsAny) -> Closure;
    /// A closure called at most once, as a JS function value.
    #[js = "κσ.$jsv.$from"]
    pub fn once_into_js(f: JsAny) -> JsValue;
    /// The function as a `JsValue` (then `.unchecked_ref::<Function>()`).
    #[js = "from"]
    #[runtime]
    pub fn as_ref(&self) -> JsValue;
    /// The function as a `JsValue`, giving up the `Closure`.
    #[js = "from"]
    #[runtime]
    pub fn into_js_value(self) -> JsValue;
    /// Keep the function alive for good (it already is).
    #[js = "forget"]
    #[runtime]
    pub fn forget(self);
}

// ---- globals by name

/// A property of `globalThis`, untyped (`None`-like `undefined` when it isn't set): state
/// shared between scripts.
/// A deep copy (`structuredClone`), with the argument's type: JS values (`JsValue`, NS objects)
/// as the browser copies them, Rust values by their `Clone`.
#[js = "κσ.$structuredClone"]
pub fn structured_clone(value: JsValue) -> JsValue;

#[js = "κσ.$global"]
pub fn global(name: &str) -> JsValue;
/// Set a property of `globalThis`.
#[js = "κσ.$setGlobal"]
pub fn set_global(name: &str, value: JsValue);

// ---- storage

/// `local_storage()` (kept across reloads) and `session_storage()` (this tab only).
pub struct Storage {
    /// How many keys are stored.
    #[js = "length"]
    pub length: u32,
}

impl Storage {
    /// The value stored under `key`, if any.
    #[js = "getItem"]
    pub fn get_item(&self, key: &str) -> Option<String>;
    #[js = "setItem"]
    pub fn set_item(&self, key: &str, value: &str);
    #[js = "removeItem"]
    pub fn remove_item(&self, key: &str);
    #[js = "clear"]
    pub fn clear(&self);
    /// The `index`th key.
    #[js = "key"]
    pub fn key(&self, index: u32) -> Option<String>;
}

/// The browser's `localStorage`: strings by key, kept across reloads.
#[js = "globalThis.localStorage"]
#[getter]
pub fn local_storage() -> Storage;
/// The browser's `sessionStorage`: strings by key, for this tab.
#[js = "globalThis.sessionStorage"]
#[getter]
pub fn session_storage() -> Storage;

// ---- the page (`document()` and `window()` cost 25 GB in Bitburner, as in JS)

/// The page's `document`.
#[js = "globalThis.document"]
#[getter]
pub fn document() -> Document;
/// The browser `window`.
#[js = "globalThis.window"]
#[getter]
pub fn window() -> Window;
#[js = "globalThis.location"]
#[getter]
pub fn location() -> Location;
#[js = "globalThis.navigator"]
#[getter]
pub fn navigator() -> Navigator;
#[js = "globalThis.history"]
#[getter]
pub fn history() -> History;
#[js = "globalThis.screen"]
#[getter]
pub fn screen() -> Screen;

pub struct Document {
    #[js = "body"]
    pub body: Element,
    #[js = "head"]
    pub head: Element,
    /// The `<html>` element.
    #[js = "documentElement"]
    pub document_element: Element,
    #[js = "title"]
    pub title: String,
    /// The element with focus.
    #[js = "activeElement"]
    pub active_element: Option<Element>,
}

impl Document {
    /// The first element matching a CSS selector.
    #[js = "querySelector"]
    pub fn query_selector(&self, selector: &str) -> Option<Element>;
    /// Every element matching a CSS selector.
    #[js = "querySelectorAll"]
    #[array]
    pub fn query_selector_all(&self, selector: &str) -> Vec<Element>;
    #[js = "getElementById"]
    pub fn get_element_by_id(&self, id: &str) -> Option<Element>;
    #[js = "getElementsByClassName"]
    #[array]
    pub fn get_elements_by_class_name(&self, names: &str) -> Vec<Element>;
    #[js = "getElementsByTagName"]
    #[array]
    pub fn get_elements_by_tag_name(&self, tag: &str) -> Vec<Element>;
    /// A new element (`"div"`), not yet in the page.
    #[js = "createElement"]
    pub fn create_element(&self, tag: &str) -> Element;
    /// Call `handler` for each `event` (`"keydown"`, `"click"`, ..).
    #[js = "addEventListener"]
    pub fn add_event_listener(&self, event: &str, handler: impl Fn(Event));
}

/// An element of the page.
pub struct Element {
    #[js = "id"]
    pub id: String,
    #[js = "className"]
    pub class_name: String,
    #[js = "tagName"]
    pub tag_name: String,
    #[js = "textContent"]
    pub text_content: String,
    #[js = "innerText"]
    pub inner_text: String,
    #[js = "innerHTML"]
    pub inner_html: String,
    #[js = "outerHTML"]
    pub outer_html: String,
    /// An `<input>`'s value.
    #[js = "value"]
    pub value: String,
    /// A checkbox's state.
    #[js = "checked"]
    pub checked: bool,
    #[js = "disabled"]
    pub disabled: bool,
    #[js = "hidden"]
    pub hidden: bool,
    #[js = "children"]
    #[array]
    pub children: Vec<Element>,
    #[js = "parentElement"]
    pub parent_element: Option<Element>,
    #[js = "firstElementChild"]
    pub first_element_child: Option<Element>,
    #[js = "lastElementChild"]
    pub last_element_child: Option<Element>,
    #[js = "nextElementSibling"]
    pub next_element_sibling: Option<Element>,
    #[js = "previousElementSibling"]
    pub previous_element_sibling: Option<Element>,
    #[js = "classList"]
    pub class_list: ClassList,
    #[js = "style"]
    pub style: CssStyle,
    #[js = "clientWidth"]
    pub client_width: f64,
    #[js = "clientHeight"]
    pub client_height: f64,
    #[js = "offsetWidth"]
    pub offset_width: f64,
    #[js = "offsetHeight"]
    pub offset_height: f64,
    #[js = "scrollTop"]
    pub scroll_top: f64,
    #[js = "scrollHeight"]
    pub scroll_height: f64,
}

impl Element {
    #[js = "querySelector"]
    pub fn query_selector(&self, selector: &str) -> Option<Element>;
    #[js = "querySelectorAll"]
    #[array]
    pub fn query_selector_all(&self, selector: &str) -> Vec<Element>;
    /// The nearest ancestor (or itself) matching a selector.
    #[js = "closest"]
    pub fn closest(&self, selector: &str) -> Option<Element>;
    #[js = "matches"]
    pub fn matches(&self, selector: &str) -> bool;
    #[js = "getAttribute"]
    pub fn get_attribute(&self, name: &str) -> Option<String>;
    #[js = "setAttribute"]
    pub fn set_attribute(&self, name: &str, value: &str);
    #[js = "removeAttribute"]
    pub fn remove_attribute(&self, name: &str);
    #[js = "hasAttribute"]
    pub fn has_attribute(&self, name: &str) -> bool;
    /// Add `child` as the last child (moving it if it's in the page).
    #[js = "appendChild"]
    pub fn append_child(&self, child: &Element);
    #[js = "removeChild"]
    pub fn remove_child(&self, child: &Element);
    /// `"beforebegin"`, `"afterbegin"`, `"beforeend"` or `"afterend"`.
    #[js = "insertAdjacentHTML"]
    pub fn insert_adjacent_html(&self, position: &str, html: &str);
    /// Take it out of the page.
    #[js = "remove"]
    pub fn remove(&self);
    #[js = "click"]
    pub fn click(&self);
    #[js = "focus"]
    pub fn focus(&self);
    #[js = "blur"]
    pub fn blur(&self);
    #[js = "scrollIntoView"]
    pub fn scroll_into_view(&self);
    #[js = "getBoundingClientRect"]
    pub fn get_bounding_client_rect(&self) -> DomRect;
    #[js = "addEventListener"]
    pub fn add_event_listener(&self, event: &str, handler: impl Fn(Event));
}

/// An element's classes.
pub struct ClassList {
    #[js = "length"]
    pub length: u32,
}

impl ClassList {
    #[js = "add"]
    pub fn add(&self, name: &str);
    #[js = "remove"]
    pub fn remove(&self, name: &str);
    #[js = "contains"]
    pub fn contains(&self, name: &str) -> bool;
    /// Add it if it's missing, else remove it; whether it's there now.
    #[js = "toggle"]
    pub fn toggle(&self, name: &str) -> bool;
}

/// An element's inline style (or a computed one).
pub struct CssStyle {
    #[js = "cssText"]
    pub css_text: String,
    #[js = "display"]
    pub display: String,
    #[js = "color"]
    pub color: String,
    #[js = "backgroundColor"]
    pub background_color: String,
    #[js = "width"]
    pub width: String,
    #[js = "height"]
    pub height: String,
    #[js = "visibility"]
    pub visibility: String,
}

impl CssStyle {
    /// A property by its CSS name (`"background-color"`).
    #[js = "getPropertyValue"]
    pub fn get_property_value(&self, name: &str) -> String;
    #[js = "setProperty"]
    pub fn set_property(&self, name: &str, value: &str);
    #[js = "removeProperty"]
    pub fn remove_property(&self, name: &str) -> String;
}

/// An element's box, in pixels from the viewport's top left.
pub struct DomRect {
    #[js = "x"]
    pub x: f64,
    #[js = "y"]
    pub y: f64,
    #[js = "width"]
    pub width: f64,
    #[js = "height"]
    pub height: f64,
    #[js = "top"]
    pub top: f64,
    #[js = "left"]
    pub left: f64,
    #[js = "right"]
    pub right: f64,
    #[js = "bottom"]
    pub bottom: f64,
}

/// What an event handler gets. Fields that don't apply to the event are `undefined`.
pub struct Event {
    /// `"click"`, `"keydown"`, ..
    #[js = "type"]
    pub r#type: String,
    #[js = "target"]
    pub target: Element,
    /// A key event's key (`"Enter"`, `"a"`).
    #[js = "key"]
    pub key: String,
    #[js = "ctrlKey"]
    pub ctrl_key: bool,
    #[js = "shiftKey"]
    pub shift_key: bool,
    #[js = "altKey"]
    pub alt_key: bool,
    /// A mouse event's position in the viewport.
    #[js = "clientX"]
    pub client_x: f64,
    #[js = "clientY"]
    pub client_y: f64,
}

impl Event {
    #[js = "preventDefault"]
    pub fn prevent_default(&self);
    #[js = "stopPropagation"]
    pub fn stop_propagation(&self);
}

/// The browser window.
pub struct Window {
    #[js = "innerWidth"]
    pub inner_width: f64,
    #[js = "innerHeight"]
    pub inner_height: f64,
    #[js = "outerWidth"]
    pub outer_width: f64,
    #[js = "outerHeight"]
    pub outer_height: f64,
    #[js = "devicePixelRatio"]
    pub device_pixel_ratio: f64,
    #[js = "scrollX"]
    pub scroll_x: f64,
    #[js = "scrollY"]
    pub scroll_y: f64,
    #[js = "document"]
    pub document: Document,
    #[js = "location"]
    pub location: Location,
    #[js = "navigator"]
    pub navigator: Navigator,
    #[js = "history"]
    pub history: History,
    #[js = "screen"]
    pub screen: Screen,
    #[js = "localStorage"]
    pub local_storage: Storage,
    #[js = "sessionStorage"]
    pub session_storage: Storage,
}

impl Window {
    #[js = "alert"]
    pub fn alert(&self, message: &str);
    #[js = "confirm"]
    pub fn confirm(&self, message: &str) -> bool;
    #[js = "prompt"]
    pub fn prompt(&self, message: &str, #[optional] default: &str) -> Option<String>;
    /// Open a URL in a new tab (or `target`).
    #[js = "open"]
    pub fn open(&self, url: &str, #[optional] target: &str);
    #[js = "scrollTo"]
    pub fn scroll_to(&self, x: f64, y: f64);
    #[js = "scrollBy"]
    pub fn scroll_by(&self, x: f64, y: f64);
    #[js = "focus"]
    pub fn focus(&self);
    /// The style an element ends up with.
    #[js = "getComputedStyle"]
    pub fn get_computed_style(&self, element: &Element) -> CssStyle;
    /// Whether a media query matches (`"(prefers-color-scheme: dark)"`).
    #[js = "matchMedia"]
    pub fn match_media(&self, query: &str) -> MediaQueryList;
    #[js = "addEventListener"]
    pub fn add_event_listener(&self, event: &str, handler: impl Fn(Event));
    #[js = "requestAnimationFrame"]
    pub fn request_animation_frame(&self, handler: impl Fn(f64)) -> f64;
}

/// What a `request_idle_callback` handler gets: how long it may still run.
pub struct IdleDeadline {
    /// Whether the handler runs because its timeout passed rather than because the browser is
    /// idle.
    #[js = "didTimeout"]
    pub did_timeout: bool,
}

impl IdleDeadline {
    /// Milliseconds left in this idle period (0 once it is over).
    #[js = "timeRemaining"]
    pub fn time_remaining(&self) -> f64;
}

pub struct MediaQueryList {
    #[js = "matches"]
    pub matches: bool,
    #[js = "media"]
    pub media: String,
}

/// The page's address.
pub struct Location {
    #[js = "href"]
    pub href: String,
    #[js = "protocol"]
    pub protocol: String,
    #[js = "host"]
    pub host: String,
    #[js = "hostname"]
    pub hostname: String,
    #[js = "port"]
    pub port: String,
    #[js = "pathname"]
    pub pathname: String,
    #[js = "search"]
    pub search: String,
    #[js = "hash"]
    pub hash: String,
    #[js = "origin"]
    pub origin: String,
}

impl Location {
    #[js = "reload"]
    pub fn reload(&self);
    #[js = "assign"]
    pub fn assign(&self, url: &str);
    #[js = "replace"]
    pub fn replace(&self, url: &str);
}

/// The browser.
pub struct Navigator {
    #[js = "userAgent"]
    pub user_agent: String,
    #[js = "language"]
    pub language: String,
    #[js = "languages"]
    #[array]
    pub languages: Vec<String>,
    /// CPU threads.
    #[js = "hardwareConcurrency"]
    pub hardware_concurrency: u32,
    #[js = "onLine"]
    pub on_line: bool,
    #[js = "clipboard"]
    pub clipboard: Clipboard,
}

pub struct Clipboard {}

impl Clipboard {
    /// Copy text (`.await` it).
    #[js = "writeText"]
    pub async fn write_text(&self, text: &str);
    /// The copied text (`.await` it; the browser may ask the player first).
    #[js = "readText"]
    pub async fn read_text(&self) -> String;
}

pub struct History {
    #[js = "length"]
    pub length: u32,
}

impl History {
    #[js = "back"]
    pub fn back(&self);
    #[js = "forward"]
    pub fn forward(&self);
    #[js = "go"]
    pub fn go(&self, delta: i32);
}

pub struct Screen {
    #[js = "width"]
    pub width: f64,
    #[js = "height"]
    pub height: f64,
    #[js = "availWidth"]
    pub avail_width: f64,
    #[js = "availHeight"]
    pub avail_height: f64,
    #[js = "colorDepth"]
    pub color_depth: f64,
}

// ---- URLs and fetch

/// A parsed URL: `Url::parse("https://a.b/c?d=1")`.
pub struct Url {
    #[js = "href"]
    pub href: String,
    #[js = "protocol"]
    pub protocol: String,
    #[js = "host"]
    pub host: String,
    #[js = "hostname"]
    pub hostname: String,
    #[js = "port"]
    pub port: String,
    #[js = "pathname"]
    pub pathname: String,
    #[js = "search"]
    pub search: String,
    #[js = "hash"]
    pub hash: String,
    #[js = "origin"]
    pub origin: String,
    #[js = "username"]
    pub username: String,
    #[js = "password"]
    pub password: String,
    /// The query, by name.
    #[js = "searchParams"]
    pub search_params: UrlSearchParams,
}

impl Url {
    /// The URL, or `None` if `text` isn't one (relative ones need `base`).
    #[js = "κσ.$urlParse"]
    pub fn parse(text: &str, #[optional] base: &str) -> Option<Url>;
    #[js = "toString"]
    pub fn to_string(&self) -> String;
}

/// A query string's parameters (`a=1&b=2`).
pub struct UrlSearchParams {
    #[js = "size"]
    pub size: u32,
}

impl UrlSearchParams {
    /// From a query string (`"a=1&b=2"`, a leading `?` is fine).
    #[js = "new globalThis.URLSearchParams"]
    pub fn new(query: &str) -> UrlSearchParams;
    #[js = "get"]
    pub fn get(&self, name: &str) -> Option<String>;
    #[js = "getAll"]
    pub fn get_all(&self, name: &str) -> Vec<String>;
    #[js = "has"]
    pub fn has(&self, name: &str) -> bool;
    #[js = "set"]
    pub fn set(&self, name: &str, value: &str);
    #[js = "append"]
    pub fn append(&self, name: &str, value: &str);
    #[js = "delete"]
    pub fn delete(&self, name: &str);
    #[js = "sort"]
    pub fn sort(&self);
    /// `a=1&b=2`
    #[js = "toString"]
    pub fn to_string(&self) -> String;
}

/// `fetch(url).await`: an HTTP response.
pub struct Response {
    /// Whether the status is 200-299.
    #[js = "ok"]
    pub ok: bool,
    #[js = "status"]
    pub status: u16,
    #[js = "statusText"]
    pub status_text: String,
    #[js = "url"]
    pub url: String,
}

impl Response {
    /// The body as text (`.await` it); `JSON::parse::<T>(&text)` reads JSON into a type.
    #[js = "text"]
    pub async fn text(&self) -> String;
    /// The body as an untyped JSON value.
    #[js = "json"]
    pub async fn json(&self) -> JsValue;
}

/// Request a URL (`.await` it). `init` is fetch's options object (`method`, `headers`, `body`).
#[js = "globalThis.fetch"]
pub async fn fetch(url: &str, #[optional] init: JsValue) -> Response;
