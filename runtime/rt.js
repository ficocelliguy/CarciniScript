// CarciniScript runtime. Installs `globalThis.κσ` once. Works as a classic script (Bitburner
// injects it like RapydScript's baselib) or as a side-effect ES module import.
//
// Every helper name starts with `$` so none collide with Netscript function names: Bitburner's
// RAM calculator charges for any identifier that matches an NS function, member properties included.
(function () {
  "use strict";
  if (globalThis.κσ) return;

  // A Rust panic. Hosts show an uncaught error as `String(e)` or `e.stack`, so both are rustc's
  // report (the name is empty); the JS stack stays at `jsStack`. `panicMessage` and `location`
  // are the parts.
  class CarciniPanic extends Error {
    constructor(message, location) {
      const report =
        `thread '${threadName}' panicked at ${location}:\n${message}\n` +
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";
      super(report);
      this.name = "";
      this.panicMessage = message;
      this.location = location;
      asReport(this, report);
    }
  }

  // A raw pointer into a container: the place is `b[i]` (an element of a Vec, array or slice, a
  // field `"f"` of a struct, a cell's `0`). `[0]` / `[1]` read and write the place, as a cell or
  // slot does, so every path that takes a cell takes a pointer. Access to an element is
  // bounds-checked where Rust's would be undefined behavior (`loc`: where the pointer was made);
  // pointer arithmetic itself isn't, so one-past-the-end pointers and `p < end` loops work.
  const bufIds = new WeakMap();
  let nextBufId = 1;
  function bufId(o) {
    if (o === null || (typeof o !== "object" && typeof o !== "function")) return String(o);
    let id = bufIds.get(o);
    if (id === undefined) {
      id = nextBufId++;
      bufIds.set(o, id);
    }
    return id;
  }
  const SPARE = Symbol("spare");
  class Ptr {
    // `proj`: the fields of the element the pointer reaches into, after a cast from a pointer to
    // a transparent wrapper (`MaybeUninit<u8>`) to what it wraps.
    constructor(b, i, loc, proj) {
      this.b = b;
      this.i = i;
      this.loc = loc;
      if (proj !== undefined) this.proj = proj;
    }
    $k() {
      const a = this.b;
      const i = this.i;
      if (typeof i === "number" && Array.isArray(a) && !(i >= 0 && i < a.length)) {
        throw new CarciniPanic(`pointer access out of bounds: the buffer's len is ${a.length} but the offset is ${i}`, this.loc);
      }
      return i;
    }
    get 0() {
      return this.$r();
    }
    set 0(v) {
      this.$s(v);
    }
    get 1() {
      return this.$r();
    }
    set 1(v) {
      this.$s(v);
    }
    // (A Vec's spare capacity, past its length, is kept aside until `set_len` takes it in, so
    // writes there don't change `len()`.)
    $r() {
      const v = this.$raw();
      if (this.proj === undefined) return v;
      let o = v;
      for (const k of this.proj) o = o[k];
      return o;
    }
    $raw() {
      const a = this.b;
      const i = this.i;
      if (typeof i === "number" && Array.isArray(a) && i >= a.length && a[SPARE]?.has(i)) return a[SPARE].get(i);
      return a[this.$k()];
    }
    $s(v) {
      if (this.proj !== undefined) {
        let o = this.$raw();
        for (let j = 0; j < this.proj.length - 1; j++) o = o[this.proj[j]];
        o[this.proj[this.proj.length - 1]] = v;
        return;
      }
      const a = this.b;
      const i = this.$w();
      if (typeof i === "number" && Array.isArray(a) && i >= a.length) {
        (a[SPARE] ??= new Map()).set(i, v);
        return;
      }
      a[i] = v;
    }
    // (A write may go past the end, into what Rust would have reserved: the array grows.)
    $w() {
      const i = this.i;
      if (typeof i === "number" && Array.isArray(this.b) && !(i >= 0)) return this.$k();
      return i;
    }
    // (Raw pointers are `Copy`, compared and hashed by where they point.)
    $clone() {
      if (this.it instanceof CharRangeIt) {
        const r = this.it;
        return new Iter(new CharRangeIt(r.i, r.hi, r.incl, r.c));
      }
      return this;
    }
    $eq(o) {
      return ptrEq(this, o);
    }
    $cmp(o) {
      return ptrCmp(this, o);
    }
    toJSON() {
      return `$ptr${bufId(this.b)}:${this.i}`;
    }
  }
  // A pointer to a value no container holds (a struct local, a `Box`): `[0]` is the object, and
  // a write replaces its contents in place, so every holder sees it.
  class ObjPtr extends Ptr {
    constructor(o) {
      super([o], 0, "<unknown>");
    }
    get 0() {
      return this.b[0];
    }
    set 0(v) {
      $replace(this.b[0], v);
    }
    get 1() {
      return this.b[0];
    }
    set 1(v) {
      $replace(this.b[0], v);
    }
    toJSON() {
      return `$ptr${bufId(this.b[0])}`;
    }
  }
  // `p.cast::<[T; N]>()` of a `*const T`: reads and writes `N` elements from `p` on as an array.
  class GatherPtr extends Ptr {
    constructor(b, i, loc, n, proj) {
      super(b, i, loc, proj);
      this.n = n;
    }
    $at(j) {
      return new Ptr(this.b, this.i + j, this.loc, this.proj);
    }
    $r() {
      const out = [];
      for (let j = 0; j < this.n; j++) out.push(this.$at(j).$r());
      return out;
    }
    $s(v) {
      for (let j = 0; j < this.n; j++) this.$at(j).$s(v[j]);
    }
  }
  // `NonNull::dangling()`: a pointer that may be compared but not read or written through.
  class DanglingPtr extends Ptr {
    constructor() {
      super([], 0, "<unknown>");
    }
    get 0() {
      throw new CarciniPanic("dangling pointer dereferenced (`NonNull::dangling()` points at nothing)", "<unknown>");
    }
    set 0(v) {
      throw new CarciniPanic("dangling pointer dereferenced (`NonNull::dangling()` points at nothing)", "<unknown>");
    }
    get 1() {
      return this[0];
    }
    set 1(v) {
      this[0] = v;
    }
  }
  const DANGLING = new DanglingPtr();
  // What a pointer points at, for comparing: an `ObjPtr`'s object is the object itself.
  function ptrTarget(p) {
    return p instanceof ObjPtr ? p.b[0] : p;
  }
  function ptrEq(a, b) {
    a = ptrTarget(a);
    b = ptrTarget(b);
    if (a instanceof Ptr || b instanceof Ptr) {
      return a instanceof Ptr && b instanceof Ptr && a.b === b.b && a.i === b.i;
    }
    return a === b || (a != null && b != null && (a.$base ?? a) === (b.$base ?? b));
  }
  function ptrCmp(a, b) {
    if (a instanceof Ptr && b instanceof Ptr && a.b === b.b && typeof a.i === "number") {
      return Math.sign(a.i - b.i);
    }
    return ptrEq(a, b) ? 0 : 1;
  }
  // `*r = v` for a struct, enum or collection place: the object keeps its identity.
  function $replace(target, value) {
    if (target === value) return;
    if (Array.isArray(target)) {
      // (A view of part of a `Vec`, `*arr = [..]` through a `&mut [T; N]`: same length.)
      if (target[VIEW]) {
        for (let i = 0; i < target.length; i++) target[i] = value[i];
        return;
      }
      const items = Array.from(value);
      target.length = 0;
      for (const x of items) target.push(x);
      return;
    }
    for (const k of Object.keys(target)) delete target[k];
    Object.assign(target, value);
    // (An enum whose variants are classes of their own: the new variant's.)
    if (value !== null && typeof value === "object" && Object.getPrototypeOf(target) !== Object.getPrototypeOf(value)) {
      Object.setPrototypeOf(target, Object.getPrototypeOf(value));
    }
  }

  // `fn main() -> Result<..>` returned `Err(e)`: rustc's `Error: {e:?}`, shown like a panic.
  class CarciniError extends Error {
    constructor(report) {
      super(report);
      this.name = "";
      asReport(this, report);
    }
  }

  function asReport(e, report) {
    e.jsStack = e.stack;
    Object.defineProperty(e, "stack", { value: report, writable: true, configurable: true });
  }

  // `std::process::exit(code)`: unwinds to the host, which ends the script with `exitCode`.
  class CarciniExit extends Error {
    constructor(code) {
      super(`process exited with code ${code}`);
      this.name = "CarciniExit";
      this.exitCode = code;
    }
  }
  // (`Intl` formatters by zone, for chrono-tz: making one is slow.)
  const tzFormats = new Map();
  const tzNames = ["UTC"];
  function tzFormat(zone, loc) {
    const k = zone + "|" + loc;
    let f = tzFormats.get(k);
    if (!f) {
      f = new Intl.DateTimeFormat(loc, {
        timeZone: zone,
        hourCycle: "h23",
        year: "numeric",
        month: "numeric",
        day: "numeric",
        hour: "numeric",
        minute: "numeric",
        second: "numeric",
      });
      tzFormats.set(k, f);
    }
    return f;
  }
  // `std::env::args()`: what the host set with `$setArgs` (the program's name first).
  let argv = ["main"];

  let outSink = (line) => console.log(line);
  let errSink = (line) => console.error(line);
  let outBuf = "";
  let errBuf = "";

  function write(chunk, isErr) {
    let buf = (isErr ? errBuf : outBuf) + chunk;
    const sink = isErr ? errSink : outSink;
    let nl;
    while ((nl = buf.indexOf("\n")) !== -1) {
      sink(buf.slice(0, nl));
      buf = buf.slice(nl + 1);
    }
    if (isErr) errBuf = buf;
    else outBuf = buf;
  }

  function expandExponent(s) {
    // "1.5e-7" -> "0.00000015", "1e+21" -> "1000000000000000000000"
    const m = /^(-?)(\d)(?:\.(\d+))?e([+-]\d+)$/.exec(s);
    if (!m) return s;
    const [, sign, lead, frac = "", expStr] = m;
    const exp = Number(expStr);
    const digits = lead + frac;
    if (exp < 0) return `${sign}0.${"0".repeat(-exp - 1)}${digits}`;
    const intLen = 1 + exp;
    if (digits.length <= intLen) return sign + digits + "0".repeat(intLen - digits.length);
    return `${sign}${digits.slice(0, intLen)}.${digits.slice(intLen)}`;
  }

  // Display for f64: like JS, but `inf`, `-0`, and never exponent notation.
  function fmtF(x) {
    if (Number.isNaN(x)) return "NaN";
    if (x === Infinity) return "inf";
    if (x === -Infinity) return "-inf";
    if (Object.is(x, -0)) return "-0";
    return expandExponent(String(x));
  }

  function shortF32(x) {
    if (!Number.isFinite(x) || x === 0) return x;
    for (let p = 1; p <= 9; p++) {
      const y = Number(x.toPrecision(p));
      if (Math.fround(y) === x) return y;
    }
    return x;
  }

  // Debug for f64: integral values get ".0"; very large/small values use exponent notation.
  // The precision of the `{:.3?}` being formatted (null outside one): floats inside it, nested
  // in a Vec, tuple, Option or derived `Debug`, print with that many decimals, as in Rust.
  let dbgPrec = null;
  function dbgF(x) {
    if (dbgPrec !== null) return rt.$fixed(x, dbgPrec);
    if (!Number.isFinite(x) || Object.is(x, -0)) return Object.is(x, -0) ? "-0.0" : fmtF(x);
    const a = Math.abs(x);
    if (a !== 0 && (a >= 1e16 || a < 1e-4)) return x.toExponential().replace("e+", "e");
    const s = String(x);
    return Number.isInteger(x) ? `${s}.0` : s;
  }

  function escapeChar(c, quote) {
    switch (c) {
      case "\\": return "\\\\";
      case "\n": return "\\n";
      case "\r": return "\\r";
      case "\t": return "\\t";
      case "\0": return "\\0";
      case quote: return "\\" + quote;
    }
    const cp = c.codePointAt(0);
    if (cp < 0x20 || cp === 0x7f) return `\\u{${cp.toString(16)}}`;
    return c;
  }

  // `Some(x)` is `x` itself, except when `x` is itself "nothing": `Some(None)` is a marker
  // (`Some(Some(None))` the next one, ..), and `Some(())` is `true` (`()` is `undefined`).
  class SomeNone {
    constructor(k) {
      this.k = k;
    }
  }
  const someNones = [null];
  const someNone = (k) => {
    while (someNones.length <= k) someNones.push(new SomeNone(someNones.length));
    return someNones[k];
  };
  // `Some(x)`.
  function some(x) {
    if (x === null) return someNone(1);
    if (x === undefined) return true;
    if (x instanceof SomeNone) return someNone(x.k + 1);
    return x;
  }
  // What a `Some` holds (an inner `Option`'s own representation).
  function unsome(x) {
    if (x instanceof SomeNone) return x.k === 1 ? null : someNone(x.k - 1);
    return x;
  }

  // Rust's `==` for the values CarciniScript represents: structural for Vecs (JS arrays).
  function eq(a, b) {
    if (a instanceof SomeNone || b instanceof SomeNone) return a === b;
    // `None` is null, but values from JS (NS results) may use undefined.
    if (a == null || b == null) return a == b;
    // Structs and enums: their derived `$eq`.
    if (typeof a.$eq === "function") return a.$eq(b);
    if (a instanceof HashSet && b instanceof HashSet) return a.m.size === b.m.size && a.$isSubset(b);
    if (a instanceof HashMap && b instanceof HashMap) {
      if (a.m.size !== b.m.size) return false;
      for (const [kk, [, v]] of a.m) {
        const other = b.m.get(kk);
        if (!other || !eq(v, other[1])) return false;
      }
      return true;
    }
    if (Array.isArray(a) && Array.isArray(b)) {
      if (a.length !== b.length) return false;
      for (let i = 0; i < a.length; i++) if (!eq(a[i], b[i])) return false;
      return true;
    }
    return a === b;
  }

  // Whether `a` (a struct or enum) has its own method `m` and `b` isn't of its class.
  function otherClass(a, b, m) {
    return (
      a !== null &&
      typeof a === "object" &&
      typeof a[m] === "function" &&
      !(b !== null && typeof b === "object" && b.constructor === a.constructor)
    );
  }

  // Rust's `Ord`: numbers, bools, strings and (lexicographically) Vecs.
  function cmp(a, b) {
    // `None` sorts before every `Some`.
    if (a == null || b == null) return a == null ? (b == null ? 0 : -1) : 1;
    if (a instanceof SomeNone || b instanceof SomeNone) return cmp(unsome(a), unsome(b));
    if (typeof a.$cmp === "function") return a.$cmp(b);
    if (Array.isArray(a) && Array.isArray(b)) {
      const n = Math.min(a.length, b.length);
      for (let i = 0; i < n; i++) {
        const c = cmp(a[i], b[i]);
        if (c !== 0) return c;
      }
      return Math.sign(a.length - b.length);
    }
    // A NaN is incomparable (`partial_cmp` gives `None`): NaN makes every `<`/`>` on it false.
    if (a !== a || b !== b) return NaN;
    return a < b ? -1 : a > b ? 1 : 0;
  }

  // std's `select_nth_unstable` (core/src/slice/sort/select.rs and the `choose_pivot`,
  // `partition` and `insertion_sort_shift_left` it uses), over `a[lo..lo + len]`, comparing with
  // `less` in the same order, so the elements end where rustc leaves them. (The partition is
  // `partition_lomuto_branchless_cyclic`, which std uses for elements of up to 96 bytes.)
  function selectNthImpl(a, index, less) {
    const len = a.length;
    const swap = (i, j) => {
      const t = a[i];
      a[i] = a[j];
      a[j] = t;
    };
    const minIndex = (lo, n) => {
      let m = lo;
      for (let i = lo + 1; i < lo + n; i++) if (less(a[i], a[m])) m = i;
      return m;
    };
    const maxIndex = (lo, n) => {
      let m = lo;
      for (let i = lo + 1; i < lo + n; i++) if (less(a[m], a[i])) m = i;
      return m;
    };
    const insertionSort = (lo, n) => {
      for (let t = lo + 1; t < lo + n; t++) {
        if (!less(a[t], a[t - 1])) continue;
        const tmp = a[t];
        let dst = t;
        let sift = t - 1;
        for (;;) {
          a[dst] = a[sift];
          dst = sift;
          if (sift === lo) break;
          sift--;
          if (!less(tmp, a[sift])) break;
        }
        a[dst] = tmp;
      }
    };
    // `partition(v, pivot, is_less)`: the pivot first, the rest Lomuto-partitioned around it
    // (cyclically, through a gap), the pivot swapped between; how many are less than it.
    const partition = (lo, n, pivot, lt) => {
      if (n === 0) return 0;
      swap(lo, lo + pivot);
      const p = a[lo];
      const w = lo + 1;
      const wn = n - 1;
      let numLt = 0;
      if (wn > 0) {
        const tmp = a[w];
        let gap = w;
        for (let r = 1; r <= wn; r++) {
          const x = r < wn ? a[w + r] : tmp;
          const isLt = lt(x, p);
          a[gap] = a[w + numLt];
          a[w + numLt] = x;
          gap = w + r;
          if (isLt) numLt++;
        }
      }
      swap(lo, lo + numLt);
      return numLt;
    };
    const median3 = (x, y, z) => {
      const p = less(a[x], a[y]);
      const q = less(a[x], a[z]);
      if (p === q) return less(a[y], a[z]) !== p ? z : y;
      return x;
    };
    const median3Rec = (x, y, z, n) => {
      if (n * 8 >= 64) {
        const n8 = Math.floor(n / 8);
        x = median3Rec(x, x + n8 * 4, x + n8 * 7, n8);
        y = median3Rec(y, y + n8 * 4, y + n8 * 7, n8);
        z = median3Rec(z, z + n8 * 4, z + n8 * 7, n8);
      }
      return median3(x, y, z);
    };
    const choosePivot = (lo, n) => {
      const n8 = Math.floor(n / 8);
      const x = lo;
      const y = lo + n8 * 4;
      const z = lo + n8 * 7;
      return (n < 64 ? median3(x, y, z) : median3Rec(x, y, z, n8)) - lo;
    };
    const medianIdx = (x, y, z) => {
      if (less(a[z], a[x])) [x, z] = [z, x];
      if (less(a[z], a[y])) return z;
      if (less(a[y], a[x])) return x;
      return y;
    };
    const ninther = (x, b, c, d, e, f, g, h, i) => {
      b = medianIdx(x, b, c);
      h = medianIdx(g, h, i);
      if (less(a[h], a[b])) [b, h] = [h, b];
      if (less(a[f], a[d])) [d, f] = [f, d];
      if (less(a[e], a[d])) {
        // (`d` stays.)
      } else if (less(a[f], a[e])) {
        d = f;
      } else {
        if (less(a[e], a[b])) swap(e, b);
        else if (less(a[h], a[e])) swap(e, h);
        return;
      }
      if (less(a[d], a[b])) d = b;
      else if (less(a[h], a[d])) d = h;
      swap(d, e);
    };
    const medianOfNinthers = (lo, n) => {
      const frac = n <= 1024 ? Math.floor(n / 12) : n <= 128 * 1024 ? Math.floor(n / 64) : Math.floor(n / 1024);
      const pivot = Math.floor(frac / 2);
      const l = Math.floor(n / 2) - pivot;
      const hi = frac + l;
      const gap = Math.floor((n - 9 * frac) / 4);
      let x = l - 4 * frac - gap;
      let y = hi + gap;
      for (let i = l; i < hi; i++) {
        ninther(lo + x, lo + i - frac, lo + y, lo + x + 1, lo + i, lo + y + 1, lo + x + 2, lo + i + frac, lo + y + 2);
        x += 3;
        y += 3;
      }
      medianOfMedians(lo + l, frac, pivot);
      return partition(lo, n, l + pivot, less);
    };
    const medianOfMedians = (lo, n, k) => {
      for (;;) {
        if (n <= 16) {
          if (n >= 2) insertionSort(lo, n);
          return;
        }
        if (k === n - 1) return swap(maxIndex(lo, n), lo + k);
        if (k === 0) return swap(minIndex(lo, n), lo + k);
        const p = medianOfNinthers(lo, n);
        if (p === k) return;
        if (p > k) n = p;
        else {
          lo += p + 1;
          n -= p + 1;
          k -= p + 1;
        }
      }
    };
    if (index === len - 1) return swap(maxIndex(0, len), index);
    if (index === 0) return swap(minIndex(0, len), index);
    // `partition_at_index_loop`.
    let lo = 0;
    let n = len;
    let ancestor = undefined;
    let hasAncestor = false;
    for (let limit = 16; ; ) {
      if (n <= 16) {
        if (n >= 2) insertionSort(lo, n);
        return;
      }
      if (limit === 0) return medianOfMedians(lo, n, index);
      limit--;
      const pp = choosePivot(lo, n);
      if (hasAncestor && !less(ancestor, a[lo + pp])) {
        const mid = partition(lo, n, pp, (x, y) => !less(y, x)) + 1;
        if (mid > index) return;
        lo += mid;
        n -= mid;
        index -= mid;
        hasAncestor = false;
        continue;
      }
      const mid = partition(lo, n, pp, less);
      if (mid < index) {
        ancestor = a[lo + mid];
        hasAncestor = true;
        lo += mid + 1;
        n -= mid + 1;
        index -= mid + 1;
      } else if (mid > index) n = mid;
      else return;
    }
  }

  function clone(v) {
    if (v instanceof HashSet || v instanceof HashMap) return v.$clone();
    if (v != null && typeof v.$clone === "function") return v.$clone();
    return Array.isArray(v) ? v.map(clone) : v;
  }

  // Map key for a HashSet element: primitives as themselves, composite values (tuples, Vecs)
  // structurally: the text `JSON.stringify(x, bigKey)` gives. A set holds one element type, so
  // the two kinds never mix. Arrays of primitives (tuple keys) are written by hand, which is
  // many times faster than `JSON.stringify` with a replacer, and gives the same text.
  function key(x) {
    if (typeof x !== "object" || x === null) return x;
    return Array.isArray(x) ? arrayKey(x) : JSON.stringify(x, bigKey);
  }
  function arrayKey(a) {
    let s = "[";
    for (let i = 0; i < a.length; i++) {
      const v = a[i];
      if (i !== 0) s += ",";
      switch (typeof v) {
        case "number":
          // (JSON writes NaN and the infinities as `null`; `-0` as `0`, like `String`.)
          s += v - v === 0 ? v : "null";
          break;
        case "string":
          s += JSON.stringify(v);
          break;
        case "boolean":
          s += v;
          break;
        case "bigint":
          s += `"${v}n"`;
          break;
        case "object":
          s += v === null ? "null" : Array.isArray(v) ? arrayKey(v) : JSON.stringify(v, bigKey);
          break;
        default:
          // (`undefined` — `()` — is `null` in a JSON array.)
          s += "null";
      }
    }
    return s + "]";
  }
  // (`JSON.stringify` can't write a BigInt; a key only needs to be distinct.)
  function bigKey(_, v) {
    return typeof v === "bigint" ? `${v}n` : v;
  }

  // A `std::hash::Hasher`: collects the values written to it. `finish()` is FNV-1a (64-bit) of
  // them, which differs from Rust's SipHash (its values aren't specified anyway), kept to its low
  // 53 bits: a `u64` is a JS number, and an exact one keeps `h % buckets` exact.
  class Hasher {
    constructor() {
      this.parts = [];
    }
    $write(x) {
      this.parts.push(typeof x === "object" && x !== null ? key(x) : x);
    }
    $finish() {
      const s = JSON.stringify(this.parts, bigKey);
      let h = 0xcbf29ce484222325n;
      for (let i = 0; i < s.length; i++) {
        h ^= BigInt(s.charCodeAt(i));
        h = (h * 0x100000001b3n) & 0xffffffffffffffffn;
      }
      return Number(h & 0x1fffffffffffffn);
    }
  }

  // What `f.debug_struct("P")` / `debug_tuple` / `debug_list` / `debug_set` / `debug_map`
  // return: collects each value's `{:?}` text and writes `P { x: 1 }`, `P(1)`, `[1]` or
  // `{"k": 1}` into the Formatter at `finish()` (`{:#?}` re-lays it like any `{:?}`).
  class DbgBuilder {
    constructor(f, kind, name) {
      this.f = f;
      this.kind = kind;
      this.name = name;
      this.parts = [];
      this.k = null;
    }
    // A value's text: the compiler hands `(o) => text`, given the Formatter's spec (Rust's
    // builders format each value with the caller's width, precision and flags).
    $t(s) {
      return typeof s === "function" ? s(this.f.o) : s;
    }
    $field(name, s) {
      s = this.$t(s);
      this.parts.push(name === null ? s : `${name}: ${s}`);
      return this;
    }
    $entry(a, b) {
      a = this.$t(a);
      this.parts.push(b === undefined ? a : `${a}: ${this.$t(b)}`);
      return this;
    }
    $key(k) {
      this.k = this.$t(k);
      return this;
    }
    $value(v) {
      this.parts.push(`${this.k}: ${this.$t(v)}`);
      this.k = null;
      return this;
    }
    $entries(items, fmt) {
      for (const x of items) this.parts.push(fmt(x, this.f.o));
      return this;
    }
    $finish(more) {
      const p = more ? [...this.parts, ".."] : this.parts;
      let s;
      if (this.kind === "struct") s = p.length ? `${this.name} { ${p.join(", ")} }` : this.name;
      else if (this.kind === "tuple") s = p.length ? `${this.name}(${p.join(", ")})` : this.name;
      else if (this.kind === "list") s = `[${p.join(", ")}]`;
      else s = `{${p.join(", ")}}`;
      // (`{:#?}`: one item per line, as Rust's builders write in alternate mode.)
      if (this.f.o?.alt) s = rt.$pretty(s);
      this.f.s += s;
      return new Res(0, undefined);
    }
  }

  // A number as a `dyn Trait` whose trait has impls on two number types (`impl Name for i32`,
  // `impl Name for f64`): the value `v` and its type's impl key `k`, since a whole `f64` looks
  // like an integer. `$dcall` takes `k`'s impl.
  class DynNum {
    constructor(v, k) {
      this.v = v;
      this.k = k;
    }
    toString() {
      return typeof this.v === "number" ? fmtF(this.v) : String(this.v);
    }
    $dbg() {
      if (this.k === "$own") return rt.$dbgAny(this.v);
      return this.k === "f32" || this.k === "f64" ? dbgF(this.v) : String(this.v);
    }
  }

  // `&mut x` of a number, string or fieldless enum as a `&mut dyn Trait`: over the place's cell
  // `c`, so a `&mut self` method called through it writes `x`. Tagged with its number type
  // (`k`) as a `DynNum` is when the trait has impls on two number types.
  class DynRef extends DynNum {
    constructor(c, k) {
      super(undefined, k);
      this.c = c;
    }
    get v() {
      return this.c[0];
    }
    set v(x) {
      if (this.c) this.c[0] = x;
    }
    toString() {
      return this.k ? super.toString() : String(this.c[0]);
    }
    $dbg() {
      return this.k ? super.$dbg() : rt.$dbgAny(this.c[0]);
    }
  }

  // Rust's VecDeque<T>: a ring buffer. `b` is the backing array, `h` the head's position in it and
  // `n` the length; element `i` is at `b[(h + i) % b.length]`, so `pop_front` and `push_front`
  // are O(1). The compiler indexes a deque through `$i` (checked) / `$p`; everything a `Vec`
  // shares with it (its view type) reaches the deque as the Array methods a `Vec` would get, so
  // those are here too, running on `$arr()`: the contents made contiguous (head at 0, `b` trimmed
  // to the length), which IS `b`, so in-place changes through it stay in the deque.
  class Deque {
    constructor() {
      this.b = [];
      this.h = 0;
      this.n = 0;
    }
    static from(items) {
      const d = new Deque();
      d.b = Array.from(items);
      d.n = d.b.length;
      return d;
    }
    get length() {
      return this.n;
    }
    // (`length = m`: `truncate` / `clear` from the back; growing isn't reached from Rust.)
    set length(m) {
      if (m < this.n) {
        if (m === 0) {
          this.b.length = 0;
          this.h = 0;
        } else {
          for (let i = m; i < this.n; i++) this.b[this.$p(i)] = undefined;
        }
        this.n = m;
      } else if (m > this.n) {
        this.$arr().length = m;
        this.n = m;
      }
    }
    // The backing index of element `i` (in range).
    $p(i) {
      const j = this.h + i;
      return j < this.b.length ? j : j - this.b.length;
    }
    // `$p` with a Vec's bounds check and panic (`loc`: the `[`).
    $i(i, loc) {
      if (i >= 0 && i < this.n) {
        const j = this.h + i;
        return j < this.b.length ? j : j - this.b.length;
      }
      return rt.$oob(this, i, loc);
    }
    $at(i) {
      return this.b[this.$p(i)];
    }
    $arr() {
      if (this.h !== 0) {
        const a = [];
        for (let i = 0; i < this.n; i++) a.push(this.$at(i));
        this.b = a;
        this.h = 0;
      } else if (this.b.length !== this.n) {
        this.b.length = this.n;
      }
      return this.b;
    }
    // After a helper changed the length of `$arr()`.
    $sync() {
      this.n = this.b.length;
    }
    // Contiguous, with room for as many again (a full ring whose head isn't at 0).
    $grow() {
      const a = [];
      for (let i = 0; i < this.n; i++) a.push(this.$at(i));
      for (let i = Math.max(8, 2 * this.n); i > this.n; i--) a.push(undefined);
      this.b = a;
      this.h = 0;
    }
    push(x) {
      const b = this.b;
      if (this.n === b.length) {
        if (this.h !== 0) {
          this.$grow();
          this.b[this.n] = x;
        } else {
          b.push(x);
        }
      } else {
        let j = this.h + this.n;
        if (j >= b.length) j -= b.length;
        b[j] = x;
      }
      this.n++;
    }
    pop() {
      if (this.n === 0) return undefined;
      const j = this.$p(--this.n);
      const x = this.b[j];
      this.b[j] = undefined;
      if (this.n === 0) this.h = 0;
      return x;
    }
    shift() {
      if (this.n === 0) return undefined;
      const b = this.b;
      const x = b[this.h];
      b[this.h] = undefined;
      this.h = this.h + 1 === b.length ? 0 : this.h + 1;
      if (--this.n === 0) this.h = 0;
      return x;
    }
    unshift(x) {
      if (this.n === this.b.length) this.$grow();
      this.h = this.h === 0 ? this.b.length - 1 : this.h - 1;
      this.b[this.h] = x;
      this.n++;
    }
    [Symbol.iterator]() {
      return new DequeIt(this);
    }
    values() {
      return new DequeIt(this);
    }
    keys() {
      return this.$arr().keys();
    }
    entries() {
      return this.$arr().entries();
    }
    toJSON() {
      return this.$arr();
    }
    toString() {
      return this.$arr().toString();
    }
    // (The result of `splice` is the removed part: a `VecDeque` for `split_off`, see `$splitOff`.)
    splice(...args) {
      const out = this.$arr().splice(...args);
      this.$sync();
      return out;
    }
    reverse() {
      this.$arr().reverse();
      return this;
    }
    sort(f) {
      this.$arr().sort(f);
      return this;
    }
    fill(x, a, b) {
      this.$arr().fill(x, a, b);
      return this;
    }
    copyWithin(t, a, b) {
      this.$arr().copyWithin(t, a, b);
      return this;
    }
    $eq(o) {
      if (o instanceof Deque) o = o.$arr();
      if (!Array.isArray(o) || o.length !== this.n) return false;
      for (let i = 0; i < this.n; i++) if (!eq(this.$at(i), o[i])) return false;
      return true;
    }
    $cmp(o) {
      return cmp(this.$arr(), o instanceof Deque ? o.$arr() : o);
    }
    $clone() {
      const d = new Deque();
      for (let i = 0; i < this.n; i++) d.b.push(clone(this.$at(i)));
      d.n = this.n;
      return d;
    }
    $dbg() {
      return rt.$dbgAny(this.$arr());
    }
  }
  // The rest of the Array surface runs on the contiguous contents.
  for (const name of [
    "slice", "at", "map", "filter", "some", "every", "find", "findIndex", "findLast", "findLastIndex",
    "forEach", "reduce", "reduceRight", "includes", "indexOf", "lastIndexOf", "join", "concat", "flat",
    "flatMap", "toSorted", "toReversed", "with",
  ]) {
    if (typeof Array.prototype[name] === "function") {
      Deque.prototype[name] = function (...args) {
        return this.$arr()[name](...args);
      };
    }
  }
  class DequeIt {
    constructor(d) {
      this.d = d;
      this.i = 0;
    }
    [Symbol.iterator]() {
      return this;
    }
    next() {
      const d = this.d;
      if (this.i < d.n) return { value: d.b[d.$p(this.i++)], done: false };
      return { value: undefined, done: true };
    }
  }
  // A `usize` index as rustc shows it: one below zero (an underflowed `i - 1`; usize arithmetic
  // doesn't wrap here) is the wrapped value, `-1` printing 18446744073709551615.
  function usz(i) {
    if (i >= 2 ** 53 && Number.isInteger(i)) return rt.$fmtI64(i);
    return i < 0 && Number.isInteger(i) ? String(18446744073709551616n + BigInt(i)) : String(i);
  }
  // A `usize` index for comparing: below zero is past every length, as the wrapped value is.
  function uz(i) {
    return i < 0 ? i + 2 ** 64 : i;
  }
  // A plain array with `v`'s elements: `v` itself unless it's a deque.
  function arr(v) {
    return v instanceof Deque ? v.$arr() : v;
  }

  // `&mut v[lo..hi]`: a Proxy over `v[lo..lo + len)`, so index reads and writes reach `v`. Its
  // `[VIEW]` is the base and offset, for helpers and views of views. Array methods run on the
  // base rather than through the traps: `slice` and iteration directly, the other read-only ones
  // on a copy of the range, and the in-place ones (`sort`, `reverse`, ..) on a copy written back.
  const VIEW = Symbol("view");
  const VIEW_COPY = new Set([
    "at", "map", "filter", "some", "every", "find", "findIndex", "findLast", "findLastIndex", "forEach",
    "reduce", "reduceRight", "includes", "indexOf", "lastIndexOf", "join", "concat", "flat", "flatMap",
    "toSorted", "toReversed", "with", "keys", "entries", "toString",
  ]);
  const VIEW_INPLACE = new Set(["sort", "reverse", "fill", "copyWithin"]);
  // The index a property name is (`"0"`, `"12"`; not `"01"` or `"x"`), or -1.
  function indexName(k) {
    if (typeof k !== "string") return -1;
    const n = k.length;
    if (n === 0 || n > 15) return -1;
    let c = k.charCodeAt(0);
    if (c < 48 || c > 57 || (c === 48 && n > 1)) return -1;
    let i = c - 48;
    for (let j = 1; j < n; j++) {
      c = k.charCodeAt(j);
      if (c < 48 || c > 57) return -1;
      i = i * 10 + (c - 48);
    }
    return i;
  }
  // `slice(a, b)` arguments relative to a view of `len`, as `[from, to)` in its base.
  function viewRange(a, b, lo, len) {
    let from = a === undefined ? 0 : Math.trunc(a);
    from = from < 0 ? Math.max(0, len + from) : Math.min(from, len);
    let to = b === undefined ? len : Math.trunc(b);
    to = to < 0 ? Math.max(0, len + to) : Math.min(to, len);
    return [lo + from, lo + Math.max(from, to)];
  }
  // (The target is an empty array, so `Array.isArray` holds; it carries the base `v`, offset `lo`
  // and length `len`, and one handler serves every view.)
  const viewHandler = {
    get(t, k, proxy) {
      const { v, lo, len } = t;
      if (typeof k === "string") {
        if (k === "length") return len;
        const i = indexName(k);
        if (i !== -1) return i < len ? v[lo + i] : undefined;
        if (k === "slice") return (a, b) => v.slice(...viewRange(a, b, lo, len));
        if (k === "values") return () => new ArrayIt(v, lo, lo + len);
        if (VIEW_COPY.has(k)) return (...args) => v.slice(lo, lo + len)[k](...args);
        if (VIEW_INPLACE.has(k)) {
          return (...args) => {
            const c = v.slice(lo, lo + len);
            c[k](...args);
            for (let j = 0; j < len; j++) v[lo + j] = c[j];
            return proxy;
          };
        }
        return Array.prototype[k];
      }
      if (k === VIEW) return t;
      if (k === Symbol.iterator) return () => new ArrayIt(v, lo, lo + len);
      return Array.prototype[k];
    },
    set(t, k, x) {
      const i = indexName(k);
      if (i !== -1 && i < t.len) t.v[t.lo + i] = x;
      return true;
    },
    has(t, k) {
      const i = indexName(k);
      return i !== -1 ? i < t.len : k in Array.prototype;
    },
    deleteProperty() {
      return true;
    },
    ownKeys(t) {
      return [...Array(t.len).keys()].map(String).concat("length");
    },
    getOwnPropertyDescriptor(t, k) {
      if (k === "length") return { value: t.len, writable: true, enumerable: false, configurable: false };
      const i = indexName(k);
      if (i !== -1 && i < t.len) return { value: t.v[t.lo + i], writable: true, enumerable: true, configurable: true };
      return undefined;
    },
  };
  function sliceView(v, lo, len) {
    const t = [];
    t.v = v;
    t.lo = lo;
    t.len = len;
    return new Proxy(t, viewHandler);
  }

  // Rust's HashSet<T>. Methods are `$`-prefixed so Bitburner's RAM calculator never mistakes them
  // for NS functions. Iterates in insertion order (Rust's order is unspecified).
  class HashSet {
    constructor() {
      this.m = new Map();
    }
    static from(items) {
      const s = new HashSet();
      for (const x of items) s.$insert(x);
      return s;
    }
    $insert(x) {
      const k = key(x);
      if (this.m.has(k)) return false;
      this.m.set(k, x);
      return true;
    }
    $contains(x) {
      return this.m.has(key(x));
    }
    $remove(x) {
      return this.m.delete(key(x));
    }
    $len() {
      return this.m.size;
    }
    $clear() {
      this.m.clear();
    }
    $clone() {
      const s = new HashSet();
      for (const [k, v] of this.m) s.m.set(k, clone(v));
      return s;
    }
    $isSubset(other) {
      for (const k of this.m.keys()) if (!other.m.has(k)) return false;
      return true;
    }
    $isSuperset(other) {
      return other.$isSubset(this);
    }
    $isDisjoint(other) {
      for (const k of this.m.keys()) if (other.m.has(k)) return false;
      return true;
    }
    $retain(p) {
      for (const [k, x] of this.m) if (!p(x)) this.m.delete(k);
    }
    // `drain()`: the items, the set emptied at once.
    $drain() {
      const xs = [...this.m.values()];
      this.m.clear();
      return Iter.of(function* () {
        yield* xs;
      });
    }
    $extend(xs) {
      for (const x of xs) this.$insert(x);
    }
    $union(other) {
      const self = this;
      return Iter.of(function* () {
        yield* self.m.values();
        for (const [k, x] of other.m) if (!self.m.has(k)) yield x;
      });
    }
    $intersection(other) {
      const self = this;
      return Iter.of(function* () {
        for (const [k, x] of self.m) if (other.m.has(k)) yield x;
      });
    }
    $difference(other) {
      const self = this;
      return Iter.of(function* () {
        for (const [k, x] of self.m) if (!other.m.has(k)) yield x;
      });
    }
    $symmetricDifference(other) {
      const self = this;
      return Iter.of(function* () {
        for (const [k, x] of self.m) if (!other.m.has(k)) yield x;
        for (const [k, x] of other.m) if (!self.m.has(k)) yield x;
      });
    }
    [Symbol.iterator]() {
      return this.m.values();
    }
  }

  // Rust's HashMap<K, V>. Each entry is a `[key, value]` slot, so `entry(k).or_insert(v)` can hand
  // out `slot` and code can write `slot[1]`. Iterates in insertion order.
  class HashMap {
    constructor() {
      this.m = new Map();
    }
    static from(pairs) {
      const h = new HashMap();
      for (const [k, v] of pairs) h.$insert(k, v);
      return h;
    }
    // Returns the previous value, or null (`None`).
    $insert(k, v) {
      const kk = key(k);
      const slot = this.m.get(kk);
      if (slot) {
        const old = slot[1];
        slot[1] = v;
        return some(old);
      }
      this.m.set(kk, [k, v]);
      return null;
    }
    $get(k) {
      const slot = this.m.get(key(k));
      return slot ? some(slot[1]) : null;
    }
    $containsKey(k) {
      return this.m.has(key(k));
    }
    // `get_key_value(&k)` / `remove_entry(&k)`: the stored key with its value.
    $getKeyValue(k) {
      const slot = this.m.get(key(k));
      return slot ? [slot[0], slot[1]] : null;
    }
    $removeEntry(k) {
      const slot = this.m.get(key(k));
      if (!slot) return null;
      this.$remove(k);
      return [slot[0], slot[1]];
    }
    $remove(k) {
      const kk = key(k);
      const slot = this.m.get(kk);
      if (!slot) return null;
      this.m.delete(kk);
      return some(slot[1]);
    }
    $len() {
      return this.m.size;
    }
    $clear() {
      this.m.clear();
    }
    $clone() {
      const h = new HashMap();
      for (const [kk, [k, v]] of this.m) h.m.set(kk, [clone(k), clone(v)]);
      return h;
    }
    $slots() {
      return this.m.values();
    }
    // `retain(|k, v| ..)`: `keep` gets the slot so the closure can write `v`.
    $retain(keep) {
      for (const [kk, slot] of this.m) if (!keep(slot)) this.m.delete(kk);
    }
    $extend(pairs) {
      for (const [k, v] of pairs) this.$insert(k, v);
    }
    // `drain()`: the `(k, v)` pairs (the slots, no longer the map's), the map emptied at once.
    $drain() {
      const slots = [...this.m.values()];
      this.m.clear();
      return Iter.of(function* () {
        yield* slots;
      });
    }
    // Fresh `(k, v)` pairs, so callers can't disturb the slots.
    $entries() {
      const m = this.m;
      return Iter.of(function* () {
        for (const [k, v] of m.values()) yield [k, v];
      });
    }
    $keys() {
      const m = this.m;
      return Iter.of(function* () {
        for (const slot of m.values()) yield slot[0];
      });
    }
    $values() {
      const m = this.m;
      return Iter.of(function* () {
        for (const slot of m.values()) yield slot[1];
      });
    }
  }

  // Rust's iterator adapters over a JS iterator. Lazy like Rust's: nothing runs until a consumer
  // (`$collectVec`, `$sum`, `for...of`, ...) pulls items. Methods are `$`-prefixed for Bitburner's
  // RAM calculator.
  // Adapter iterators. Classes rather than generators: V8 runs them several times faster.
  const DONE = Object.freeze({ value: undefined, done: true });
  class AdapterIt {
    [Symbol.iterator]() {
      return this;
    }
  }
  class MapIt extends AdapterIt {
    constructor(src, f) {
      super();
      this.src = src;
      this.f = f;
    }
    next() {
      const r = this.src.next();
      return r.done ? r : { value: this.f(r.value), done: false };
    }
  }
  class FilterIt extends AdapterIt {
    constructor(src, p) {
      super();
      this.src = src;
      this.p = p;
    }
    next() {
      for (;;) {
        const r = this.src.next();
        if (r.done || this.p(r.value)) return r;
      }
    }
  }
  class FilterMapIt extends AdapterIt {
    constructor(src, f) {
      super();
      this.src = src;
      this.f = f;
    }
    next() {
      for (;;) {
        const r = this.src.next();
        if (r.done) return r;
        const y = this.f(r.value);
        if (y != null) return { value: y, done: false };
      }
    }
  }
  class EnumerateIt extends AdapterIt {
    constructor(src) {
      super();
      this.src = src;
      this.i = 0;
    }
    next() {
      const r = this.src.next();
      return r.done ? r : { value: [this.i++, r.value], done: false };
    }
  }
  class TakeIt extends AdapterIt {
    constructor(src, n) {
      super();
      this.src = src;
      this.n = n;
    }
    next() {
      if (this.n <= 0) return DONE;
      this.n--;
      return this.src.next();
    }
  }
  class SkipIt extends AdapterIt {
    constructor(src, n) {
      super();
      this.src = src;
      this.n = n;
    }
    next() {
      // (Over an array: jump.)
      if (this.n > 0 && this.src instanceof ArrayIt) {
        const src = this.src;
        src.i = Math.min(src.end, src.i + this.n);
        this.n = 0;
      }
      while (this.n > 0) {
        this.n--;
        const r = this.src.next();
        if (r.done) return r;
      }
      return this.src.next();
    }
  }
  // A Vec's `iter()`: `a[i..end)`, by index.
  class ArrayIt extends AdapterIt {
    constructor(a, i, end) {
      super();
      this.a = a;
      this.i = i;
      this.end = end;
    }
    next() {
      if (this.i < this.end) return { value: this.a[this.i++], done: false };
      return DONE;
    }
  }
  // `v.iter_mut()` of numbers, strings or bools: each item is a slot whose `[1]` reads and
  // writes `a[i]`. (Not an `ArrayIt`, whose fast paths hand out the elements themselves; the
  // position is kept for `into_slice`.)
  class SlotArrayIt extends AdapterIt {
    constructor(a) {
      super();
      this.a = a;
      this.i = 0;
      this.end = a.length;
    }
    next() {
      if (this.i < this.end) return { value: rt.$vecSlot(this.a, this.i++), done: false };
      return DONE;
    }
  }
  // `iter().rev()` of an `ArrayIt`: its items from the back (`next_back`: the source keeps the
  // front, as `by_ref().rev()` needs).
  class ArrayRevIt extends AdapterIt {
    constructor(src) {
      super();
      this.src = src;
    }
    next() {
      const src = this.src;
      if (src.end > src.i) return { value: src.a[--src.end], done: false };
      return DONE;
    }
  }
  // `windows(n)` / `chunks(n)` / `chunks_exact(n)`: each item is a copy of `a[i..i + n)`, `step`
  // apart; `exact` drops a short last one.
  class SlicesIt extends AdapterIt {
    constructor(a, n, step, exact) {
      super();
      this.a = a;
      this.n = n;
      this.step = step;
      this.exact = exact;
      this.i = 0;
    }
    next() {
      const i = this.i;
      const end = i + this.n;
      if (i >= this.a.length || (this.exact && end > this.a.length)) return DONE;
      this.i += this.step;
      return { value: this.a.slice(i, end), done: false };
    }
    // `chunks_exact(n).remainder()`: the elements past the last whole chunk.
    remainder() {
      return this.a.slice(this.a.length - (this.a.length % this.n));
    }
  }
  class StepByIt extends AdapterIt {
    constructor(src, n) {
      super();
      this.src = src;
      this.n = n;
      this.first = true;
    }
    next() {
      if (this.first) {
        this.first = false;
        return this.src.next();
      }
      // (Over an array: jump.)
      if (this.src instanceof ArrayIt) {
        const src = this.src;
        src.i = Math.min(src.end, src.i + this.n - 1);
        return src.next();
      }
      // (Over a range: jump, so `(0..1e12).step_by(1e9)` takes 1000 steps, not 1e12.)
      if (this.src instanceof RangeIt) {
        const r = this.src;
        const skip = typeof r.one === "bigint" ? BigInt(this.n - 1) : (this.n - 1) * r.one;
        r.i = r.end - r.i <= skip ? r.end : r.i + skip;
        return r.next();
      }
      for (let k = 1; k < this.n; k++) {
        const r = this.src.next();
        if (r.done) return r;
      }
      return this.src.next();
    }
  }
  class TakeWhileIt extends AdapterIt {
    constructor(src, p) {
      super();
      this.src = src;
      this.p = p;
      this.over = false;
    }
    next() {
      if (this.over) return DONE;
      const r = this.src.next();
      if (r.done) return r;
      if (!this.p(r.value)) {
        this.over = true;
        return DONE;
      }
      return r;
    }
  }
  class SkipWhileIt extends AdapterIt {
    constructor(src, p) {
      super();
      this.src = src;
      this.p = p;
      this.skipping = true;
    }
    next() {
      if (this.skipping) {
        for (;;) {
          const r = this.src.next();
          if (r.done) return r;
          if (!this.p(r.value)) {
            this.skipping = false;
            return r;
          }
        }
      }
      return this.src.next();
    }
  }
  class ZipIt extends AdapterIt {
    constructor(a, b) {
      super();
      this.a = a;
      this.b = b;
    }
    next() {
      const x = this.a.next();
      if (x.done) return x;
      const y = this.b.next();
      if (y.done) return y;
      return { value: [x.value, y.value], done: false };
    }
  }
  class ChainIt extends AdapterIt {
    constructor(a, other) {
      super();
      this.a = a;
      this.other = other;
      this.second = null;
    }
    next() {
      if (this.second === null) {
        const r = this.a.next();
        if (!r.done) return r;
        this.second = items(this.other)[Symbol.iterator]();
      }
      return this.second.next();
    }
  }
  // `flat_map` / `flatten`: each item's items in turn.
  class FlatMapIt extends AdapterIt {
    constructor(src, f, size = null) {
      super();
      this.src = src;
      this.f = f;
      this.size = size;
      this.inner = null;
      // (Set by rand's `iter.choose`: makes each inner iterator, following its hint.)
      this.hint = null;
    }
    next() {
      for (;;) {
        if (this.inner !== null) {
          const r = this.inner.next();
          if (!r.done) return r;
          this.inner = null;
        }
        const o = this.src.next();
        if (o.done) return o;
        const y = this.f(o.value);
        this.inner = this.hint !== null ? this.hint(y) : items(y)[Symbol.iterator]();
      }
    }
  }
  // `cycle()`: repeats what the source yields; the source is read once and remembered (`i`:
  // the position in `seen` once it has run out).
  class CycleIt extends AdapterIt {
    constructor(src) {
      super();
      this.src = src;
      this.seen = [];
      this.i = -1;
    }
    next() {
      if (this.i < 0) {
        const r = this.src.next();
        if (!r.done) {
          this.seen.push(r.value);
          return r;
        }
        this.i = 0;
      }
      if (this.seen.length === 0) return DONE;
      const x = this.seen[this.i];
      this.i = (this.i + 1) % this.seen.length;
      return { value: x, done: false };
    }
  }
  // An integer range (`lo..hi`, `lo..=hi`, `lo..`: `end` is Infinity); BigInts for `i128`.
  class RangeIt extends AdapterIt {
    // (`hi` and `incl`: the bounds as written, for a range used as a value; `open`: no start,
    // `..hi` / `..`, which counts from 0.)
    constructor(i, end, one, hi, incl, open = false) {
      super();
      this.i = i;
      this.end = end;
      this.one = one;
      this.hi = hi;
      this.incl = incl;
      this.open = open;
    }
    // The `kind` your impls of its range type are registered under (`$extReg`).
    get kind() {
      if (this.open) return this.hi === null ? "rangefull" : this.incl ? "rangetoincl" : "rangeto";
      return this.hi === null ? "rangefrom" : this.incl ? "rangeincl" : "range";
    }
    next() {
      if (this.i < this.end) {
        const v = this.i;
        this.i += this.one;
        return { value: v, done: false };
      }
      return DONE;
    }
  }

  // A `char` range (`'a'..'d'`, `'a'..='c'`), kept as a value as integer ranges are: `c` is the next
  // code point, `e` the one past the last; surrogates are skipped. `i` / `hi` are the bounds as
  // chars, for `{:?}`, `contains` and `==`.
  class CharRangeIt extends AdapterIt {
    constructor(lo, hi, incl, c = lo.codePointAt(0)) {
      super();
      this.c = c;
      this.e = hi.codePointAt(0) + (incl ? 1 : 0);
      this.hi = hi;
      this.incl = incl;
      this.open = false;
    }
    get i() {
      return String.fromCodePoint(this.c);
    }
    next() {
      if (this.c >= 0xd800 && this.c <= 0xdfff) this.c = 0xe000;
      if (this.c < this.e) return { value: String.fromCodePoint(this.c++), done: false };
      return DONE;
    }
  }

  class Iter {
    constructor(it) {
      this.it = it;
    }
    static of(gen) {
      return new Iter(gen());
    }
    [Symbol.iterator]() {
      return this.it;
    }
    // ---- adapters
    $map(f) {
      return new Iter(new MapIt(this.it, f));
    }
    $filter(p) {
      return new Iter(new FilterIt(this.it, p));
    }
    $filterMap(f) {
      return new Iter(new FilterMapIt(this.it, f));
    }
    // (`size`: the length of every inner array, when they're fixed-size arrays.)
    $flatMap(f, size = null) {
      return new Iter(new FlatMapIt(this.it, f, size));
    }
    $flatten(size = null) {
      return new Iter(new FlatMapIt(this.it, (x) => x, size));
    }
    $enumerate() {
      return new Iter(new EnumerateIt(this.it));
    }
    $zip(other) {
      // (A Vec as an `ArrayIt`, so rand's `iter.choose` sees its length.)
      const b = Array.isArray(other) && other[VIEW] === undefined ? new ArrayIt(other, 0, other.length) : items(other)[Symbol.iterator]();
      return new Iter(new ZipIt(this.it, b));
    }
    $chain(other) {
      return new Iter(new ChainIt(this.it, other));
    }
    // Repeats what the source yields; the source is read once and remembered.
    $cycle() {
      return new Iter(new CycleIt(this.it));
    }
    // Collects first: JS iterators only go forward. (A custom iterator with its own
    // `next_back` runs backwards through it.)
    $rev() {
      const it = this.it;
      if (it instanceof ArrayIt) return new Iter(new ArrayRevIt(it));
      if (it instanceof ArrayRevIt) return new Iter(it.src);
      const back = ownMethod(this.src, "next_back");
      if (back !== null) {
        this.src = null;
        return Iter.of(function* () {
          for (;;) {
            const v = back();
            if (v == null) return;
            yield v;
          }
        });
      }
      const all = Array.from(iterable(this.it));
      return Iter.of(function* () {
        for (let i = all.length - 1; i >= 0; i--) yield all[i];
      });
    }
    $take(n) {
      return new Iter(new TakeIt(this.it, n));
    }
    $skip(n) {
      return new Iter(new SkipIt(this.it, n));
    }
    $stepBy(n) {
      if (n === 0) throw new CarciniPanic("assertion failed: step != 0", "<std>");
      return new Iter(new StepByIt(this.it, n));
    }
    // `scan(init, |state, x| ..)`: `boxed` when the state is a number, string, .. (the closure
    // gets a cell); stops at the first `None`.
    $scan(init, f, boxed) {
      const src = this.it;
      return Iter.of(function* () {
        const state = boxed ? [init] : init;
        for (const x of iterable(src)) {
          const y = f(state, x);
          if (y == null) return;
          yield y;
        }
      });
    }
    $mapWhile(f) {
      const src = this.it;
      return Iter.of(function* () {
        for (const x of iterable(src)) {
          const y = f(x);
          if (y == null) return;
          yield y;
        }
      });
    }
    $takeWhile(p) {
      return new Iter(new TakeWhileIt(this.it, p));
    }
    $skipWhile(p) {
      return new Iter(new SkipWhileIt(this.it, p));
    }
    // A range value: `{:?}` (`0..5`, `1..=3`) and `==`. Another iterator shows what's left, as
    // `slice::Iter` does (`Iter([1, 2])`); like `$clone`, it reads the source once.
    $dbg(f = rt.$dbg, name = "Iter") {
      const r = this.it;
      if (!(r instanceof RangeIt || r instanceof CharRangeIt)) {
        const all = Array.from(iterable(r));
        this.it = all[Symbol.iterator]();
        return `${name}([${all.map((x) => f(x)).join(", ")}])`;
      }
      return `${r.open ? "" : f(r.i)}${r.incl ? "..=" : ".."}${r.hi === null ? "" : f(r.hi)}`;
    }
    $eq(o) {
      const a = this.it;
      const b = o?.it;
      if (a instanceof CharRangeIt) return b instanceof CharRangeIt && a.c === b.c && a.hi === b.hi && a.incl === b.incl;
      return a instanceof RangeIt && b instanceof RangeIt && a.i === b.i && a.hi === b.hi && a.incl === b.incl && a.open === b.open;
    }
    // `it.clone()`: an iterator over what's left, independent of this one.
    $clone() {
      if (this.it instanceof RangeIt) {
        const r = this.it;
        return new Iter(new RangeIt(r.i, r.end, r.one, r.hi, r.incl, r.open));
      }
      const all = Array.from(iterable(this.it));
      this.it = all[Symbol.iterator]();
      return new Iter(all.slice()[Symbol.iterator]());
    }
    // `peekable()`: this iterator, with one item of lookahead for `peek` and `next_if`.
    $peekable() {
      if (!(this.it instanceof PeekIt)) this.it = new PeekIt(this.it);
      return this;
    }
    $peek() {
      return this.$peekable().it.peek();
    }
    // `peek_mut()` of numbers, strings or bools: `null`, or a slot over the buffered item.
    $peekMut() {
      const p = this.$peekable().it;
      if (p.peek() === null) return null;
      return {
        get 1() {
          return p.v;
        },
        set 1(x) {
          p.v = x;
        },
      };
    }
    $nextIf(p) {
      const x = this.$peek();
      if (x === null || !p(unsome(x))) return null;
      return this.$next();
    }
    // `as_slice()` of a slice or `Vec` iterator: the items not yet taken (a copy; the slice is
    // shared and read-only).
    $asSlice() {
      const it = this.it;
      if (it instanceof ArrayIt) return it.a.slice(it.i, it.end);
      const all = Array.from(iterable(it));
      this.it = all[Symbol.iterator]();
      return all.slice();
    }
    // `into_slice()` of a `slice::IterMut`: a view of the items not yet taken, so writes through
    // it reach the slice.
    $intoSlice() {
      const it = this.it;
      if (it instanceof SlotArrayIt || it instanceof ArrayIt) return rt.$sliceMut(it.a, it.i, it.end, false, "");
      const all = Array.from(iterable(it));
      this.it = all[Symbol.iterator]();
      return all.slice();
    }
    // Double-ended steps collect what's left first: JS iterators only go forward.
    $nextBack() {
      const it = this.it;
      if (it instanceof SlotArrayIt) return it.end > it.i ? some(rt.$vecSlot(it.a, --it.end)) : null;
      if (it instanceof ArrayIt) return it.end > it.i ? some(it.a[--it.end]) : null;
      const all = Array.from(iterable(this.it));
      if (all.length === 0) return null;
      const x = all.pop();
      this.it = all[Symbol.iterator]();
      return some(x);
    }
    $nthBack(n) {
      const all = Array.from(iterable(this.it));
      if (n >= all.length) {
        this.it = [][Symbol.iterator]();
        return null;
      }
      const x = all[all.length - 1 - n];
      this.it = all.slice(0, all.length - 1 - n)[Symbol.iterator]();
      return some(x);
    }
    // `size_hint()`: exact here (what's left is counted), or a custom iterator's own (`(0,
    // None)` when it has none).
    $sizeHint() {
      if (this.src != null) {
        const hint = ownMethod(this.src, "size_hint");
        return hint !== null ? hint() : [0, null];
      }
      const n = this.$len();
      return [n, n];
    }
    // `len()`: how many are left, without using them up (a custom iterator's `size_hint`).
    $len() {
      const hint = ownMethod(this.src, "size_hint");
      if (hint !== null) return hint()[0];
      const all = Array.from(iterable(this.it));
      this.it = all[Symbol.iterator]();
      return all.length;
    }
    $inspect(f) {
      const src = this.it;
      return Iter.of(function* () {
        for (const x of iterable(src)) {
          f(x);
          yield x;
        }
      });
    }
    // ---- consumers
    $next() {
      const r = this.it.next();
      return r.done ? null : some(r.value);
    }
    // `chars.as_str()`: the chars left, as a string (the iterator goes on over them).
    $asStr() {
      const s = [...iterable(this.it)].join("");
      this.it = s[Symbol.iterator]();
      return s;
    }
    // `c.to_uppercase().to_string()`, and `{}` of it.
    $toString() {
      return this.$asStr();
    }
    toString() {
      return this.$asStr();
    }
    $rfind(p) {
      const all = Array.from(iterable(this.it));
      for (let i = all.length - 1; i >= 0; i--) if (p(all[i])) return some(all[i]);
      return null;
    }
    $rfold(acc, f) {
      const all = Array.from(iterable(this.it));
      for (let i = all.length - 1; i >= 0; i--) acc = f(acc, all[i]);
      return acc;
    }
    // `try_fold` / `try_for_each`: stops at the first `Err` (or `None`, for `option`).
    $tryFold(acc, f, option, fold) {
      for (const x of iterable(this.it)) {
        const r = fold ? f(acc, x) : f(x);
        if (option ? r == null : r.$tag === 1) return r;
        acc = option ? r : r[0];
      }
      return option ? acc : new Res(0, acc);
    }
    $tryRfold(acc, f, option, fold) {
      return this.$rev().$tryFold(acc, f, option, fold);
    }
    // Lexicographic comparison with another iterable (`eqOnly`: just equality, so floats and
    // unordered items compare too).
    $cmpWith(other, eqOnly) {
      const a = Array.from(iterable(this.it));
      const b = Array.from(items(other));
      if (eqOnly) return eq(a, b) ? 0 : 1;
      return cmp(a, b);
    }
    $remainder() {
      return this.it.remainder();
    }
    $isSorted() {
      return this.$isSortedBy((a, b) => cmp(a, b) <= 0);
    }
    $isSortedByKey(f) {
      return this.$map(f).$isSorted();
    }
    $isSortedBy(le) {
      let prev;
      let first = true;
      for (const x of iterable(this.it)) {
        if (!first && !le(prev, x)) return false;
        prev = x;
        first = false;
      }
      return true;
    }
    $count() {
      const it = this.it;
      if (it instanceof ArrayIt) {
        const n = it.end - it.i;
        it.i = it.end;
        return n;
      }
      let n = 0;
      for (const _ of iterable(it)) n++;
      return n;
    }
    $last() {
      const it = this.it;
      if (it instanceof ArrayIt) {
        if (it.i >= it.end) return null;
        it.i = it.end;
        return some(it.a[it.end - 1]);
      }
      let last = null;
      let any = false;
      for (const x of iterable(it)) {
        last = x;
        any = true;
      }
      return any ? some(last) : null;
    }
    $nth(n) {
      const it = this.it;
      if (it instanceof ArrayIt) {
        const j = it.i + n;
        if (j >= it.end) {
          it.i = it.end;
          return null;
        }
        it.i = j + 1;
        return some(it.a[j]);
      }
      let i = 0;
      for (const x of iterable(it)) if (i++ === n) return some(x);
      return null;
    }
    $sum(op, start) {
      return this.$fold(start, op);
    }
    $product(op, start) {
      return this.$fold(start, op);
    }
    // Ties: `min` keeps the first, `max` the last, as in Rust.
    $min() {
      return this.$minBy(cmp);
    }
    $max() {
      return this.$maxBy(cmp);
    }
    $minBy(f) {
      let best = null, first = true;
      for (const x of iterable(this.it)) {
        if (first || f(x, best) < 0) best = x;
        first = false;
      }
      return first ? null : some(best);
    }
    $maxBy(f) {
      let best = null, first = true;
      for (const x of iterable(this.it)) {
        if (first || f(x, best) >= 0) best = x;
        first = false;
      }
      return first ? null : some(best);
    }
    $minByKey(f) {
      let best = null, bestKey, first = true;
      for (const x of iterable(this.it)) {
        const k = f(x);
        if (first || cmp(k, bestKey) < 0) [best, bestKey] = [x, k];
        first = false;
      }
      return first ? null : some(best);
    }
    $maxByKey(f) {
      let best = null, bestKey, first = true;
      for (const x of iterable(this.it)) {
        const k = f(x);
        if (first || cmp(k, bestKey) >= 0) [best, bestKey] = [x, k];
        first = false;
      }
      return first ? null : some(best);
    }
    $any(p) {
      for (const x of iterable(this.it)) if (p(x)) return true;
      return false;
    }
    $all(p) {
      for (const x of iterable(this.it)) if (!p(x)) return false;
      return true;
    }
    $find(p) {
      for (const x of iterable(this.it)) if (p(x)) return some(x);
      return null;
    }
    // `unzip()`: pairs into two Vecs.
    $unzip() {
      const a = [];
      const b = [];
      for (const [x, y] of iterable(this.it)) {
        a.push(x);
        b.push(y);
      }
      return [a, b];
    }
    $partition(p) {
      const yes = [];
      const no = [];
      for (const x of iterable(this.it)) (p(x) ? yes : no).push(x);
      return [yes, no];
    }
    // From the end; the index counts from the front, as in Rust.
    $rposition(p) {
      const all = Array.from(iterable(this.it));
      for (let i = all.length - 1; i >= 0; i--) if (p(all[i])) return i;
      return null;
    }
    $position(p) {
      let i = 0;
      for (const x of iterable(this.it)) {
        if (p(x)) return i;
        i++;
      }
      return null;
    }
    $findMap(f) {
      for (const x of iterable(this.it)) {
        const y = f(x);
        if (y != null) return y;
      }
      return null;
    }
    $fold(acc, f) {
      for (const x of iterable(this.it)) acc = f(acc, x);
      return acc;
    }
    $reduce(f) {
      const it = this.it;
      const first = it.next();
      if (first.done) return null;
      let acc = first.value;
      for (const x of iterable(it)) acc = f(acc, x);
      return some(acc);
    }
    $forEach(f) {
      for (const x of iterable(this.it)) f(x);
    }
    $collectVec() {
      const it = this.it;
      if (it instanceof ArrayIt) {
        const out = it.a.slice(it.i, it.end);
        it.i = it.end;
        return out;
      }
      return Array.from(iterable(it));
    }
    $collectDeque() {
      return Deque.from(iterable(this.it));
    }
    $collectSet() {
      return HashSet.from(iterable(this.it));
    }
    $collectMap() {
      return HashMap.from(iterable(this.it));
    }
    $collectBTreeSet() {
      return BTreeSet.from(iterable(this.it));
    }
    $collectBTreeMap() {
      return BTreeMap.from(iterable(this.it));
    }
    $collectIndexSet() {
      return IndexSet.from(iterable(this.it));
    }
    $collectIndexMap() {
      return IndexMap.from(iterable(this.it));
    }
    $collectHeap() {
      const a = Array.from(iterable(this.it));
      heapRebuild(a);
      return a;
    }
    $collectString() {
      let s = "";
      for (const x of iterable(this.it)) s += x;
      return s;
    }
    // `collect::<Result<C, E>>()`: the first `Err` stops it; otherwise `Ok` of the values
    // collected with `into` (`$collectVec`, ...).
    $collectResult(into) {
      const ok = [];
      for (const x of iterable(this.it)) {
        if (x.$tag === 1) return x;
        ok.push(x[0]);
      }
      return new Res(0, new Iter(ok[Symbol.iterator]())[into]());
    }
    // `collect::<Option<C>>()`: the first `None` stops it.
    $collectOption(into) {
      const some = [];
      for (const x of iterable(this.it)) {
        if (x == null) return null;
        some.push(x);
      }
      return new Iter(some[Symbol.iterator]())[into]();
    }
  }

  // `peekable()`'s source: a JS iterator with one item of lookahead.
  class PeekIt {
    constructor(it) {
      this.it = it;
      this.has = false;
      this.v = undefined;
    }
    [Symbol.iterator]() {
      return this;
    }
    next() {
      if (this.has) {
        this.has = false;
        return { done: false, value: this.v };
      }
      return this.it.next();
    }
    peek() {
      if (!this.has) {
        const r = this.it.next();
        if (r.done) return null;
        this.has = true;
        this.v = r.value;
      }
      return some(this.v);
    }
  }

  // A class's `std::ops` method by trait method name (`index_mut`): its key is numbered among
  // the type's operator impls (`index_mut$1`), so found by prefix once per class.
  const OP_FNS = new WeakMap();
  function opFn(c, name) {
    const proto = c == null ? null : Object.getPrototypeOf(c);
    if (proto == null || typeof proto !== "object") return undefined;
    let fns = OP_FNS.get(proto);
    if (!fns) OP_FNS.set(proto, (fns = {}));
    if (!(name in fns)) {
      let found;
      for (let p = proto; p && p !== Object.prototype && !found; p = Object.getPrototypeOf(p)) {
        const k = Object.getOwnPropertyNames(p).find((k) => k === name || k.startsWith(name + "$"));
        if (k && typeof p[k] === "function") found = p[k];
      }
      fns[name] = found;
    }
    return fns[name];
  }

  const NUM_TYPES = {};
  const NUM_EXT = new WeakMap();
  // `{:p}`'s made-up addresses: one per object, a new one per formatting of anything else.
  const PTRS = new WeakMap();
  let nextPtr = 0;
  const OP_METHODS = {
    "+": "add",
    "-": "sub",
    "*": "mul",
    "/": "div",
    "%": "rem",
    "&": "bitand",
    "|": "bitor",
    "^": "bitxor",
    "<<": "shl",
    ">>": "shr",
  };
  // `a & b`, `a << n` (and `|`, `^`, `>>`) on integers of kind `k` (or unknown: `null`). Shift
  // amounts are masked to the width, as Rust does in release builds.
  function bitOp(op, a, b, k) {
    if (typeof a === "bigint") {
      const n = BigInt(Number(b) & ((k ? k.bits : 128) - 1));
      const r = op === "&" ? a & b : op === "|" ? a | b : op === "^" ? a ^ b : op === "<<" ? a << n : a >> n;
      return k ? rt.$w128(r, k.signed, k.bits) : r;
    }
    const bits = k ? k.bits : 64;
    if (op === "<<" || op === ">>") {
      const n = Number(b) & (bits - 1);
      if (bits === 64) return op === "<<" ? rt.$shl64(a, n, k.signed) : rt.$shr64(a, n);
      return op === "<<" ? wrapInt(a << n, k) : k.signed ? a >> n : a >>> n;
    }
    if (bits === 64) return rt.$bit64(a, b, op, k ? k.signed : true);
    return wrapInt(op === "&" ? a & b : op === "|" ? a | b : a ^ b, k);
  }
  function divZero(op) {
    return op === "/" ? "attempt to divide by zero" : "attempt to calculate the remainder with a divisor of zero";
  }
  // An integer result wrapped to its type's width (`usize` / `isize` are JS numbers: as is).
  function wrapInt(r, k) {
    if (k.bits === 32) return k.signed ? r | 0 : r >>> 0;
    if (k.bits === 8 || k.bits === 16) {
      const m = 2 ** k.bits;
      r = ((r % m) + m) % m;
      return k.signed && r >= m / 2 ? r - m : r;
    }
    return r;
  }

  // A JS iterator as something `for...of` accepts without restarting it.
  function iterable(it) {
    return { [Symbol.iterator]: () => it };
  }

  // A struct's own method by its Rust name (`write`, or `write$` where Bitburner charges RAM for
  // the name), bound; null if it has none.
  function ownMethod(o, name) {
    if (o == null || typeof o !== "object") return null;
    const f = typeof o[name] === "function" ? o[name] : o[name + "$"];
    return typeof f === "function" ? f.bind(o) : null;
  }

  // What Rust's `IntoIterator` gives for a value: maps yield `(k, v)` pairs, strings their chars,
  // options zero or one item.
  function items(x) {
    if (x instanceof HashMap) return x.$entries();
    if (x == null) return [];
    if (typeof x === "object" || typeof x === "string") return x;
    return [x];
  }

  // Lines as Rust's `str::lines` splits them: on `\n`, dropping a trailing `\r`, with no final
  // empty line.
  function lines(s) {
    if (s === "") return [];
    const parts = s.split("\n");
    if (parts[parts.length - 1] === "") parts.pop();
    return parts.map((l) => (l.endsWith("\r") ? l.slice(0, -1) : l));
  }


  // Rust's `Result<T, E>`: `$tag` 0 is `Ok`, 1 is `Err`; the value is at `[0]`.
  class Res {
    constructor(tag, v) {
      this.$tag = tag;
      this[0] = v;
    }
    $eq(o) {
      return this.$tag === o.$tag && eq(this[0], o[0]);
    }
    $cmp(o) {
      if (this.$tag !== o.$tag) return this.$tag < o.$tag ? -1 : 1;
      return cmp(this[0], o[0]);
    }
    $clone() {
      return new Res(this.$tag, clone(this[0]));
    }
    $dbg() {
      return `${this.$tag ? "Err" : "Ok"}(${rt.$dbg(this[0])})`;
    }
  }

  // The error values of `str::parse`, with rustc's `Debug` and `Display` text.
  const PARSE_MESSAGES = {
    "ParseIntError:Empty": "cannot parse integer from empty string",
    "ParseIntError:InvalidDigit": "invalid digit found in string",
    "ParseIntError:PosOverflow": "number too large to fit in target type",
    "ParseIntError:NegOverflow": "number too small to fit in target type",
    "ParseFloatError:Empty": "cannot parse float from empty string",
    "ParseFloatError:Invalid": "invalid float literal",
    "ParseBoolError:": "provided string was not `true` or `false`",
    "ParseCharError:EmptyString": "cannot parse char from empty string",
    "ParseCharError:TooManyChars": "too many characters in string",
    "TryFromIntError:PosOverflow": "number too large to fit in target type",
    "TryFromIntError:NegOverflow": "number too small to fit in target type",
    "TryFromSliceError:": "could not convert slice to array",
    "FromUtf16Error:LoneSurrogate": "invalid utf-16: lone surrogate found",
    "CharTryFromError:": "converted integer out of range for `char`",
    "TryFromCharError:": "unicode code point out of range",
    "TryReserveError:": "memory allocation failed because the computed capacity exceeded the collection's maximum",
    "Error:": "an error occurred when formatting an argument",
    "BorrowError:": "RefCell already mutably borrowed",
    "BorrowMutError:": "RefCell already borrowed",
    "GetDisjointMutError:IndexOutOfBounds": "an index is out of bounds",
    "GetDisjointMutError:OverlappingIndices": "there were overlapping indices",
  };
  class ParseError {
    constructor(type, kind) {
      this.type = type;
      this.kind = kind;
    }
    $eq(o) {
      return this.type === o.type && this.kind === o.kind;
    }
    $dbg() {
      if (this.type === "GetDisjointMutError") return this.kind;
      if (this.type === "TryFromIntError") return `TryFromIntError(${this.kind})`;
      if (this.type === "TryFromSliceError" || this.type === "CharTryFromError" || this.type === "TryFromCharError") return `${this.type}(())`;
      return this.kind ? `${this.type} { kind: ${this.kind} }` : this.type;
    }
    toString() {
      return PARSE_MESSAGES[`${this.type}:${this.kind}`];
    }
  }

  // `str::from_utf8`'s error: where the valid prefix ends, and how long the bad sequence there
  // is (`null` when the bytes end inside a character), found as std finds them.
  class Utf8Error {
    constructor(bytes, owned) {
      this.type = "Utf8Error";
      if (owned) this.bytes = bytes;
      this.valid_up_to = bytes.length;
      this.error_len = null;
      const n = bytes.length;
      let i = 0;
      scan: while (i < n) {
        const b = bytes[i];
        if (b < 0x80) {
          i++;
          continue;
        }
        let w = 0;
        let lo = 0x80;
        let hi = 0xbf;
        if (b >= 0xc2 && b <= 0xdf) w = 2;
        else if (b >= 0xe0 && b <= 0xef) {
          w = 3;
          if (b === 0xe0) lo = 0xa0;
          if (b === 0xed) hi = 0x9f;
        } else if (b >= 0xf0 && b <= 0xf4) {
          w = 4;
          if (b === 0xf0) lo = 0x90;
          if (b === 0xf4) hi = 0x8f;
        }
        this.valid_up_to = i;
        if (!w) {
          this.error_len = 1;
          break;
        }
        for (let k = 1; k < w; k++) {
          if (i + k >= n) break scan;
          const c = bytes[i + k];
          if (c < (k === 1 ? lo : 0x80) || c > (k === 1 ? hi : 0xbf)) {
            this.error_len = k;
            break scan;
          }
        }
        i += w;
        this.valid_up_to = n;
      }
    }
    $eq(o) {
      return this.valid_up_to === o.valid_up_to && this.error_len === o.error_len;
    }
    $dbg() {
      const len = this.error_len === null ? "None" : `Some(${this.error_len})`;
      const e = `Utf8Error { valid_up_to: ${this.valid_up_to}, error_len: ${len} }`;
      return this.bytes ? `FromUtf8Error { bytes: [${this.bytes.join(", ")}], error: ${e} }` : e;
    }
    toString() {
      return this.error_len === null
        ? `incomplete utf-8 byte sequence from index ${this.valid_up_to}`
        : `invalid utf-8 sequence of ${this.error_len} bytes from index ${this.valid_up_to}`;
    }
  }

  // `char::decode_utf16`'s error: the unpaired surrogate (`unpaired_surrogate()`).
  class DecodeUtf16Error {
    constructor(code) {
      this.type = "DecodeUtf16Error";
      this.code = code;
    }
    $eq(o) {
      return this.code === o.code;
    }
    $dbg() {
      return `DecodeUtf16Error { code: ${this.code} }`;
    }
    toString() {
      return `unpaired surrogate found: ${this.code.toString(16)}`;
    }
  }

  // `RefCell<T>` / `Cell<T>`: the value at `.v`. No `$clone`: cloning an `Rc<RefCell<T>>` shares it.
  // `b` counts the `Ref`s held by `let` bindings, or is -1 while a `RefMut` is (`$refHold`).
  class RefCell {
    constructor(v, kind) {
      this.v = v;
      this.kind = kind;
      this.b = 0;
    }
    $eq(o) {
      return eq(this.v, o.v);
    }
  }

  function assertFailed(op, a, b, location, debug, message) {
    const fmt = debug ?? String;
    const extra = message ? `: ${message()}` : "";
    throw new CarciniPanic(
      `assertion \`left ${op} right\` failed${extra}
  left: ${fmt(a)}
 right: ${fmt(b)}`,
      location,
    );
  }


  // `std::cmp::Reverse(x)`: orders the other way round (a min-heap from a `BinaryHeap`).
  class Reverse {
    constructor(v) {
      this[0] = v;
    }
    $eq(o) {
      return eq(this[0], o[0]);
    }
    $cmp(o) {
      return cmp(o[0], this[0]);
    }
    $clone() {
      return new Reverse(clone(this[0]));
    }
    $dbg(f) {
      return `Reverse(${(f ?? rt.$dbgAny)(this[0])})`;
    }
  }

  // indexmap's IndexMap / IndexSet: the hash classes (a JS `Map` keeps insertion order) with
  // positions. `swap_remove` (what `remove` is) moves the last entry into the hole; `shift_remove`
  // closes it up. `valueOf` is a slot's key (`[k, v]` for a map, the item for a set).
  function indexed(Base, keyOfSlot, out) {
    return class extends Base {
      static from(items) {
        const h = new this();
        if (keyOfSlot === null) for (const x of items) h.$insert(x);
        else for (const [k, v] of items) h.$insert(k, v);
        return h;
      }
      $clone() {
        const h = new this.constructor();
        for (const [kk, slot] of this.m) h.m.set(kk, clone(slot));
        return h;
      }
      $slotAt(i) {
        if (i < 0 || i >= this.m.size) return undefined;
        let j = 0;
        for (const s of this.m.values()) if (j++ === i) return s;
        return undefined;
      }
      $getIndex(i) {
        const s = this.$slotAt(i);
        return s === undefined ? null : out(s);
      }
      // `map[i]` / `set[i]` (indexmap panics like a slice), and `map[i]` as a place.
      $at(i) {
        const s = this.$slotAt(i);
        if (s === undefined) throw new CarciniPanic(`index out of bounds: the len is ${this.m.size} but the index is ${usz(i)}`);
        return keyOfSlot === null ? s : s[1];
      }
      $atMut(i) {
        const s = this.$slotAt(i);
        if (s === undefined) throw new CarciniPanic(`index out of bounds: the len is ${this.m.size} but the index is ${usz(i)}`);
        return {
          get 0() {
            return s[1];
          },
          set 0(v) {
            s[1] = v;
          },
        };
      }
      $getIndexOf(k) {
        const kk = key(k);
        let j = 0;
        for (const x of this.m.keys()) {
          if (x === kk) return j;
          j++;
        }
        return null;
      }
      $first() {
        return this.$getIndex(0);
      }
      $last() {
        return this.$getIndex(this.m.size - 1);
      }
      $pop() {
        return this.$shiftRemoveIndex(this.m.size - 1);
      }
      $shiftRemoveIndex(i) {
        const s = this.$slotAt(i);
        if (s === undefined) return null;
        this.m.delete(key(keyOfSlot === null ? s : s[0]));
        return out(s);
      }
      $swapRemoveIndex(i) {
        const entries = [...this.m];
        if (i < 0 || i >= entries.length) return null;
        const removed = entries[i][1];
        const last = entries.pop();
        if (i < entries.length) entries[i] = last;
        this.m = new Map(entries);
        return out(removed);
      }
      $reverse() {
        this.m = new Map([...this.m].reverse());
      }
      $truncate(n) {
        if (n < this.m.size) this.m = new Map([...this.m].slice(0, n));
      }
      $sortWith(f) {
        this.m = new Map([...this.m].sort((a, b) => f(a[1], b[1])));
      }
    };
  }
  class IndexMap extends indexed(HashMap, (slot) => slot[0], (s) => [s[0], s[1]]) {
    // `get_index_mut(i)`: `[k, v]`, or `[k, slot]` (`asSlot`) for a number, string or bool value,
    // whose `[1]` reads and writes the map's.
    $getIndexMut(i, asSlot) {
      const s = this.$slotAt(i);
      if (s === undefined) return null;
      return asSlot ? [s[0], s] : [s[0], s[1]];
    }
    // `map[&k]` as a place.
    $keyMut(k) {
      const s = this.m.get(key(k));
      if (!s) throw new CarciniPanic("no entry found for key");
      return {
        get 0() {
          return s[1];
        },
        set 0(v) {
          s[1] = v;
        },
      };
    }
    $getFull(k) {
      const i = this.$getIndexOf(k);
      if (i === null) return null;
      const s = this.m.get(key(k));
      return [i, s[0], s[1]];
    }
    $insertFull(k, v) {
      const old = this.$insert(k, v);
      return [this.$getIndexOf(k), old];
    }
    $swapRemove(k) {
      const i = this.$getIndexOf(k);
      return i === null ? null : some(this.$swapRemoveIndex(i)[1]);
    }
    $shiftRemove(k) {
      return this.$remove(k);
    }
    $sortKeys() {
      this.$sortWith((a, b) => cmp(a[0], b[0]));
    }
    $sortBy(f) {
      this.$sortWith((a, b) => f(a[0], a[1], b[0], b[1]));
    }
  }
  class IndexSet extends indexed(HashSet, null, (x) => some(x)) {
    $insertFull(x) {
      const added = this.$insert(x);
      return [this.$getIndexOf(x), added];
    }
    $swapRemove(x) {
      const i = this.$getIndexOf(x);
      if (i === null) return false;
      this.$swapRemoveIndex(i);
      return true;
    }
    $shiftRemove(x) {
      return this.$remove(x);
    }
    $sort() {
      this.$sortWith(cmp);
    }
    $sortBy(f) {
      this.$sortWith(f);
    }
  }

  // Rust's BTreeSet / BTreeMap: the hash classes (for `get` / `contains`) plus `s`, what the Map
  // holds (elements, or `[k, v]` slots) in key order from index `h` on: `pop_first` moves `h`
  // instead of shifting. A single new key goes in by binary search; after `BTREE_BULK` of those
  // between ordered reads (a bulk load) the rest are appended and `s` is sorted at the next read.
  // `out` is what iteration yields for a stored item.
  const BTREE_BULK = 512;
  function btreeSorting(Base, keyOf, out) {
    return class extends Base {
      constructor() {
        super();
        this.s = [];
        this.h = 0;
        this.sorted = true;
        this.pending = 0;
      }
      $sort() {
        if (this.sorted) return;
        if (this.h !== 0) {
          this.s = this.s.slice(this.h);
          this.h = 0;
        }
        this.s.sort((a, b) => cmp(keyOf(a), keyOf(b)));
        this.sorted = true;
        this.pending = 0;
      }
      // The stored items in order, from index 0.
      $items() {
        this.$sort();
        if (this.h !== 0) {
          this.s = this.s.slice(this.h);
          this.h = 0;
        }
        return this.s;
      }
      // The index in `s` of the first item whose key is `>= k` (`> k` when `after`).
      $bound(k, after) {
        const s = this.s;
        let lo = this.h;
        let hi = s.length;
        while (lo < hi) {
          const mid = (lo + hi) >>> 1;
          const c = cmp(keyOf(s[mid]), k);
          if (c < 0 || (after && c === 0)) lo = mid + 1;
          else hi = mid;
        }
        return lo;
      }
      // A new item, just put in the Map.
      $added(x) {
        const s = this.s;
        if (!this.sorted) {
          s.push(x);
          return;
        }
        const k = keyOf(x);
        if (s.length === this.h || cmp(keyOf(s[s.length - 1]), k) < 0) {
          s.push(x);
        } else if (this.h !== 0 && cmp(k, keyOf(s[this.h])) < 0) {
          s[--this.h] = x;
        } else if (++this.pending > BTREE_BULK) {
          this.sorted = false;
          s.push(x);
        } else {
          s.splice(this.$bound(k, false), 0, x);
        }
      }
      // A stored item, just deleted from the Map.
      $removed(x) {
        this.$sort();
        const s = this.s;
        let i = this.$bound(keyOf(x), false);
        if (s[i] !== x) i = s.indexOf(x, this.h);
        if (i === this.h) {
          s[i] = undefined;
          this.h++;
          if (this.h > 64 && this.h * 2 > s.length) {
            this.s = s.slice(this.h);
            this.h = 0;
          }
        } else if (i >= 0) {
          s.splice(i, 1);
        }
      }
      $retain(p) {
        const s = this.$items();
        let j = 0;
        for (let i = 0; i < s.length; i++) {
          const x = s[i];
          if (p(x)) s[j++] = x;
          else this.m.delete(key(keyOf(x)));
        }
        s.length = j;
      }
      $clear() {
        super.$clear();
        this.s = [];
        this.h = 0;
        this.sorted = true;
        this.pending = 0;
      }
      $clone() {
        const c = new this.constructor();
        for (const x of this.$items()) {
          const y = clone(x);
          c.m.set(key(keyOf(y)), y);
          c.s.push(y);
        }
        return c;
      }
      $append(other) {
        this.$extend(Array.from(other));
        other.$clear();
      }
      // The first / last entry, as stored (an element, or a `[k, v]` slot).
      $firstSlot() {
        this.$sort();
        return this.h < this.s.length ? this.s[this.h] : null;
      }
      $lastSlot() {
        this.$sort();
        return this.h < this.s.length ? this.s[this.s.length - 1] : null;
      }
      $popSlot(first) {
        this.$sort();
        if (this.h >= this.s.length) return null;
        const x = first ? this.s[this.h] : this.s[this.s.length - 1];
        this.m.delete(key(keyOf(x)));
        this.$removed(x);
        return x;
      }
      // `range(lo..hi)` / `range(lo..=hi)` / `range(lo..)` / `range(..hi)`: the entries with
      // keys in it, in order (`undefined` for an open end).
      // (`after`: the start is `Excluded`.)
      $range(lo, hi, inclusive, after = false) {
        if (lo !== undefined && hi !== undefined) {
          const c = cmp(lo, hi);
          if (c > 0) {
            throw new CarciniPanic(`range start is greater than range end in ${this.constructor.name}`, "<std>");
          }
          if (c === 0 && after && !inclusive) {
            throw new CarciniPanic(`range start and end are equal and excluded in ${this.constructor.name}`, "<std>");
          }
        }
        this.$sort();
        const i = lo === undefined ? this.h : this.$bound(lo, after);
        const j = hi === undefined ? this.s.length : this.$bound(hi, inclusive);
        const part = i < j ? this.s.slice(i, j) : [];
        return new Iter(new MapIt(part[Symbol.iterator](), out));
      }
      // `range((Bound::Excluded(a), Bound::Included(b)))` (the bound prelude's enum: `$tag` 0
      // `Included`, 1 `Excluded`, 2 `Unbounded`), or a range value (`let r = a..b; m.range(r)`).
      $rangeArg(a) {
        if (Array.isArray(a)) {
          const [s, e] = a;
          const at = (b) => (b.$tag === 2 ? undefined : b[0]);
          return this.$range(at(s), at(e), e.$tag === 0, s.$tag === 1);
        }
        const it = a.it;
        return this.$range(it.open ? undefined : it.i, it.hi ?? undefined, it.incl);
      }
      // Iteration, in key order.
      [Symbol.iterator]() {
        return new MapIt(this.$items()[Symbol.iterator](), out);
      }
    };
  }

  class BTreeSet extends btreeSorting(HashSet, (x) => x, (x) => x) {
    static from(items) {
      const s = new BTreeSet();
      for (const x of items) s.$insert(x);
      return s;
    }
    $insert(x) {
      const k = key(x);
      if (this.m.has(k)) return false;
      this.m.set(k, x);
      this.$added(x);
      return true;
    }
    $remove(x) {
      const k = key(x);
      if (!this.m.has(k)) return false;
      const stored = this.m.get(k);
      this.m.delete(k);
      this.$removed(stored);
      return true;
    }
    [Symbol.iterator]() {
      return this.$items()[Symbol.iterator]();
    }
    $first() {
      return this.$firstSlot();
    }
    $last() {
      return this.$lastSlot();
    }
    $popFirst() {
      return this.$popSlot(true);
    }
    $popLast() {
      return this.$popSlot(false);
    }
    // Set operations yield in order, like a merge of the two sorted sets.
    $union(other) {
      return sortedIter(super.$union(other));
    }
    $intersection(other) {
      return sortedIter(super.$intersection(other));
    }
    $difference(other) {
      return sortedIter(super.$difference(other));
    }
    $symmetricDifference(other) {
      return sortedIter(super.$symmetricDifference(other));
    }
  }

  function sortedIter(it) {
    const all = Array.from(it).sort(cmp);
    return new Iter(all[Symbol.iterator]());
  }

  class BTreeMap extends btreeSorting(HashMap, (slot) => slot[0], (slot) => [slot[0], slot[1]]) {
    static from(pairs) {
      const h = new BTreeMap();
      for (const [k, v] of pairs) h.$insert(k, v);
      return h;
    }
    $insert(k, v) {
      const kk = key(k);
      const slot = this.m.get(kk);
      if (slot) {
        const old = slot[1];
        slot[1] = v;
        return some(old);
      }
      const s = [k, v];
      this.m.set(kk, s);
      this.$added(s);
      return null;
    }
    $remove(k) {
      const kk = key(k);
      const slot = this.m.get(kk);
      if (!slot) return null;
      this.m.delete(kk);
      this.$removed(slot);
      return some(slot[1]);
    }
    $slots() {
      return this.$items()[Symbol.iterator]();
    }
    $entries() {
      return new Iter(this[Symbol.iterator]());
    }
    $keys() {
      return new Iter(new MapIt(this.$items()[Symbol.iterator](), (slot) => slot[0]));
    }
    $values() {
      return new Iter(new MapIt(this.$items()[Symbol.iterator](), (slot) => slot[1]));
    }
    $append(other) {
      this.$extend(Array.from(other.$entries()));
      other.$clear();
    }
    $firstKeyValue() {
      const s = this.$firstSlot();
      return s && [s[0], s[1]];
    }
    $lastKeyValue() {
      const s = this.$lastSlot();
      return s && [s[0], s[1]];
    }
    $popFirst() {
      const s = this.$popSlot(true);
      return s && [s[0], s[1]];
    }
    $popLast() {
      const s = this.$popSlot(false);
      return s && [s[0], s[1]];
    }
  }

  // Rust's BinaryHeap is a JS array kept in std's heap order (same sift algorithms, so `{:?}` and
  // `iter()` show the same order rustc's does).
  function siftUp(a, start, pos) {
    const elem = a[pos];
    while (pos > start) {
      const parent = (pos - 1) >> 1;
      if (cmp(elem, a[parent]) <= 0) break;
      a[pos] = a[parent];
      pos = parent;
    }
    a[pos] = elem;
    return pos;
  }
  function siftDownRange(a, pos, end) {
    const elem = a[pos];
    let child = 2 * pos + 1;
    while (child <= end - 2) {
      if (cmp(a[child], a[child + 1]) <= 0) child += 1;
      if (cmp(elem, a[child]) >= 0) {
        a[pos] = elem;
        return;
      }
      a[pos] = a[child];
      pos = child;
      child = 2 * pos + 1;
    }
    if (child === end - 1 && cmp(elem, a[child]) < 0) {
      a[pos] = a[child];
      pos = child;
    }
    a[pos] = elem;
  }
  function siftDownToBottom(a, pos) {
    const end = a.length;
    const start = pos;
    const elem = a[pos];
    let child = 2 * pos + 1;
    while (child <= end - 2) {
      if (cmp(a[child], a[child + 1]) <= 0) child += 1;
      a[pos] = a[child];
      pos = child;
      child = 2 * pos + 1;
    }
    if (child === end - 1) {
      a[pos] = a[child];
      pos = child;
    }
    a[pos] = elem;
    siftUp(a, start, pos);
  }
  function heapRebuild(a) {
    let n = a.length >> 1;
    while (n > 0) {
      n -= 1;
      siftDownRange(a, n, a.length);
    }
  }
  // std's `rebuild_tail`: after appending items from `start`, rebuild or sift each up.
  function heapRebuildTail(a, start) {
    if (start === a.length) return;
    const tail = a.length - start;
    const log2 = (x) => 31 - Math.clz32(x);
    const rebuild =
      start < tail ? true : a.length <= 2048 ? 2 * a.length < tail * log2(start) : 2 * a.length < tail * 11;
    if (rebuild) heapRebuild(a);
    else for (let i = start; i < a.length; i++) siftUp(a, 0, i);
  }

  // UTF-8 byte offsets of a JS (UTF-16) string. A string's UTF-8 length counts each unit below
  // 0x80 as 1, below 0x800 as 2, a surrogate pair as 4 and any other unit (a lone surrogate too,
  // as `for (const c of s)` sees it) as 3.
  function utf8Len(s) {
    const n = s.length;
    let b = n;
    for (let i = 0; i < n; i++) {
      const c = s.charCodeAt(i);
      if (c < 0x80) continue;
      if (c < 0x800) b += 1;
      else if (c >= 0xd800 && c < 0xdc00 && i + 1 < n && (s.charCodeAt(i + 1) & 0xfc00) === 0xdc00) {
        b += 2;
        i++;
      } else b += 2;
    }
    return b;
  }
  // What `s.len()`, `s.as_bytes()[i]`, `&s[a..b]` and `is_char_boundary` need to know about a
  // string, for the last two long strings seen (strings are values, so a loop over one string
  // passes the same one each time): its UTF-8 length, whether it's ASCII (byte offsets are then
  // UTF-16 offsets), and its bytes once asked for.
  const strInfoMin = 32;
  let strInfoA = { s: "", len: 0, ascii: true, bytes: null };
  let strInfoB = strInfoA;
  function strInfo(s) {
    if (strInfoA.s === s) return strInfoA;
    if (strInfoB.s === s) {
      const t = strInfoA;
      strInfoA = strInfoB;
      strInfoB = t;
      return strInfoA;
    }
    const len = utf8Len(s);
    const info = { s, len, ascii: len === s.length, bytes: null };
    if (s.length >= strInfoMin) {
      strInfoB = strInfoA;
      strInfoA = info;
    }
    return info;
  }
  function strBytes(info) {
    return (info.bytes ??= new TextEncoder().encode(info.s));
  }
  // `Vec` capacity beyond `len()`, set by `with_capacity` / `reserve` and kept through `clear`
  // and pops, as in std. Arrays not in the table have capacity `len()`.
  const vecCaps = new WeakMap();


  const rt = {
    CarciniPanic,
    CarciniError,
    CarciniExit,
    // `std::env::args()`: hosts set the program's arguments (its name first).
    $setArgs(args) {
      argv = Array.from(args, String);
    },
    $envArgs() {
      return rt.$iter(argv.slice());
    },
    // `std::process::id()`: node's pid; 1 where there is no process (a browser, Bitburner).
    $processId() {
      return globalThis.process?.pid ?? 1;
    },
    $exit(code) {
      rt.$flush();
      throw new CarciniExit(code);
    },
    $exitWith(code, text, toStdout) {
      write(text, !toStdout);
      rt.$flush();
      const e = new CarciniExit(code);
      e.text = text;
      throw e;
    },
    // The bundled `chrono-tz`, on the host's `Intl` time zone data.
    $tzOffset(zone, ms) {
      if (zone === "UTC") return 0;
      const parts = tzFormat(zone, "en-US").formatToParts(new Date(ms));
      const get = (t) => Number(parts.find((p) => p.type === t)?.value);
      const wall = Date.UTC(get("year"), get("month") - 1, get("day"), get("hour") % 24, get("minute"), get("second"));
      return Math.round((wall - Math.floor(ms / 1000) * 1000) / 1000);
    },
    $tzAbbr(zone, ms) {
      if (zone === "UTC" || zone === "Etc/UTC") return "UTC";
      const d = new Date(ms);
      for (const loc of ["en-US", "en-GB", "en-AU", "en-IN", "ja-JP", "en-NZ", "en-CA"]) {
        const name = new Intl.DateTimeFormat(loc, { timeZone: zone, timeZoneName: "short" })
          .formatToParts(d)
          .find((p) => p.type === "timeZoneName")?.value;
        if (name && /^[A-Z]{2,5}$/.test(name) && !(name === "GMT" && rt.$tzOffset(zone, ms) !== 0)) return name;
      }
      // (The tz database's numeric names: `+04`, `+0530`.)
      const off = rt.$tzOffset(zone, ms);
      // (At offset 0 the tz database's name is GMT: London in winter, Reykjavik, Accra.)
      if (off === 0) return "GMT";
      const a = Math.abs(off);
      const h = String(Math.floor(a / 3600)).padStart(2, "0");
      const m = Math.floor(a / 60) % 60;
      return (off < 0 ? "-" : "+") + h + (m ? String(m).padStart(2, "0") : "");
    },
    $tzValid(zone) {
      try {
        tzFormat(zone, "en-US");
        return zone.includes("/") || zone === "UTC" || zone === "GMT";
      } catch {
        return false;
      }
    },
    $tzIntern(zone) {
      let i = tzNames.indexOf(zone);
      if (i < 0) i = tzNames.push(zone) - 1;
      return i;
    },
    $tzName(id) {
      return tzNames[id];
    },
    // A Netscript `main(ns)` that can exit: a `CarciniExit` ends the script quietly, showing
    // what it was given to print (clap's help or error) in the terminal.
    $nsExit(ns, e) {
      if (e?.name !== "CarciniExit") return false;
      if (e.text) ns.tprint(e.text.replace(/\n$/, ""));
      return true;
    },

    // Output. Bitburner and tests can redirect with $setOutput.
    $setOutput(out, err) {
      outSink = out ?? outSink;
      errSink = err ?? errSink;
      outBuf = errBuf = "";
    },
    $flush() {
      if (outBuf) outSink(outBuf);
      if (errBuf) errSink(errBuf);
      outBuf = errBuf = "";
    },
    $println(s) { write(s + "\n", false); },
    $print(s) { write(s, false); },
    $eprintln(s) { write(s + "\n", true); },
    $eprint(s) { write(s, true); },

    $panic(message, location) {
      throw new CarciniPanic(message, location);
    },
    // Iteration guards (`setIterationGuards`): a loop over a collection that changes length
    // while it runs, which rustc rejects as a borrow conflict.
    $guardPanic(location) {
      throw new CarciniPanic("collection changed while a loop was iterating over it (rustc rejects this: cannot borrow it as mutable because it is also borrowed as immutable)", location);
    },
    *$guard(c, location) {
      const size = () => (Array.isArray(c) ? c.length : c.$len());
      const n = size();
      for (const x of c) {
        if (size() !== n) rt.$guardPanic(location);
        yield x;
      }
      if (size() !== n) rt.$guardPanic(location);
    },
    *$guardSlots(m, location) {
      const n = m.$len();
      for (const slot of m.$slots()) {
        if (m.$len() !== n) rt.$guardPanic(location);
        yield slot;
      }
      if (m.$len() !== n) rt.$guardPanic(location);
    },
    $assertEq(a, b, location, debug, message) {
      if (!eq(a, b)) assertFailed("==", a, b, location, debug, message);
    },
    $assertNe(a, b, location, debug, message) {
      if (eq(a, b)) assertFailed("!=", a, b, location, debug, message);
    },

    // Integer arithmetic with debug-build overflow checks (`min`/`max` are BigInts).
    $ckArith(a, b, op, min, max, location) {
      let r;
      if (typeof a === "bigint") r = op === "+" ? a + b : op === "-" ? a - b : a * b;
      else {
        r = op === "+" ? a + b : op === "-" ? a - b : a * b;
        // Past 2^53 a JS number is inexact: redo it in BigInt.
        if (!Number.isSafeInteger(r)) {
          const x = BigInt(a);
          const y = BigInt(b);
          const e = op === "+" ? x + y : op === "-" ? x - y : x * y;
          if (e < min || e > max) r = e;
          else return Number(e);
        }
      }
      if (r < min || r > max) {
        const what = op === "+" ? "add" : op === "-" ? "subtract" : "multiply";
        throw new CarciniPanic(`attempt to ${what} with overflow`, location);
      }
      return r;
    },
    $ckDiv(a, b, rem, min, max, location) {
      const big = typeof a === "bigint";
      if (big ? b === 0n : b === 0) {
        throw new CarciniPanic(
          rem ? "attempt to calculate the remainder with a divisor of zero" : "attempt to divide by zero",
          location,
        );
      }
      if (min < 0 && a == min && b == -1) {
        throw new CarciniPanic(
          rem ? "attempt to calculate the remainder with overflow" : "attempt to divide with overflow",
          location,
        );
      }
      if (big) return rem ? a % b : a / b;
      return rem ? a % b : Math.trunc(a / b);
    },
    $ckNeg(v, min, location) {
      // `v` is already negated: `-min` came out past `max`.
      if (v != 0 && -v == min) throw new CarciniPanic("attempt to negate with overflow", location);
      return v;
    },
    $ckAbs(v, min, location) {
      if (v == min && min < 0) throw new CarciniPanic("attempt to negate with overflow", location);
      return v < 0 ? -v : v;
    },
    $ckPow(x, n, min, max, location) {
      const big = typeof x === "bigint";
      const r = BigInt(x) ** BigInt(n);
      if (r < min || r > max) throw new CarciniPanic("attempt to exponentiate with overflow", location);
      return big ? r : Number(r);
    },
    $ckShift(n, bits, what, location) {
      if (n < 0 || n >= bits) throw new CarciniPanic(`attempt to ${what} with overflow`, location);
      return n;
    },
    // Integer arithmetic.
    $idiv(a, b) {
      if (b === 0) throw new CarciniPanic("attempt to divide by zero", "<arith>");
      return Math.trunc(a / b);
    },
    $irem(a, b) {
      if (b === 0) throw new CarciniPanic("attempt to calculate the remainder with a divisor of zero", "<arith>");
      return a % b;
    },
    $remEuclid(a, b) {
      const r = rt.$irem(a, b);
      return r < 0 ? r + Math.abs(b) : r;
    },
    $divEuclid(a, b) {
      const q = rt.$idiv(a, b);
      return a % b < 0 ? (b > 0 ? q - 1 : q + 1) : q;
    },
    // Float `rem_euclid` / `div_euclid`: no panic on zero (NaN, like Rust).
    $fremEuclid(a, b) {
      const r = a % b;
      return r < 0 ? r + Math.abs(b) : r;
    },
    $fdivEuclid(a, b) {
      const q = Math.trunc(a / b);
      return a % b < 0 ? (b > 0 ? q - 1 : q + 1) : q;
    },
    // `f64::signum`: 1.0 for +0.0, -1.0 for -0.0, NaN for NaN.
    $fsignum(x) {
      if (Number.isNaN(x)) return NaN;
      return x > 0 || Object.is(x, 0) ? 1 : -1;
    },
    $fract(x) {
      return x - Math.trunc(x);
    },
    $isSignNegative(x) {
      return x < 0 || Object.is(x, -0);
    },
    // `x.classify()`: the `FpCategory` variant's name (`f32`: its own subnormal range).
    $fpClass(x, f32) {
      if (Number.isNaN(x)) return "Nan";
      if (!Number.isFinite(x)) return "Infinite";
      if (x === 0) return "Zero";
      return Math.abs(x) < (f32 ? 1.1754943508222875e-38 : 2.2250738585072014e-308) ? "Subnormal" : "Normal";
    },
    $isNormal(x) {
      return Number.isFinite(x) && Math.abs(x) >= 2.2250738585072014e-308;
    },
    $copysign(a, b) {
      const neg = b < 0 || Object.is(b, -0) || (Number.isNaN(b) && rt.$transmute(b, "f64", "u64") >= 2 ** 63);
      return neg ? -Math.abs(a) : Math.abs(a);
    },
    // `ilog2` / `ilog10`: panics for zero and negatives, like Rust.
    $ilog(x, base) {
      if (x <= 0) throw new CarciniPanic("argument of integer logarithm must be positive", "<std>");
      let n = 0;
      for (let v = typeof x === "bigint" ? x : Math.trunc(x); v >= base; v = typeof v === "bigint" ? v / BigInt(base) : Math.floor(v / base)) n++;
      return n;
    },
    // `checked_ilog2` / `checked_ilog10` / `checked_ilog(base)`: `None` for zero, negatives or a
    // base below 2.
    $checkedIlog(x, base) {
      return x <= 0 || base < 2 ? null : rt.$ilog(x, Number(base));
    },
    $ilogBase(x, base, location) {
      if (base < 2) throw new CarciniPanic("base of integer logarithm must be at least 2", location);
      return rt.$ilog(x, Number(base));
    },
    // `a.midpoint(b)` on integers: `(a + b) / 2` without overflow, rounded towards zero.
    $midpoint(a, b) {
      return typeof a === "bigint" ? (a + b) / 2n : Math.trunc((a + b) / 2);
    },
    // `a.midpoint(b)` on floats: halve first when the sum overflows.
    $fmidpoint(a, b, f32) {
      if (f32) return Math.fround((a + b) / 2);
      const s = a + b;
      return Number.isFinite(s) || !Number.isFinite(a) || !Number.isFinite(b) ? s / 2 : a / 2 + b / 2;
    },
    // `x.round_ties_even()`: half-way cases go to the even neighbour.
    $roundTiesEven(x) {
      const r = Math.round(x);
      return Math.abs(x % 1) === 0.5 && r % 2 !== 0 ? r - 1 : r;
    },
    // `x.next_up()` (`dir` 1) / `x.next_down()` (-1), at `f32`'s or `f64`'s precision.
    $floatStep(x, dir, f32) {
      if (Number.isNaN(x) || x === dir * Infinity) return x;
      if (x === 0) return dir * (f32 ? 2 ** -149 : Number.MIN_VALUE);
      const dv = new DataView(new ArrayBuffer(8));
      const away = (x > 0) === (dir > 0);
      if (f32) {
        dv.setFloat32(0, x);
        dv.setUint32(0, dv.getUint32(0) + (away ? 1 : -1));
        return dv.getFloat32(0);
      }
      dv.setFloat64(0, x);
      dv.setBigUint64(0, dv.getBigUint64(0) + (away ? 1n : -1n));
      return dv.getFloat64(0);
    },
    $isqrt(x) {
      if (x < 0) throw new CarciniPanic("argument of integer square root cannot be negative", "<std>");
      let r = Math.floor(Math.sqrt(x));
      while (r * r > x) r--;
      while ((r + 1) * (r + 1) <= x) r++;
      return r;
    },
    $ipow32(x, n) {
      let result = 1;
      for (let i = 0; i < n; i++) result = Math.imul(result, x);
      return result;
    },
    // `float as int`: truncate, saturate, NaN -> 0.
    $f2i(x, min, max) {
      if (Number.isNaN(x)) return 0;
      return Math.min(Math.max(Math.trunc(x), min), max);
    },
    // Rust rounds half away from zero; Math.round rounds half up.
    $round(x) {
      return x < 0 ? -Math.round(-x) : Math.round(x);
    },
    $clamp(x, lo, hi) {
      return Math.min(Math.max(x, lo), hi);
    },
    // `f64::max` / `f64::min`: a NaN operand gives the other one.
    $fmax(a, b) {
      return a >= b || b !== b ? a : b;
    },
    $fmin(a, b) {
      return a <= b || b !== b ? a : b;
    },
    // `u64` / `usize` `wrapping_add` / `wrapping_sub`: into [0, 2^64) (a double past 2^53).
    $wrapU64(x) {
      return x < 0 ? x + 2 ** 64 : x >= 2 ** 64 ? x - 2 ** 64 : x;
    },
    // The bundled num-bigint's `BigUint` / `BigInt` (num_prelude.rs): a struct whose `__v` is a
    // JS BigInt. `signed` says which type, for underflow and the panics' wording.
    $bn: {
      // An operand as a BigInt: a number (truncated, as `to_biguint` on a float), a BigInt, or
      // a `BigUint` / `BigInt` value.
      of(x) {
        return typeof x === "bigint" ? x : typeof x === "number" ? BigInt(Math.trunc(x)) : x.__v;
      },
      op(op, a, b, signed) {
        a = rt.$bn.of(a);
        b = rt.$bn.of(b);
        let r;
        switch (op) {
          case "+": r = a + b; break;
          case "-": r = a - b; break;
          case "*": r = a * b; break;
          case "/":
          case "%":
            if (b === 0n) throw new CarciniPanic(op === "/" ? "attempt to divide by zero" : "attempt to calculate the remainder with a divisor of zero");
            r = op === "/" ? a / b : a % b;
            break;
          case "&": r = a & b; break;
          case "|": r = a | b; break;
          case "^": r = a ^ b; break;
          case "<<": r = a << b; break;
          case ">>": r = a >> b; break;
          case "neg": r = -a; break;
        }
        if (!signed && r < 0n) throw new CarciniPanic("Cannot subtract b from a because b is larger than a.");
        return r;
      },
      root(v, n, signed) {
        if (n === 0) throw new CarciniPanic("root degree cannot be zero");
        const neg = v < 0n;
        if (neg && n % 2 === 0) throw new CarciniPanic(n === 2 ? "imaginary square root" : "root of degree " + n + " is imaginary");
        if (neg) return -rt.$bn.root(-v, n, signed);
        if (v < 2n || n === 1) return v;
        const N = BigInt(n);
        // Newton's method from above (2^ceil(bits / n) is past the root) decreases to the floor.
        let x = 1n << BigInt(Math.ceil(v.toString(2).length / n));
        for (;;) {
          const y = ((N - 1n) * x + v / x ** (N - 1n)) / N;
          if (y >= x) return x;
          x = y;
        }
      },
      // A one-argument method: `name(a, b)`.
      fn(name, a, b, signed) {
        a = rt.$bn.of(a);
        const B = b === undefined || b === null ? 0n : rt.$bn.of(b);
        const floorDiv = (x, y) => {
          if (y === 0n) throw new CarciniPanic("attempt to divide by zero");
          const q = x / y;
          return (x % y !== 0n) && ((x < 0n) !== (y < 0n)) ? q - 1n : q;
        };
        const gcd = (x, y) => {
          x = x < 0n ? -x : x;
          y = y < 0n ? -y : y;
          while (y) [x, y] = [y, x % y];
          return x;
        };
        switch (name) {
          case "sqrt": return rt.$bn.root(a, 2, signed);
          case "cbrt": return rt.$bn.root(a, 3, signed);
          case "nth_root": return rt.$bn.root(a, Number(B), signed);
          case "pow": return a ** B;
          case "abs": return a < 0n ? -a : a;
          case "signum": return a < 0n ? -1n : a > 0n ? 1n : 0n;
          case "gcd": return gcd(a, B);
          case "lcm": return a === 0n || B === 0n ? 0n : (a < 0n ? -a : a) / gcd(a, B) * (B < 0n ? -B : B);
          case "div_floor": return floorDiv(a, B);
          case "mod_floor": return a - floorDiv(a, B) * B;
          case "div_ceil": return -floorDiv(-a, B);
        }
        throw new Error("$bn.fn: " + name);
      },
      modpow(a, e, m, signed) {
        a = rt.$bn.of(a);
        e = rt.$bn.of(e);
        m = rt.$bn.of(m);
        if (m === 0n) throw new CarciniPanic("attempt to calculate with zero modulus!");
        if (e < 0n) throw new CarciniPanic("negative exponentiation is not supported!");
        const am = m < 0n ? -m : m;
        let base = ((a % am) + am) % am;
        let r = 1n % am;
        while (e > 0n) {
          if (e & 1n) r = (r * base) % am;
          base = (base * base) % am;
          e >>= 1n;
        }
        // Like `mod_floor`: in [0, m) for m > 0, (m, 0] for m < 0.
        return m < 0n && r !== 0n ? r + m : r;
      },
      // Numeric facts: `bits` (of the magnitude), `count_ones`, `trailing_zeros` (null for 0).
      num(name, a) {
        a = rt.$bn.of(a);
        const m = a < 0n ? -a : a;
        switch (name) {
          case "bits": return m === 0n ? 0 : m.toString(2).length;
          case "count_ones": return m.toString(2).replace(/0/g, "").length;
          case "trailing_zeros": {
            if (m === 0n) return null;
            const s = m.toString(2);
            return s.length - 1 - s.lastIndexOf("1");
          }
        }
        throw new Error("$bn.num: " + name);
      },
      bit(a, i) {
        return ((rt.$bn.of(a) >> BigInt(i)) & 1n) === 1n;
      },
      setBit(a, i, value) {
        const b = 1n << BigInt(i);
        return value ? a | b : a & ~b;
      },
      // A primitive's value when it fits in [lo, hi] (BigInt bounds), else `None`.
      to(a, lo, hi) {
        a = rt.$bn.of(a);
        return a >= lo && a <= hi ? Number(a) : null;
      },
      toF64(a) {
        return Number(rt.$bn.of(a));
      },
      // `to_biguint()` of a primitive or a `BigInt`: `None` below zero.
      toUnsigned(x) {
        if (typeof x === "number" && !Number.isFinite(x)) return null;
        const v = rt.$bn.of(x);
        return v < 0n ? null : v;
      },
      toSigned(x) {
        return typeof x === "number" && !Number.isFinite(x) ? null : rt.$bn.of(x);
      },
      // num-bigint's `from_str_radix`: an optional `+` (or `-` when signed), then digits with
      // `_` between them. `null` when that fails.
      parse(s, radix, signed) {
        let neg = false;
        if (s.startsWith("+") && !s.startsWith("++")) s = s.slice(1);
        else if (signed && s.startsWith("-") && !s.startsWith("-+") && !s.startsWith("--")) {
          neg = true;
          s = s.slice(1);
        }
        if (s === "" || s.startsWith("_")) return null;
        let v = 0n;
        const R = BigInt(radix);
        for (const c of s) {
          if (c === "_") continue;
          const d = parseInt(c, 36);
          if (Number.isNaN(d) || d >= radix) return null;
          v = v * R + BigInt(d);
        }
        return neg ? -v : v;
      },
      // Whether a failed parse was of an empty string (`Empty`, else `InvalidDigit`).
      parseEmpty(s, signed) {
        if (s.startsWith("+") && !s.startsWith("++")) s = s.slice(1);
        else if (signed && s.startsWith("-") && !s.startsWith("-+") && !s.startsWith("--")) s = s.slice(1);
        return s === "";
      },
      str(a, radix) {
        return rt.$bn.of(a).toString(radix);
      },
      // `{}`, `{:x}`, `{:#b}`, ..: sign, prefix, then the width (zeros after the sign and prefix).
      fmt(f, a, radix, prefix, upper) {
        const v = rt.$bn.of(a);
        const o = f.o;
        let digits = (v < 0n ? -v : v).toString(radix);
        if (upper) digits = digits.toUpperCase();
        let s = (v < 0n ? "-" : o?.plus ? "+" : "") + (o?.alt ? prefix : "") + digits;
        if (o && o.w != null) s = rt.$pad(s, o.w, o.align, o.fill, o.zero, true);
        return rt.$write(f, s, false);
      },
    },

    // Vec (JS arrays). Panic messages match rustc's.
    $ix(v, i, location) {
      if (i >= 0 && i < v.length) return i;
      throw new CarciniPanic(`index out of bounds: the len is ${v.length} but the index is ${usz(i)}`, location);
    },
    $get(v, i, location) {
      return arr(v)[rt.$ix(v, i, location)];
    },
    // The failing side of an inline bounds check.
    $oob(v, i, location) {
      throw new CarciniPanic(`index out of bounds: the len is ${v.length} but the index is ${usz(i)}`, location);
    },
    $vecRepeat(value, n, cloneEach) {
      const v = new Array(n);
      for (let i = 0; i < n; i++) v[i] = cloneEach ? clone(value) : value;
      return v;
    },
    $vecInsert(v, i, x, location) {
      if (uz(i) > v.length) {
        throw new CarciniPanic(`insertion index (is ${usz(i)}) should be <= len (is ${v.length})`, location);
      }
      v.splice(i, 0, x);
    },
    $vecRemove(v, i, location) {
      if (uz(i) >= v.length) {
        throw new CarciniPanic(`removal index (is ${usz(i)}) should be < len (is ${v.length})`, location);
      }
      return v.splice(i, 1)[0];
    },
    $vecSwap(v, a, b, location) {
      rt.$ix(v, a, location);
      rt.$ix(v, b, location);
      const view = v[VIEW];
      if (view !== undefined) {
        v = view.v;
        a += view.lo;
        b += view.lo;
      } else {
        v = arr(v);
      }
      const x = v[a];
      v[a] = v[b];
      v[b] = x;
    },
    $vecTruncate(v, n) {
      if (n < v.length) v.length = n;
    },
    $vecClear(v) {
      v.length = 0;
    },
    $contains(v, x) {
      return v.some((e) => eq(e, x));
    },
    // Not `push(...other)`: spreading a large array overflows the call stack.
    $extend(v, other) {
      for (const x of other) v.push(x);
    },
    // `c.extend(xs)` on a `C: Extend<T>`: by what `c` is (a string's new value is returned).
    $extendAny(c, xs) {
      if (typeof c === "string") {
        for (const x of xs) c += x;
      } else if (typeof c.$extend === "function") {
        c.$extend(xs);
      } else if (typeof c.extend === "function") {
        c.extend(xs);
      } else {
        for (const x of xs) c.push(x);
      }
      return c;
    },
    $pop(v) {
      return v.length ? some(v.pop()) : null;
    },
    $first(v) {
      return v.length ? some(v instanceof Deque ? v.$at(0) : v[0]) : null;
    },
    $last(v) {
      return v.length ? some(v instanceof Deque ? v.$at(v.n - 1) : v[v.length - 1]) : null;
    },
    $vget(v, i) {
      return i >= 0 && i < v.length ? some(v instanceof Deque ? v.$at(i) : v[i]) : null;
    },
    $some: some,
    $unsome: unsome,
    // `opt.unwrap_or(d)` of an `Option<Option<T>>`.
    // `o.unwrap_or(d)` with a default that does something: `d` was evaluated already, as in Rust.
    $or(x, d) {
      return x ?? d;
    },
    $unwrapOr(x, d) {
      return x == null ? d : unsome(x);
    },
    $eq: eq,
    HashSet,
    Deque,
    Ptr,
    $dangling: DANGLING,
    ObjPtr,
    HashMap,
    BTreeSet,
    BTreeMap,
    IndexSet,
    IndexMap,
    Reverse,
    $heapPush(a, x) {
      a.push(x);
      siftUp(a, 0, a.length - 1);
    },
    $heapPop(a) {
      if (a.length === 0) return null;
      let item = a.pop();
      if (a.length > 0) {
        [item, a[0]] = [a[0], item];
        siftDownToBottom(a, 0);
      }
      return item;
    },
    $heapFrom(a) {
      heapRebuild(a);
      return a;
    },
    $heapExtend(a, items) {
      const start = a.length;
      for (const x of items) a.push(x);
      heapRebuildTail(a, start);
    },
    $heapAppend(a, other) {
      // std moves the smaller heap into the larger one.
      if (a.length < other.length) {
        const mine = a.splice(0);
        a.push(...other.splice(0));
        other.push(...mine);
      }
      const start = a.length;
      a.push(...other.splice(0));
      heapRebuildTail(a, start);
    },
    $heapSorted(a) {
      return a.slice().sort(cmp);
    },
    // `(lo..hi).contains(&x)`; a missing bound is `null`. Compares with Rust's `Ord`.
    $inRange(x, lo, hi, inclusive) {
      if (lo != null && cmp(x, lo) < 0) return false;
      if (hi == null) return true;
      const c = cmp(x, hi);
      return inclusive ? c <= 0 : c < 0;
    },
    // Bitwise operators on 64-bit integers (`u64`, `i64`, `usize`, `isize`). JS's operators are
    // 32-bit, so values outside that range go through BigInt; results wrap to 64 bits and are
    // exact up to 2^53, like every 64-bit value here.
    $bit64(a, b, op, signed) {
      if (a >= 0 && b >= 0 && a <= 0x7fffffff && b <= 0x7fffffff) {
        return op === "&" ? a & b : op === "|" ? a | b : a ^ b;
      }
      const x = BigInt(a);
      const y = BigInt(b);
      const r = op === "&" ? x & y : op === "|" ? x | y : x ^ y;
      return Number(signed ? BigInt.asIntN(64, r) : BigInt.asUintN(64, r));
    },
    // `<<` masks the shift amount to 6 bits, as Rust does in release builds.
    $shl64(a, n, signed) {
      // (A product by a power of two is exact while it stays within ±2^53, where it can't wrap.)
      const p = a * 2 ** (n & 63);
      if (Number.isSafeInteger(p)) return p;
      const r = BigInt(a) << BigInt(n & 63);
      return Number(signed ? BigInt.asIntN(64, r) : BigInt.asUintN(64, r));
    },
    $shr64(a, n) {
      if (a >= 0 && a <= 0x7fffffff) return (n & 63) > 31 ? 0 : a >> (n & 63);
      // (A quotient by a power of two is exact; `floor` is the arithmetic shift of a negative.)
      return Math.floor(a / 2 ** (n & 63));
    },
    $not64(a, signed) {
      return signed ? -a - 1 : Number(BigInt.asUintN(64, ~BigInt(a)));
    },
    // A value of a type with `impl Iterator`, as a runtime iterator (for `take`, `map`, ..).
    $iterOf(o) {
      const it = new Iter(o[Symbol.iterator]());
      it.src = o;
      return it;
    },
    // ---- std gaps (`typeck_gaps` / `codegen_gaps`)
    // `x.fmt(f)` / `fmt::Display::fmt(&x, f)`: `x` with `f`'s spec (`base` renders it plainly).
    $fmtDelegate(f, x, base, kind, debug) {
      if (x !== null && typeof x === "object") {
        if (!debug && typeof x.fmt === "function") return x.fmt(f);
        if (debug && typeof x.fmt$dbg === "function") return x.fmt$dbg(f);
      }
      // (A generic value: its kind by what it is now; a whole float counts as an integer.)
      if (kind === "other") {
        if (typeof x === "bigint" || (typeof x === "number" && Number.isInteger(x))) kind = "int";
        else if (typeof x === "number") kind = "float";
        else if (typeof x === "string") kind = "str";
      }
      const o = f.o;
      let s;
      if (o != null && o.p != null && kind === "float") s = rt.$fixed(x, o.p);
      else if (o != null && o.p != null && kind === "str" && !debug) s = rt.$truncChars(x, o.p);
      else s = base(x);
      if (o != null) {
        const numeric = kind === "float" || kind === "int";
        if (debug && o.alt) s = rt.$pretty(s);
        if (o.plus && numeric) s = rt.$plus(s);
        if (o.w != null) s = rt.$pad(s, o.w, o.align, o.fill, o.zero, numeric);
      }
      return rt.$write(f, s, false);
    },
    $okOf(x) {
      return new Res(0, x);
    },
    // `s.get(r)` with a range value `r` (or an `I: SliceIndex<str>`): as `$strGet`.
    $strGetBy(s, r) {
      if (!(r instanceof Iter && r.it instanceof RangeIt)) return null;
      try {
        return rt.$sliceBy("$strSlice", s, r, "");
      } catch {
        return null;
      }
    },
    // `s.get(lo..hi)`: `None` out of bounds or off a char boundary.
    $strGet(s, lo, hi, inclusive) {
      try {
        return rt.$strSlice(s, lo, hi, inclusive, "");
      } catch {
        return null;
      }
    },
    // Capacities, as std's `RawVec` sets them. `cap` was set by `with_capacity` / `reserve` /
    // `shrink_to` (0: never); pushes since then that passed it doubled it, as std's do.
    $capGrow(len, cap) {
      if (cap >= len) return cap;
      if (cap === 0) return len;
      while (cap < len) cap *= 2;
      return cap;
    },
    // `reserve(n)` (`exact`: `reserve_exact`): at least double, and at least `min` (std's
    // smallest non-zero capacity: 8 for bytes, else 4).
    $capReserve(len, cap, n, exact, min) {
      cap = rt.$capGrow(len, cap);
      const need = len + n;
      if (need <= cap) return cap;
      return exact ? need : Math.max(need, cap * 2, min);
    },
    // `shrink_to(n)` / `shrink_to_fit()` (`n` = 0).
    $capShrink(len, cap, n) {
      cap = rt.$capGrow(len, cap);
      return cap <= n ? cap : Math.max(len, n);
    },
    // `Vec::with_capacity(n)`.
    $withCap(n) {
      const v = [];
      if (n > 0) vecCaps.set(v, n);
      return v;
    },
    $capacity(v) {
      const c = vecCaps.get(v);
      if (c === undefined) return v.length;
      const g = rt.$capGrow(v.length, c);
      if (g !== c) vecCaps.set(v, g);
      return g;
    },
    $reserve(v, n, exact, min) {
      const c = rt.$capReserve(v.length, vecCaps.get(v) ?? v.length, n, exact, min);
      if (c > 0) vecCaps.set(v, c);
    },
    $shrinkTo(v, n) {
      const c = rt.$capShrink(v.length, vecCaps.get(v) ?? v.length, n);
      if (c > 0) vecCaps.set(v, c);
      else vecCaps.delete(v);
    },
    $resize(v, n, x) {
      if (n < v.length) v.length = n;
      while (v.length < n) v.push(clone(x));
    },
    $resizeWith(v, n, f) {
      if (n < v.length) v.length = n;
      while (v.length < n) v.push(f());
    },
    // `chunks_mut(n)` / `chunks_exact_mut(n)` / `rchunks_mut(n)`: views, so writes reach `v`.
    $chunksMut(v, n, exact, rev, location) {
      if (n === 0) throw new CarciniPanic("chunk size must be non-zero", location);
      v = arr(v);
      const out = [];
      if (rev) {
        for (let hi = v.length; hi > 0; hi -= n) out.push(rt.$sliceMut(v, Math.max(0, hi - n), hi, false, location));
      } else {
        for (let lo = 0; lo < v.length; lo += n) {
          if (exact && lo + n > v.length) break;
          out.push(rt.$sliceMut(v, lo, Math.min(v.length, lo + n), false, location));
        }
      }
      const it = out[Symbol.iterator]();
      // (`chunks_exact_mut(n).into_remainder()`: a view of what's past the last whole chunk.)
      if (exact) it.remainder = () => rt.$sliceMut(v, v.length - (v.length % n), v.length, false, location);
      return new Iter(it);
    },
    $copyWithin(v, lo, hi, inclusive, dest, location) {
      v = arr(v);
      const part = rt.$slice(v, lo, hi, inclusive, location);
      if (dest + part.length > v.length) throw new CarciniPanic("dest is out of bounds", location);
      for (let i = 0; i < part.length; i++) v[dest + i] = part[i];
    },
    // `retain_mut(f)`: `f` gets a cell holding each item.
    $retainMut(v, f) {
      const a = arr(v);
      let j = 0;
      for (let i = 0; i < a.length; i++) {
        const cell = [a[i]];
        if (f(cell)) a[j++] = cell[0];
      }
      a.length = j;
      if (a !== v) v.$sync();
    },
    $splice(v, lo, hi, inclusive, src, location) {
      const out = rt.$slice(v, lo, hi, inclusive, location);
      v.splice(lo, out.length, ...Array.from(items(src)));
      return new Iter(out[Symbol.iterator]());
    },
    // `[1, 2].strip_prefix(&[1])` (`suffix`: `strip_suffix`).
    $vecStrip(v, p, suffix) {
      v = arr(v);
      if (p.length > v.length) return null;
      const at = suffix ? v.length - p.length : 0;
      for (let i = 0; i < p.length; i++) if (!eq(v[at + i], p[i])) return null;
      return suffix ? v.slice(0, at) : v.slice(p.length);
    },
    // `v.split_at_checked(mid)` (`mut`: views, so writes through either half reach `v`).
    $splitAtChecked(v, mid, mut, location) {
      if (mid > v.length) return null;
      if (mut) return [rt.$sliceMut(v, 0, mid, false, location), rt.$sliceMut(v, mid, null, false, location)];
      v = arr(v);
      return [v.slice(0, mid), v.slice(mid)];
    },
    // `v.split_first_mut()` / `split_last_mut()` of JS objects: the element and a view of the rest.
    $splitEndMut(v, last, location) {
      const n = v.length;
      if (n === 0) return null;
      return last
        ? [arr(v)[n - 1], rt.$sliceMut(v, 0, n - 1, false, location)]
        : [arr(v)[0], rt.$sliceMut(v, 1, null, false, location)];
    },
    // `v.partition_point(pred)`: the first index where `pred` is false (std's binary search).
    $partitionPoint(v, pred) {
      return rt.$binarySearchBy(v, (x) => (pred(x) ? -1 : 1))[0];
    },
    $sliceIsSortedBy(v, le) {
      v = arr(v);
      for (let i = 1; i < v.length; i++) if (!le(v[i - 1], v[i])) return false;
      return true;
    },
    $sliceIsSortedByKey(v, f) {
      v = arr(v);
      let prev;
      for (let i = 0; i < v.length; i++) {
        const k = f(v[i]);
        if (i > 0 && cmp(prev, k) > 0) return false;
        prev = k;
      }
      return true;
    },
    // `v.dedup_by(|a, b| ..)`: `a` is the later element, `b` the last one kept.
    $dedupBy(v, same) {
      const a = arr(v);
      if (a.length === 0) return;
      let j = 1;
      for (let i = 1; i < a.length; i++) if (!same(a[i], a[j - 1])) a[j++] = a[i];
      a.length = j;
      if (a !== v) v.$sync();
    },
    // `v.split(pred)` (`mode` 0), `split_inclusive` (1), `rsplit` (2): the runs between matches.
    $sliceSplit(v, pred, mode) {
      v = arr(v);
      const out = [];
      let lo = 0;
      for (let i = 0; i < v.length; i++) {
        if (!pred(v[i])) continue;
        out.push(v.slice(lo, mode === 1 ? i + 1 : i));
        lo = i + 1;
      }
      if (mode !== 1 || lo < v.length) out.push(v.slice(lo));
      if (mode === 2) out.reverse();
      return new Iter(out[Symbol.iterator]());
    },
    // `v.chunk_by(|a, b| ..)`: the runs whose neighbours `same` joins.
    $chunkBy(v, same) {
      v = arr(v);
      const out = [];
      let lo = 0;
      for (let i = 1; i <= v.length; i++) {
        if (i < v.length && same(v[i - 1], v[i])) continue;
        out.push(v.slice(lo, i));
        lo = i;
      }
      return new Iter(out[Symbol.iterator]());
    },
    // `v.rchunks(n)` / `rchunks_exact(n)` (with `.remainder()`: what's before the last whole one).
    $rchunks(v, n, exact, location) {
      if (n === 0) throw new CarciniPanic("chunk size must be non-zero", location);
      v = arr(v);
      const out = [];
      for (let hi = v.length; hi > 0; hi -= n) {
        if (hi < n) {
          if (!exact) out.push(v.slice(0, hi));
          break;
        }
        out.push(v.slice(hi - n, hi));
      }
      const it = out[Symbol.iterator]();
      if (exact) it.remainder = () => v.slice(0, v.length % n);
      return new Iter(it);
    },
    // `v.splitn(n, pred)` / `rsplitn` (`rev`): at most `n` runs, the last one the rest.
    $sliceSplitN(v, n, pred, rev) {
      v = arr(v);
      const out = [];
      if (n === 0) return new Iter(out[Symbol.iterator]());
      if (rev) {
        let hi = v.length;
        for (let i = v.length - 1; i >= 0 && out.length < n - 1; i--) {
          if (!pred(v[i])) continue;
          out.push(v.slice(i + 1, hi));
          hi = i;
        }
        out.push(v.slice(0, hi));
      } else {
        let lo = 0;
        for (let i = 0; i < v.length && out.length < n - 1; i++) {
          if (!pred(v[i])) continue;
          out.push(v.slice(lo, i));
          lo = i + 1;
        }
        out.push(v.slice(lo));
      }
      return new Iter(out[Symbol.iterator]());
    },
    // `v.select_nth_unstable(i)` (`mode` 0), `_by(i, cmp)` (1), `_by_key(i, key)` (2): std's
    // `partition_at_index` (core/src/slice/sort/select.rs), so the elements are left in the
    // order rustc leaves them, and views of the two sides and `v[i]`.
    $selectNth(v, i, f, mode, location) {
      const n = v.length;
      if (i >= n) throw new CarciniPanic(`partition_at_index index ${i} greater than length of slice ${n}`, "<std>");
      const a = arr(v);
      const less =
        mode === 0 ? (x, y) => cmp(x, y) < 0 : mode === 1 ? (x, y) => f(x, y) < 0 : (x, y) => cmp(f(x), f(y)) < 0;
      selectNthImpl(a, i, less);
      if (a !== v) v.$sync();
      return [rt.$sliceMut(v, 0, i, false, location), a[i], rt.$sliceMut(v, i + 1, null, false, location)];
    },
    // `v.split_first_chunk::<n>()` / `split_last_chunk` (`mut`: views, so writes reach `v`).
    $splitChunk(v, n, last, mut, location) {
      if (n > v.length) return null;
      const at = last ? v.length - n : n;
      const part = (lo, hi) => (mut ? rt.$sliceMut(v, lo, hi, false, location) : arr(v).slice(lo, hi ?? undefined));
      return [part(0, at), part(at, null)];
    },
    // `v.as_chunks::<n>()`: the whole chunks and the rest (`rev`, `as_rchunks`: the rest first).
    $asChunks(v, n, rev, mut, location) {
      const len = v.length;
      const k = Math.floor(len / n);
      const r = len % n;
      const part = (lo, hi) => (mut ? rt.$sliceMut(v, lo, hi, false, location) : arr(v).slice(lo, hi));
      const off = rev ? r : 0;
      const chunks = [];
      for (let j = 0; j < k; j++) chunks.push(part(off + j * n, off + (j + 1) * n));
      return rev ? [part(0, r), chunks] : [chunks, part(k * n, len)];
    },
    // `v.get_disjoint_mut([i, j])`: the elements (JS objects, so writes stick), checked as std
    // checks them.
    $getDisjointMut(v, idx, slots) {
      if (slots) {
        const r = rt.$getDisjointMut(v, idx, false);
        return r.$tag === 0 ? rt.Ok(idx.map((i) => rt.$vecSlot(v, i))) : r;
      }
      v = arr(v);
      for (let a = 0; a < idx.length; a++) {
        if (idx[a] >= v.length) return rt.Err(new ParseError("GetDisjointMutError", "IndexOutOfBounds"));
        for (let b = 0; b < a; b++) {
          if (idx[a] === idx[b]) return rt.Err(new ParseError("GetDisjointMutError", "OverlappingIndices"));
        }
      }
      return rt.Ok(idx.map((i) => v[i]));
    },
    // `v.extract_if(lo..hi, pred)`: removes and yields the matches as it's iterated (what's
    // left unvisited stays, as when std's iterator is dropped early).
    $extractIf(v, lo, hi, inclusive, pred, location) {
      const n = v.length;
      let end = hi === null ? n : inclusive ? hi + 1 : hi;
      if (lo > end) throw new CarciniPanic(`slice index starts at ${lo} but ends at ${end}`, location);
      if (end > n) throw new CarciniPanic(`range end index ${end} out of range for slice of length ${n}`, location);
      function* gen() {
        let i = lo;
        while (i < end) {
          if (pred(v[i])) {
            const [x] = v.splice(i, 1);
            end--;
            yield x;
          } else i++;
        }
      }
      return new Iter(gen());
    },
    // `v.first_chunk::<n>()` / `last_chunk` (`mut`: a view, so writes reach `v`).
    $firstChunk(v, n, last, mut, location) {
      if (n > v.length) return null;
      const lo = last ? v.length - n : 0;
      return mut ? rt.$sliceMut(v, lo, lo + n, false, location) : arr(v).slice(lo, lo + n);
    },
    // `s.is_ascii()` on a string or a byte slice.
    $isAscii(v) {
      if (typeof v === "string") return /^[\0-\x7f]*$/.test(v);
      for (let i = 0; i < v.length; i++) if (v[i] > 127) return false;
      return true;
    },
    // `bytes.to_ascii_uppercase()` (a new Vec) / `bytes.make_ascii_uppercase()` (in place).
    $bytesAsciiCase(v, upper, inPlace) {
      const out = inPlace ? v : new Array(v.length);
      for (let i = 0; i < v.length; i++) {
        const x = v[i];
        out[i] = upper ? (x >= 97 && x <= 122 ? x - 32 : x) : x >= 65 && x <= 90 ? x + 32 : x;
      }
      return inPlace ? undefined : out;
    },
    $bytesEqIgnoreCase(a, b) {
      if (a.length !== b.length) return false;
      const low = (x) => (x >= 65 && x <= 90 ? x + 32 : x);
      for (let i = 0; i < a.length; i++) if (low(a[i]) !== low(b[i])) return false;
      return true;
    },
    // `c.encode_utf8(&mut buf)`: the bytes go to the front of `buf`; the char as a `&str`.
    $encodeUtf8(c, buf) {
      const bytes = new TextEncoder().encode(c);
      if (bytes.length > buf.length) {
        throw new CarciniPanic(`encode_utf8: need ${bytes.length} bytes to encode U+${c.codePointAt(0).toString(16).toUpperCase()}, but the buffer has ${buf.length}`, "<std>");
      }
      for (let i = 0; i < bytes.length; i++) buf[i] = bytes[i];
      return c;
    },
    // `c.escape_debug()` / `escape_default()` / `escape_unicode()`.
    $escapeChar(c, how) {
      const cp = c.codePointAt(0);
      const uni = "\\u{" + cp.toString(16) + "}";
      if (how === "unicode") return uni;
      switch (c) {
        case "\t": return "\\t";
        case "\r": return "\\r";
        case "\n": return "\\n";
        case "\\": return "\\\\";
        case "'": return "\\'";
        case '"': return '\\"';
      }
      if (how === "default") return cp >= 0x20 && cp <= 0x7e ? c : uni;
      if (c === "\0") return "\\0";
      // (Rust's: grapheme extenders (combining marks), and what isn't printable: control,
      // format, private-use, unassigned and separator characters but the space.)
      return /^(?:\p{Grapheme_Extend}|[\p{C}\p{Z}])$/u.test(c) && c !== " " ? uni : c;
    },
    // `x.to_le_bytes()` / `to_be_bytes()`: the two's complement bytes of a `bits`-wide integer.
    // `x.rotate_left(n)` / `rotate_right(n)`: the bits of `x` at the type's width, rotated.
    $rotateBits(x, left, bits, signed, n) {
      const B = BigInt(bits);
      const v = BigInt.asUintN(bits, BigInt(x));
      const s = BigInt(n) % B;
      const k = left ? s : (B - s) % B;
      const r = BigInt.asUintN(bits, (v << k) | (v >> (B - k)));
      return Number(signed ? BigInt.asIntN(bits, r) : r);
    },
    // `x.swap_bytes()` / `to_be()` / `from_be()`: the bytes in the other order.
    $swapBytes(x, bits, signed) {
      let v = BigInt.asUintN(bits, BigInt(x));
      let r = 0n;
      for (let i = 0; i < bits / 8; i++) {
        r = (r << 8n) | (v & 0xffn);
        v >>= 8n;
      }
      return Number(signed ? BigInt.asIntN(bits, r) : r);
    },
    $reverseBits(x, bits, signed) {
      let v = BigInt.asUintN(bits, BigInt(x));
      let r = 0n;
      for (let i = 0; i < bits; i++) {
        r = (r << 1n) | (v & 1n);
        v >>= 1n;
      }
      return Number(signed ? BigInt.asIntN(bits, r) : r);
    },
    // `wrapping_shl` / `checked_shr` / `overflowing_shl`: a shift by `n` taken modulo the width;
    // `checked_*` is `None` and `overflowing_*` reports when `n` is the width or more.
    $intShift(x, name, bits, signed, n) {
      const over = n >= bits;
      const [kind, op] = name.split("_");
      if (kind === "checked" && over) return null;
      const s = BigInt(n % bits);
      const v = BigInt(x);
      let r = op === "shl" ? v << s : (signed ? v : BigInt.asUintN(bits, v)) >> s;
      r = signed ? BigInt.asIntN(bits, r) : BigInt.asUintN(bits, r);
      return kind === "overflowing" ? [Number(r), over] : Number(r);
    },
    $checkedEuclid(x, op, y) {
      if (y === 0) return null;
      return op === "div" ? rt.$divEuclid(x, y) : rt.$remEuclid(x, y);
    },
    // `x.overflowing_add(y)` and the like: `[wrapped, overflowed]`.
    $overflowing(x, op, bits, signed, y) {
      const a = BigInt(x);
      const b = op === "neg" || op === "abs" ? 0n : BigInt(y);
      const wrap = (v) => (signed ? BigInt.asIntN(bits, v) : BigInt.asUintN(bits, v));
      let r;
      switch (op) {
        case "add": r = a + b; break;
        case "sub": r = a - b; break;
        case "mul": r = a * b; break;
        case "div":
          if (b === 0n) throw new CarciniPanic("attempt to divide by zero", "<std>");
          r = a / b;
          break;
        case "rem":
          if (b === 0n) throw new CarciniPanic("attempt to calculate the remainder with a divisor of zero", "<std>");
          r = a % b;
          break;
        case "pow": {
          // (Exponent by exponent, so a huge `y` can't build a huge BigInt.)
          let acc = 1n;
          let base = a;
          let over = false;
          for (let e = b; e > 0n; e >>= 1n) {
            if (e & 1n) {
              acc *= base;
              if (wrap(acc) !== acc) over = true;
              acc = wrap(acc);
            }
            if (e > 1n) {
              base *= base;
              if (wrap(base) !== base) over = true;
              base = wrap(base);
            }
          }
          return [Number(acc), over];
        }
        case "neg": r = -a; break;
        default: r = a < 0n ? -a : a;
      }
      const w = wrap(r);
      return [Number(w), w !== r];
    },
    $divCeil(x, y) {
      if (y === 0) throw new CarciniPanic("attempt to divide by zero", "<std>");
      const r = x % y;
      const q = (x - r) / y;
      return r !== 0 && r > 0 === y > 0 ? q + 1 : q;
    },
    $nextMultipleOf(x, checked, y) {
      if (y === 0) {
        if (checked) return null;
        throw new CarciniPanic("attempt to calculate the remainder with a divisor of zero", "<std>");
      }
      const r = x % y;
      return r === 0 ? x : x + (y - r);
    },
    $u8EqIgnoreCase(a, b) {
      const lower = (c) => (c >= 65 && c <= 90 ? c + 32 : c);
      return lower(a) === lower(b);
    },
    $floatToBytes(x, f32, little) {
      const dv = new DataView(new ArrayBuffer(f32 ? 4 : 8));
      if (f32) dv.setFloat32(0, x, little);
      else dv.setFloat64(0, x, little);
      return Array.from(new Uint8Array(dv.buffer));
    },
    $floatFromBytes(bytes, f32, little) {
      const dv = new DataView(Uint8Array.from(bytes).buffer);
      return f32 ? dv.getFloat32(0, little) : dv.getFloat64(0, little);
    },
    $toBytes(x, bits, little) {
      let v = BigInt.asUintN(bits, BigInt(x));
      const out = [];
      for (let i = 0; i < bits / 8; i++) {
        out.push(Number(v & 0xffn));
        v >>= 8n;
      }
      return little ? out : out.reverse();
    },
    $fromBytes(bytes, bits, little, signed, big) {
      const bs = little ? bytes.slice().reverse() : bytes;
      let v = 0n;
      for (const b of bs) v = (v << 8n) | BigInt(b);
      if (signed) v = BigInt.asIntN(bits, v);
      return big ? v : Number(v);
    },
    $uabs(x) {
      return x < 0 ? -x : x;
    },
    // `x.next_power_of_two()` (`checked`: `None` past the type's range).
    $nextPow2(x, bits, checked) {
      const big = typeof x === "bigint";
      let p = big ? 1n : 1;
      while (p < x) p *= big ? 2n : 2;
      if (checked) return BigInt(p) >= 1n << BigInt(bits) ? null : p;
      return p;
    },
    // `fn main() -> Result<..>` returned `Err(e)`: fail with rustc's `Error: {e:?}`.
    $mainResult(r, fmt) {
      if (r != null && r.$tag === 1) throw new CarciniError(`Error: ${fmt(r[0])}`);
    },
    // User trait impls for built-in types (`impl Money for f64`), by JS kind, for calls through
    // a type parameter or `dyn Trait` (`$dcall`). Each compiled script has its own registry
    // (`$newRegs`), so one script's impls never answer another's calls.
    $dynNum(v, k) {
      return new DynNum(v, k);
    },
    $dynRef(c, k) {
      return new DynRef(c, k);
    },
    $newRegs() {
      return { kinds: {}, blankets: [] };
    },
    // (`arity`: a tuple's impl, for arrays of that length only.)
    $extReg(regs, kind, cls, integral, arity) {
      (regs.kinds[kind] ??= []).push({ cls, integral, arity });
    },
    // Blanket impls (`impl<T: Display> Shout for T`): tried for any value, last.
    $blanketReg(regs, cls) {
      regs.blankets.push(cls);
    },
    // A type's class `d` passed for a type parameter (`T::make()`), with the associated
    // functions of the blanket impls it lacks (`impl<T: Default> Make for T`), each called with
    // the class as `this`.
    $bdict(regs, d) {
      let w = null;
      for (const cls of regs.blankets) {
        for (const k of Object.getOwnPropertyNames(cls)) {
          if (k === "length" || k === "name" || k === "prototype" || typeof cls[k] !== "function" || k in d) continue;
          w ??= Object.create(d);
          w[k] = (...a) => cls[k].call(w, ...a);
        }
      }
      return w ?? d;
    },
    // A file's impls of a `mod` file's traits also join that module's registry (`m.$extRegs`),
    // so the module's generic functions find them. Modules are shared between scripts: the
    // newest script's class goes first, and replaces an older run's class of the same name and
    // methods.
    $extRegIn(m, kind, cls, integral, arity) {
      const regs = m?.$extRegs;
      if (!regs) return;
      const list = (regs.kinds[kind] ??= []);
      const sig = (c) => `${c.name}:${Object.getOwnPropertyNames(c.prototype).sort().join(",")}`;
      const i = list.findIndex((r) => r.cls !== cls && sig(r.cls) === sig(cls) && r.from === "mod");
      if (i >= 0) list.splice(i, 1);
      if (!list.some((r) => r.cls === cls)) list.unshift({ cls, integral, arity, from: "mod" });
    },
    $blanketRegIn(m, cls) {
      const regs = m?.$extRegs;
      if (!regs) return;
      const sig = (c) => `${c.name}:${Object.getOwnPropertyNames(c.prototype).sort().join(",")}`;
      regs.blankets = regs.blankets.filter((c) => c === cls || sig(c) !== sig(cls) || !c.$fromMod);
      cls.$fromMod = true;
      if (!regs.blankets.includes(cls)) regs.blankets.unshift(cls);
    },
    // `w.put(..)` for a `w: &mut W` (its cell `c`): an impl's `&mut self` method on a string or
    // number (listed in its class's `$mut`) gets the cell as `this`, others the value.
    $dcallMut(regs, c, name, ...args) {
      const known = rt.$blanketCls;
      rt.$blanketCls = undefined;
      const x = c[0];
      if (x instanceof DynRef && !x.k) return rt.$dcallMut(regs, x.c, name, ...args);
      // (Through a cell over its value, written back.)
      if (x instanceof DynNum) {
        const cell = [x.v];
        const r = rt.$dcallMutT(regs, { kind: x.k, own: x.k === "$own" }, cell, name, ...args);
        x.v = cell[0];
        return r;
      }
      if (x !== null && typeof x === "object" && !Array.isArray(x) && typeof x[name] === "function") {
        return x.constructor.$mut?.has(name) ? x[name].call(c, ...args) : x[name](...args);
      }
      const kind = x instanceof Deque && regs.kinds.deque ? "deque" : Array.isArray(x) || x instanceof Deque ? "array" : x instanceof RefCell ? "refcell" : x instanceof Iter ? "iter" : typeof x;
      for (const r of regs.kinds[kind] ?? []) {
        if (typeof r.cls.prototype[name] !== "function") continue;
        if (r.arity !== undefined && !(Array.isArray(x) && x.length === r.arity)) continue;
        if (kind === "number" && r.integral !== Number.isInteger(x) && (regs.kinds[kind] ?? []).some((o) => o !== r && o.integral === Number.isInteger(x) && typeof o.cls.prototype[name] === "function")) continue;
        return r.cls.prototype[name].call(r.cls.$mut?.has(name) ? c : x, ...args);
      }
      for (const r of regs.kinds.option ?? []) {
        if (typeof r.cls.prototype[name] === "function") {
          return r.cls.prototype[name].call(r.cls.$mut?.has(name) ? c : x, ...args);
        }
      }
      // (A blanket impl's method that assigns `*self` takes the cell too.)
      for (const cls of regs.blankets) {
        if (typeof cls.prototype[name] === "function") {
          return rt.$blanketCall(regs, cls, name, cls.$mut?.has(name) ? c : x, x, args, known);
        }
      }
      rt.$blanketCls = known;
      return rt.$dcall(regs, x, name, ...args);
    },
    $dcall(regs, x, name, ...args) {
      const known = rt.$blanketCls;
      rt.$blanketCls = undefined;
      if (x instanceof DynRef && !x.k) return rt.$dcall(regs, x.c[0], name, ...args);
      if (x instanceof DynNum) return rt.$dcallT(regs, { kind: x.k, own: x.k === "$own" }, x.v, name, ...args);
      // (A range value is an `Iter` over a `RangeIt`: your `Range` impls before its own methods.)
      if (x instanceof Iter && x.it instanceof RangeIt) {
        for (const r of regs.kinds[x.it.kind] ?? []) {
          if (typeof r.cls.prototype[name] === "function") return r.cls.prototype[name].call(x, ...args);
        }
      }
      if (x !== null && typeof x === "object" && !Array.isArray(x) && typeof x[name] === "function") {
        return x.constructor.$mut?.has(name) ? x[name].call(c, ...args) : x[name](...args);
      }
      // (A `VecDeque` is a `Deque`: its own impls', else a `Vec`'s.)
      const kind = x instanceof Deque && regs.kinds.deque
        ? "deque"
        : Array.isArray(x) || x instanceof Deque
        ? "array"
        : x instanceof BTreeMap
          ? "btreemap"
          : x instanceof BTreeSet
            ? "btreeset"
            : x instanceof HashMap
              ? "map"
              : x instanceof HashSet
                ? "set"
                : x instanceof Res
                  ? "result"
                  : x instanceof RefCell
                    ? "refcell"
                    : x instanceof Iter
                      ? "iter"
                      : typeof x;
      let pick = null;
      for (const r of regs.kinds[kind] ?? []) {
        if (typeof r.cls.prototype[name] !== "function") continue;
        // (A tuple's impl: arrays of its length only.)
        if (r.arity !== undefined && !(Array.isArray(x) && x.length === r.arity)) continue;
        pick ??= r;
        // A number goes to an integer type's impl when it's whole, else to a float type's.
        if (kind === "number" && r.integral === Number.isInteger(x)) {
          pick = r;
          break;
        }
      }
      if (pick) return pick.cls.prototype[pick.cls.$alts ? rt.$tupAlt(pick.cls, name, x, null) : name].call(x, ...args);
      // An `Option` is `null` or its value: its impl serves what no other impl takes (`None`
      // always; `Some(x)` unless `x`'s own type has the method).
      for (const r of regs.kinds.option ?? []) {
        if (typeof r.cls.prototype[name] === "function") return r.cls.prototype[name].call(x, ...args);
      }
      for (const cls of regs.blankets) {
        if (typeof cls.prototype[name] === "function") return rt.$blanketCall(regs, cls, name, x, x, args, known);
      }
      return x.constructor.$mut?.has(name) ? x[name].call(c, ...args) : x[name](...args);
    },
    // The class of `T` a `$dcallT` / `$dcallMutT` knew when it fell through to `$dcall`, for a
    // blanket impl's method that takes it (taken by `$blanketCall`).
    $blanketCls: undefined,
    // A blanket impl's method (`impl<Z: Default> Zeroize for Z`) found by `$dcall`: one that uses
    // `Z::default()` takes the receiver's class (`$takeElem`), the caller's if it knew one, else
    // the value's own.
    $blanketCall(regs, cls, name, self, x, args, known) {
      const f = cls.prototype[name];
      return cls.$elem?.has(name) ? rt.$callElem(known ?? rt.$valClass(regs, x), f, self, ...args) : f.call(self, ...args);
    },
    // A value's class as a type parameter's (`$numT` for a number, with your impls for an
    // integer or float type: the first registered whose kind fits).
    $valClass(regs, x) {
      if (typeof x === "number") {
        const r = (regs.kinds.number ?? []).find((r) => r.integral === Number.isInteger(x));
        const kind = r?.cls.name.startsWith("$ext$") ? r.cls.name.slice(5) : Number.isInteger(x) ? "i32" : "f64";
        return rt.$numT(kind, r?.cls);
      }
      if (typeof x === "bigint") return rt.$prims.big;
      if (typeof x === "string") return rt.$prims.str;
      if (typeof x === "boolean") return rt.$prims.bool;
      if (x === null) return rt.$prims.option;
      if (Array.isArray(x)) return rt.$prims.vec;
      if (typeof x === "object" && x.constructor !== Object) return x.constructor;
      return undefined;
    },
    // `i128` / `u128` are BigInts, wrapped to their width like Rust's release builds.
    $w128(x, signed, bits = 128) {
      return signed ? BigInt.asIntN(bits, x) : BigInt.asUintN(bits, x);
    },
    // (`MIN / -1` overflows, which panics in release builds too.)
    $div128(a, b, signed, bits = 128) {
      if (b === 0n) throw new CarciniPanic("attempt to divide by zero", "<std>");
      if (signed && b === -1n && a === -(1n << BigInt(bits - 1))) {
        throw new CarciniPanic("attempt to divide with overflow", "<std>");
      }
      return a / b;
    },
    $rem128(a, b, signed, bits = 128) {
      if (b === 0n) throw new CarciniPanic("attempt to calculate the remainder with a divisor of zero", "<std>");
      if (signed && b === -1n && a === -(1n << BigInt(bits - 1))) {
        throw new CarciniPanic("attempt to calculate the remainder with overflow", "<std>");
      }
      return a % b;
    },
    $abs128(x) {
      return x < 0n ? -x : x;
    },
    // The integer methods of the BigInt kinds, exact at `bits`: `checked_*` / `saturating_*` /
    // `wrapping_*` (add, sub, mul, div, rem, pow, neg, abs), `abs`, `pow`, `signum`, `min`,
    // `max`, `clamp`, `rem_euclid`, `div_euclid`, `abs_diff`, the bit counts, `isqrt`, `ilog*`.
    // Debug builds pass a location after the arguments of `abs` / `pow`, which then panic on
    // overflow.
    // `n.is_multiple_of(m)` (unsigned): `m == 0` only for `n == 0`.
    $splitFirst(v) {
      v = arr(v);
      return v.length === 0 ? null : [v[0], v.slice(1)];
    },
    $splitLast(v) {
      v = arr(v);
      return v.length === 0 ? null : [v[v.length - 1], v.slice(0, -1)];
    },
    // `serde_json::from_str::<T>()` in a function generic over `T: DeserializeOwned`: the
    // schema of what the caller passed for `T` (a class's own, or a number kind's).
    $schemaOf(d) {
      if (d == null) return { t: "any" };
      if (d.$jsonSchema) return d.$jsonSchema;
      if (rt.$p(d) === rt.$prims.str) return { t: "str" };
      if (rt.$p(d) === rt.$prims.bool) return { t: "bool" };
      if (rt.$p(d) === rt.$prims.char) return { t: "char" };
      if (d.kind !== undefined) {
        if (d.float) return { t: "float", f32: d.kind === "f32" };
        const bits = BigInt(d.bits);
        const min = d.signed ? -(1n << (bits - 1n)) : 0n;
        const max = d.signed ? (1n << (bits - 1n)) - 1n : (1n << bits) - 1n;
        return { t: d.big ? "big" : "int", name: d.kind, min: String(min), max: String(max) };
      }
      return { t: "any" };
    },
    // An `Option<()>` from a call: `undefined` there is `Some(())`.
    $someUnit(x) {
      return x === undefined ? true : x;
    },
    $isMultipleOf(n, m) {
      return m == 0 ? n == 0 : n % m == 0;
    },
    $big(name, x, bits, signed, ...args) {
      const B = BigInt(bits);
      const min = signed ? -(1n << (B - 1n)) : 0n;
      const max = signed ? (1n << (B - 1n)) - 1n : (1n << B) - 1n;
      const wrap = (v) => (signed ? BigInt.asIntN(bits, v) : BigInt.asUintN(bits, v));
      const arg = (i) => (typeof args[i] === "bigint" ? args[i] : BigInt(args[i] ?? 0));
      const panic = (msg, loc = "<std>") => {
        throw new CarciniPanic(msg, loc);
      };
      // `a ** e` exactly, or just past the range when it overflows (`e` can be huge).
      const powExact = (a, e) =>
        (a > 1n || a < -1n) && e > B ? (a < 0n && e & 1n ? min - 1n : max + 1n) : a ** e;
      const powWrap = (a, e) => {
        let r = 1n;
        let base = wrap(a);
        for (let n = e; n > 0n; n >>= 1n) {
          if (n & 1n) r = wrap(r * base);
          base = wrap(base * base);
        }
        return r;
      };
      const euclid = (nm, a, y) => {
        const r = a % y;
        const fix = r < 0n;
        if (nm === "rem_euclid") return fix ? r + (y < 0n ? -y : y) : r;
        const q = a / y;
        return fix ? (y > 0n ? q - 1n : q + 1n) : q;
      };
      const nextMultiple = (a, y) => {
        const r = a % y;
        return r === 0n ? a : a + (y - r);
      };
      const m = /^(checked|saturating|wrapping|overflowing)_(.*)$/.exec(name);
      if (m) {
        const [, kind, op] = m;
        const b = op === "neg" || op === "abs" ? 0n : arg(0);
        if (op === "shl" || op === "shr") {
          const over = b >= B;
          if (kind === "checked" && over) return null;
          const s = b % B;
          const r = op === "shl" ? wrap(x << s) : wrap((signed ? x : BigInt.asUintN(bits, x)) >> s);
          return kind === "overflowing" ? [r, over] : r;
        }
        if (op === "div_euclid" || op === "rem_euclid" || op === "next_multiple_of") {
          if (b === 0n) {
            if (kind === "checked") return null;
            panic(op === "div_euclid" ? "attempt to divide by zero" : "attempt to calculate the remainder with a divisor of zero");
          }
          const r = op === "next_multiple_of" ? nextMultiple(x, b) : euclid(op, x, b);
          const ok = r >= min && r <= max;
          return kind === "checked" ? (ok ? r : null) : wrap(r);
        }
        if ((op === "div" || op === "rem") && b === 0n) {
          if (kind === "checked") return null;
          panic(op === "div" ? "attempt to divide by zero" : "attempt to calculate the remainder with a divisor of zero");
        }
        if (op === "pow" && kind === "wrapping") return powWrap(x, b);
        if (op === "pow" && kind === "overflowing") {
          const r = powExact(x, b);
          return [powWrap(x, b), !(r >= min && r <= max)];
        }
        if (op === "rem" && signed && x === min && b === -1n) return kind === "checked" ? null : 0n;
        const r =
          op === "add" || op === "add_signed" ? x + b
          : op === "sub" || op === "sub_signed" ? x - b
          : op === "mul" ? x * b
          : op === "div" ? x / b
          : op === "rem" ? x % b
          : op === "pow" ? powExact(x, b)
          : op === "neg" ? -x
          : x < 0n ? -x : x;
        const ok = r >= min && r <= max;
        if (kind === "overflowing") return [wrap(r), !ok];
        if (kind === "checked") return ok ? r : null;
        if (kind === "saturating") return ok ? r : r < min ? min : max;
        return wrap(r);
      }
      const u = BigInt.asUintN(bits, x);
      switch (name) {
        case "abs":
          if (signed && x === min) {
            if (args.length) panic("attempt to negate with overflow", args[0]);
            return min;
          }
          return x < 0n ? -x : x;
        case "pow": {
          const e = arg(0);
          const r = powExact(x, e);
          if (r >= min && r <= max) return r;
          if (args.length > 1) panic("attempt to exponentiate with overflow", args[1]);
          return powWrap(x, e);
        }
        case "signum":
          return x > 0n ? 1n : x < 0n ? -1n : 0n;
        case "min":
          return arg(0) < x ? arg(0) : x;
        case "max":
          return arg(0) > x ? arg(0) : x;
        case "clamp":
          if (arg(0) > arg(1)) panic("assertion failed: min <= max");
          return x < arg(0) ? arg(0) : x > arg(1) ? arg(1) : x;
        case "rem_euclid":
        case "div_euclid": {
          const y = arg(0);
          if (y === 0n) {
            panic(name === "div_euclid" ? "attempt to divide by zero" : "attempt to calculate the remainder with a divisor of zero");
          }
          const r = x % y;
          const fix = r < 0n;
          if (name === "rem_euclid") return fix ? r + (y < 0n ? -y : y) : r;
          const q = x / y;
          return fix ? (y > 0n ? q - 1n : q + 1n) : q;
        }
        case "abs_diff":
          return x > arg(0) ? x - arg(0) : arg(0) - x;
        case "count_ones":
          return [...u.toString(2)].filter((c) => c === "1").length;
        case "count_zeros":
          return bits - [...u.toString(2)].filter((c) => c === "1").length;
        case "leading_zeros":
          return u === 0n ? bits : bits - u.toString(2).length;
        case "trailing_zeros": {
          if (u === 0n) return bits;
          const s = u.toString(2);
          return s.length - 1 - s.lastIndexOf("1");
        }
        case "is_power_of_two":
          return x > 0n && (x & (x - 1n)) === 0n;
        case "is_positive":
          return x > 0n;
        case "is_negative":
          return x < 0n;
        case "isqrt": {
          if (x < 0n) panic("argument of integer square root cannot be negative");
          if (x < 2n) return x;
          let r = BigInt(Math.floor(Math.sqrt(Number(x))));
          while (r * r > x) r--;
          while ((r + 1n) * (r + 1n) <= x) r++;
          return r;
        }
        case "ilog2":
        case "ilog10":
          if (x <= 0n) panic("argument of integer logarithm must be positive");
          return x.toString(name === "ilog2" ? 2 : 10).length - 1;
        case "rotate_left":
        case "rotate_right": {
          const s = arg(0) % B;
          const k = name === "rotate_left" ? s : (B - s) % B;
          return wrap((u << k) | (u >> (B - k)));
        }
        case "reverse_bits": {
          let v = u;
          let r = 0n;
          for (let i = 0; i < bits; i++) {
            r = (r << 1n) | (v & 1n);
            v >>= 1n;
          }
          return wrap(r);
        }
        case "swap_bytes":
        case "to_be":
        case "from_be": {
          let v = u;
          let r = 0n;
          for (let i = 0; i < bits / 8; i++) {
            r = (r << 8n) | (v & 0xffn);
            v >>= 8n;
          }
          return wrap(r);
        }
        case "to_le":
        case "from_le":
          return x;
        case "div_ceil": {
          const y = arg(0);
          if (y === 0n) panic("attempt to divide by zero");
          const r = x % y;
          const q = (x - r) / y;
          return r !== 0n && r > 0n === y > 0n ? q + 1n : q;
        }
        case "next_multiple_of": {
          const y = arg(0);
          if (y === 0n) panic("attempt to calculate the remainder with a divisor of zero");
          return nextMultiple(x, y);
        }
        case "cast_signed":
          return BigInt.asIntN(bits, x);
        case "cast_unsigned":
          return BigInt.asUintN(bits, x);
        case "to_string":
          return x.toString();
        default:
          panic(`\`${name}\` isn't supported on 64- and 128-bit integers yet`);
      }
    },
    // `x as i64` / `x as u128`: from a number or another BigInt. A float saturates and NaN is
    // 0, as Rust's `as` does.
    $to128(x, signed, bits = 128) {
      if (typeof x === "bigint") return signed ? BigInt.asIntN(bits, x) : BigInt.asUintN(bits, x);
      // An integer within ±2^53 (every number kind's value): in range, unless negative into an
      // unsigned kind, which wraps.
      if (Number.isSafeInteger(x)) {
        const b = BigInt(x);
        return signed || x >= 0 ? b : BigInt.asUintN(bits, b);
      }
      if (typeof x === "boolean") return x ? 1n : 0n;
      // (`'A' as u64`: the code point.)
      if (typeof x === "string") return BigInt(x.codePointAt(0));
      const min = signed ? -(1n << BigInt(bits - 1)) : 0n;
      const max = signed ? (1n << BigInt(bits - 1)) - 1n : (1n << BigInt(bits)) - 1n;
      if (Number.isNaN(x)) return 0n;
      if (x === Infinity) return max;
      if (x === -Infinity) return min;
      const b = BigInt(Math.trunc(x));
      if (Number.isInteger(x) && !Number.isSafeInteger(x)) {
        // A float past 2^53: saturate rather than wrap.
        return b < min ? min : b > max ? max : b;
      }
      if (b < min || b > max) {
        // An integer from a smaller kind can't be out of range; a float saturates.
        return Number.isInteger(x) && Number.isSafeInteger(x) && !(x % 1)
          ? signed
            ? BigInt.asIntN(bits, b)
            : BigInt.asUintN(bits, b)
          : b < min
            ? min
            : max;
      }
      return b;
    },
    // `x as u32` from an `i128`: wrapped to the target's bits, as a number.
    $from128(x, bits, signed) {
      return Number(signed ? BigInt.asIntN(bits, x) : BigInt.asUintN(bits, x));
    },
    $parseInt128(s, signed, bits = 128) {
      const err = (kind) => new Res(1, new ParseError("ParseIntError", kind));
      if (s === "") return err("Empty");
      if (!/^[+-]?[0-9]+$/.test(s) || s === "+" || s === "-") return err("InvalidDigit");
      if (!signed && s[0] === "-") return err("InvalidDigit");
      const v = BigInt(s);
      const B = BigInt(bits);
      const max = signed ? (1n << (B - 1n)) - 1n : (1n << B) - 1n;
      const min = signed ? -(1n << (B - 1n)) : 0n;
      if (v > max) return err("PosOverflow");
      if (v < min) return err("NegOverflow");
      return new Res(0, v);
    },
    // `v[a..b].sort()` and friends: the changed copy of the range, written back.
    $writeBack(v, lo, c) {
      for (let i = 0; i < c.length; i++) v[lo + i] = c[i];
    },
    // `q[i]` of a deque whose expression isn't safe to evaluate twice.
    $dqGet(d, i, location) {
      return d instanceof Deque ? d.b[d.$i(i, location)] : rt.$get(d, i, location);
    },
    // `sort()` comparators for integers that are JS numbers, and for strings / chars.
    $cmpNum: (a, b) => a - b,
    $cmpStr: (a, b) => (a < b ? -1 : a > b ? 1 : 0),
    $dqRemove(a, i) {
      return i < a.length ? some(a.splice(i, 1)[0]) : null;
    },
    // `VecDeque::insert`: std panics past the end, as `Vec::insert` does (its own message).
    $dqInsert(a, i, x) {
      if (i > a.length) throw new CarciniPanic("index out of bounds", "<std>");
      a.splice(i, 0, x);
    },
    $dqShift(a) {
      return a.length ? some(a.shift()) : null;
    },
    // `map.entry(k).or_insert(v)`: the `[k, v]` slot for `k`, inserting `v` (or `v()` when `lazy`)
    // if `k` is missing.
    // `modify` is an `and_modify` closure, run on an existing slot. A lazy default gets the key, for
    // `or_insert_with_key`.
    $slot(map, k, v, lazy, modify) {
      const kk = key(k);
      let slot = map.m.get(kk);
      if (!slot) {
        slot = [k, lazy ? v(k) : v];
        map.m.set(kk, slot);
        if (map.$added !== undefined) map.$added(slot);
      } else if (modify) {
        modify(slot);
      }
      return slot;
    },
    // A place handed out by `index_mut`, or a `&mut` to a field / element passed to a `&mut i32`
    // parameter: `[0]` reads and writes it (`[1]` too, as a slot does).
    $cell(get, set) {
      return {
        get 0() {
          return get();
        },
        set 0(v) {
          set(v);
        },
        get 1() {
          return get();
        },
        set 1(v) {
          set(v);
        },
      };
    },
    // `slice::from_mut(&mut x)` of a number, string or bool: a one-element slice whose item reads
    // and writes `x` (a local's cell is one already; a field's or element's slot gets a view).
    $slotSlice(s) {
      if (Array.isArray(s)) return s;
      const a = [undefined];
      Object.defineProperty(a, 0, {
        get: () => s[0],
        set: (v) => {
          s[0] = v;
        },
        enumerable: true,
      });
      return a;
    },
    // An item of `v.iter_mut().enumerate()` bound whole (`for e in ..`): `(i, &mut v[i])`, whose
    // `[1]` reads and writes the element.
    $enumPair(i, get, set) {
      const p = [i, undefined];
      Object.defineProperty(p, 1, { get, set, enumerable: true });
      return p;
    },
    // `m.lock()` (or `read` / `write` / `try_*`) of the lock prelude's `Mutex` / `RwLock`, not
    // unwrapped: an `Ok` whose `[0]` reads and writes the lock's value, so a guard bound by a
    // pattern (`if let Ok(mut g) = m.lock()`) writes through.
    $lockRes(l) {
      const r = new Res(0, undefined);
      Object.defineProperty(r, 0, {
        get: () => l.__c.v,
        set: (v) => {
          l.__c.v = v;
        },
        enumerable: true,
      });
      return r;
    },
    // A box (`[v]`: a local whose `&mut` is taken, a `&mut i32` parameter's cell) kept where a
    // slot is (`let r = &mut x;` of a `&mut i32`-typed `r`, `Some(&mut x)`, a `&mut i32` field):
    // `[1]` reads and writes it too.
    $cellSlot(c) {
      // (A pointer into a buffer reads `[1]` already, and must stay movable.)
      if (c instanceof Ptr) return c;
      return {
        // (The box itself, for `ptr::eq`.)
        $base: c.$base ?? c,
        get 0() {
          return c[0];
        },
        set 0(v) {
          c[0] = v;
        },
        get 1() {
          return c[0];
        },
        set 1(v) {
          c[0] = v;
        },
      };
    },
    // A slot (`[1]` is the value: a map entry, a `&mut i32` a function returned) passed to a
    // `&mut i32` parameter, which reads `[0]`.
    $slotCell(s) {
      return {
        get 0() {
          return s[1];
        },
        set 0(v) {
          s[1] = v;
        },
        get 1() {
          return s[1];
        },
        set 1(v) {
          s[1] = v;
        },
      };
    },
    // A call of a generic `-> Option<&mut T>` (`null` or a slot) whose `T` is a struct or
    // collection: `null` or the object.
    $unslot(s) {
      return s == null ? null : s[1];
    },
    // What such a function returns where it has no place to point at (`m.get_mut(k)` of a
    // map): a slot holding the value, or `null` for `None` (`$optValSlot`).
    $valSlot(v) {
      return {
        get 0() {
          return v;
        },
        set 0(x) {
          v = x;
        },
        get 1() {
          return v;
        },
        set 1(x) {
          v = x;
        },
      };
    },
    $optValSlot(v) {
      return v == null ? null : rt.$valSlot(v);
    },
    // `$readSlots` the other way: a Vec of plain values stored where slots are expected (a
    // `Vec<(u8, &'a mut i32)>` field given a parameter's Vec), each value in a cell of its own.
    // (Values that are slots already stay.)
    $valSlots(x, shape) {
      if (shape === 1) return x !== null && typeof x === "object" && 1 in x ? x : rt.$valSlot(x);
      if (Array.isArray(shape)) return x.map((f, i) => (shape[i] ? rt.$valSlots(f, shape[i]) : f));
      for (let i = 0; i < x.length; i++) x[i] = rt.$valSlots(x[i], shape.e);
      return x;
    },
    // The map entry prelude's `get_mut` / `insert` / `or_insert(_with)`: the slot for its key.
    $entrySlot(e, mode, v) {
      const map = e.__m();
      const k = e.__k();
      if (mode === "get") return map.m.get(key(k));
      if (mode === "lazyKey") return rt.$slot(map, k, () => v(k), true);
      return rt.$slot(map, k, v, mode === "lazy");
    },
    // `map.get_mut(k)` of numbers, strings or bools: the `[k, v]` slot, or null.
    $slotOf(map, k) {
      return map.m.get(key(k)) ?? null;
    },
    // `v.get_mut(i)` / `first_mut` (0) / `last_mut` (-1) of numbers, strings or bools: a slot whose
    // `[1]` reads and writes the element, or null.
    // `let r = &mut v[i];` / `&mut s.count`: a slot over that element or field (`loc`: the
    // index is checked once, here, as Rust does when it makes the reference).
    $placeSlot(o, k, loc) {
      if (loc !== null && !(k >= 0 && k < o.length)) rt.$oob(o, k, loc);
      // (An element of a Vec or slice: a pointer into it, which `p.add(1)` can move.)
      if (Array.isArray(o) && typeof k === "number") return rt.$bufPtr(o, k, loc ?? "<unknown>");
      if (o instanceof Deque) {
        k = o.$p(k);
        o = o.b;
      }
      return {
        get 0() {
          return o[k];
        },
        set 0(v) {
          o[k] = v;
        },
        get 1() {
          return o[k];
        },
        set 1(v) {
          o[k] = v;
        },
      };
    },
    // `place.as_mut().unwrap()` of an `Option` of a number, string or bool in a field, an
    // element or a cell: null when it's `None`, else a slot whose `[1]` reads and writes it.
    $optSlot(o, k, loc) {
      if (loc !== null && !(k >= 0 && k < o.length)) rt.$oob(o, k, loc);
      if (o instanceof Deque) {
        k = o.$p(k);
        o = o.b;
      }
      if (o[k] == null) return null;
      return {
        get 0() {
          return o[k];
        },
        set 0(v) {
          o[k] = v;
        },
        get 1() {
          return o[k];
        },
        set 1(v) {
          o[k] = v;
        },
      };
    },
    // `rs.get_mut(i)` / `first_mut` (0) / `last_mut` (-1) of a `Vec<&mut i32>`: the slot stored
    // there, or null.
    $vecItem(a, i) {
      const j = i < 0 ? a.length + i : i;
      if (j < 0 || j >= a.length) return null;
      return a instanceof Deque ? a.b[a.$p(j)] : a[j];
    },
    $vecSlot(a, i) {
      let j = i < 0 ? a.length + i : i;
      if (j < 0 || j >= a.length) return null;
      if (a instanceof Deque) {
        j = a.$p(j);
        a = a.b;
      }
      return {
        get 0() {
          return a[j];
        },
        set 0(v) {
          a[j] = v;
        },
        get 1() {
          return a[j];
        },
        set 1(v) {
          a[j] = v;
        },
        // (What `$slotElem` looks for: a generic `IterMut`'s `{:?}` reads the element.)
        $slot: true,
        // (`max()` / `min()` of slots compare the elements.)
        $cmp(o) {
          return cmp(a[j], o[1]);
        },
        $eq(o) {
          return eq(a[j], o[1]);
        },
      };
    },
    // `{:?}` of a `Vec<&mut i32>` / `Vec<(usize, &mut i32)>` of slots or an item of one: a copy
    // with each slot read. `shape` is `1` for a slot, a tuple's fields (`0`: no slot) or `{e}`
    // for a Vec's items, `{o}` for an `Option` of one (`None` kept), `{r}` for a `Result` (`Err` kept), `{m}` for a map's values.
    $readSlots(x, shape) {
      if (shape === 1) return x[1];
      if (shape.o !== undefined) return x == null ? null : rt.$readSlots(x, shape.o);
      if (shape.r !== undefined) return x.$tag === 0 ? new Res(0, rt.$readSlots(x[0], shape.r)) : x;
      // A struct whose generic fields hold slots: a copy with those fields read.
      if (shape.f !== undefined) {
        const c = Object.assign(Object.create(Object.getPrototypeOf(x)), x);
        for (const k in shape.f) c[k] = rt.$readSlots(x[k], shape.f[k]);
        return c;
      }
      // A map of slots (`HashMap<u8, &mut i32>`): a copy with its values read.
      if (shape.m !== undefined) {
        const c = new x.constructor();
        for (const [k, v] of x.$slots()) c.$insert(k, rt.$readSlots(v, shape.m));
        return c;
      }
      if (Array.isArray(shape)) return x.map((f, i) => (shape[i] ? rt.$readSlots(f, shape[i]) : f));
      return Array.from(x, (e) => rt.$readSlots(e, shape.e));
    },
    // An item of a `slice::IterMut` whose element type is generic: a slot's element, else itself.
    $slotElem(x) {
      return x !== null && typeof x === "object" && x.$slot === true ? x[1] : x;
    },
    // `v.iter_mut()` of numbers, strings or bools outside a loop by index: each item is a slot
    // whose `[1]` reads and writes the element.
    $iterMutSlots(a) {
      return new Iter(new SlotArrayIt(arr(a)));
    },
    // `map.values_mut()` / `map.iter_mut()` of numbers, strings or bools outside a `for` loop: an
    // iterator of slots over the values (`pairs`: `[k, slot]` items).
    $mapMutSlots(map, pairs) {
      const slots = map.$slots();
      return Iter.of(function* () {
        for (const s of slots) {
          const slot = {
            get 0() {
              return s[1];
            },
            set 0(v) {
              s[1] = v;
            },
            get 1() {
              return s[1];
            },
            set 1(v) {
              s[1] = v;
            },
            $cmp(o) {
              return cmp(s[1], o[1]);
            },
            $eq(o) {
              return eq(s[1], o[1]);
            },
          };
          yield pairs ? [s[0], slot] : slot;
        }
      });
    },
    $andModify(map, k, modify) {
      const slot = map.m.get(key(k));
      if (slot) modify(slot);
    },
    $mapIndex(map, k, location) {
      const slot = map.m.get(key(k));
      if (!slot) throw new CarciniPanic("no entry found for key", location);
      return slot[1];
    },

    // Option: `None` is null (or undefined), `Some(x)` is x.
    $unwrap(x, location) {
      if (x == null) throw new CarciniPanic("called `Option::unwrap()` on a `None` value", location);
      return unsome(x);
    },
    $expect(x, message, location) {
      if (x == null) throw new CarciniPanic(message, location);
      return unsome(x);
    },
    $cmp: cmp,
    $clone: clone,
    // `partial_cmp`: `None` when the values are incomparable (a NaN decides it).
    // `a < b` through a `PartialOrd<B>` impl: its `partial_cmp`'s `Option<Ordering>` against the
    // operator (`None` compares false, as in Rust).
    $pord(o, op) {
      if (o == null) return false;
      return op === "<" ? o < 0 : op === "<=" ? o <= 0 : op === ">" ? o > 0 : o >= 0;
    },
    $partialCmp(a, b) {
      const c = a instanceof Iter ? a.$cmpWith(b, false) : cmp(a, b);
      return Number.isNaN(c) ? null : c;
    },
    // A comparison's result as `partial_cmp`'s `Option<Ordering>` (NaN: incomparable).
    $ordOpt(c) {
      return Number.isNaN(c) ? null : c;
    },
    // `a == b` / `a < b` through a `T: PartialEq<R>` / `PartialOrd<R>` bound: with `b` not of
    // `a`'s class, `a`'s `impl PartialEq<R>`'s `eq` (the first such impl) / `partial_cmp`.
    $eqTo(a, b) {
      return otherClass(a, b, "eq") ? a.eq(b) : eq(a, b);
    },
    $pcmpTo(a, b) {
      if (otherClass(a, b, "partial_cmp")) return a.partial_cmp(b);
      const c = cmp(a, b);
      return Number.isNaN(c) ? null : c;
    },
    $ordReverse(o) {
      return o === 0 ? 0 : -o;
    },
    $ordThen(o, other) {
      return o !== 0 ? o : other;
    },
    $ordThenWith(o, f) {
      return o !== 0 ? o : f();
    },
    $dbgOrdering(o) {
      return o < 0 ? "Less" : o > 0 ? "Greater" : "Equal";
    },

    // char methods.
    // ASCII-only case mapping, for chars and strings.
    $asciiUpper(s) {
      return s.replace(/[a-z]+/g, (m) => m.toUpperCase());
    },
    $asciiLower(s) {
      return s.replace(/[A-Z]+/g, (m) => m.toLowerCase());
    },
    $toDigit(c, radix) {
      if (radix < 2 || radix > 36) throw new CarciniPanic("to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive", "<std>");
      const d = /^[0-9a-zA-Z]$/.test(c) ? parseInt(c, 36) : 99;
      return d < radix ? d : null;
    },

    // Option methods taking closures.
    $optMap(x, f) {
      return x == null ? null : f(unsome(x));
    },
    $optMapSome(x, f) {
      return x == null ? null : some(f(unsome(x)));
    },
    $optFilter(x, p) {
      return x != null && p(unsome(x)) ? x : null;
    },
    $optOrElse(x, f) {
      return x == null ? f() : x;
    },
    $optMapOr(x, d, f) {
      return x == null ? d : f(unsome(x));
    },
    $optMapOrElse(x, d, f) {
      return x == null ? d() : f(unsome(x));
    },
    $optIsSomeAnd(x, p) {
      return x != null && p(unsome(x));
    },
    $optIsNoneOr(x, p) {
      return x == null || p(unsome(x));
    },
    $optOr(x, y) {
      return x == null ? y : x;
    },
    $optXor(x, y) {
      return x == null ? y : y == null ? x : null;
    },
    $optZip(x, y) {
      return x == null || y == null ? null : [unsome(x), unsome(y)];
    },
    $optInspect(x, f) {
      if (x != null) f(unsome(x));
      return x;
    },
    $optTranspose(x) {
      if (x == null) return new Res(0, null);
      return x.$tag === 1 ? x : new Res(0, x[0]);
    },
    $resInspect(r, f) {
      if (r.$tag === 0) f(r[0]);
      return r;
    },
    $resInspectErr(r, f) {
      if (r.$tag === 1) f(r[0]);
      return r;
    },
    $resTranspose(r) {
      if (r.$tag === 1) return r;
      return r[0] == null ? null : new Res(0, r[0]);
    },
    $optIter(x) {
      return new Iter((x == null ? [] : [unsome(x)])[Symbol.iterator]());
    },
    // A `Result` as zero or one items: its `Ok` value.
    $resIter(r) {
      return new Iter((r.$tag === 0 ? [r[0]] : [])[Symbol.iterator]());
    },

    // Iterator sources.
    Iter,
    $iter(x) {
      return new Iter(Array.isArray(x) && x[VIEW] === undefined ? new ArrayIt(x, 0, x.length) : x[Symbol.iterator]());
    },
    Hasher,
    // `x.hash(state)`: a type's own `hash`, else the value's key.
    $hashInto(v, h) {
      if (v !== null && typeof v === "object" && typeof v.hash === "function") v.hash(h);
      else if (typeof h.$write === "function") h.$write(v);
      else ownMethod(h, "write")(rt.$hashBytes(v));
    },
    // `Hash::hash_slice(&v, &mut h)`: each item in turn, with no length before them.
    $hashSlice(v, h) {
      for (const x of v) rt.$hashInto(x, h);
    },
    // `b.hash_one(x)`: the hasher `b` builds (std's `Hasher` for a `RandomState`, or your own),
    // fed `x`, finished.
    $hashOne(b, x) {
      const h = ownMethod(b, "build_hasher")();
      rt.$hashInto(x, h);
      return h instanceof Hasher ? h.$finish() : ownMethod(h, "finish")();
    },
    // The bytes std's `Hash` gives your own `Hasher` for a value: integers as 8 bytes
    // (`usize` / `u64`'s), a string's UTF-8 then `0xff`, a Vec's length then its items.
    $hashBytes(v) {
      if (typeof v === "string") return rt.$utf8(v).concat([0xff]);
      if (typeof v === "boolean") return [v ? 1 : 0];
      if (typeof v === "number" || typeof v === "bigint") return rt.$toBytes(Math.trunc(Number(v)) === Number(v) ? v : 0, 64, true);
      if (Array.isArray(v)) return rt.$toBytes(v.length, 64, true).concat(...v.map((x) => rt.$hashBytes(x)));
      if (v == null) return [0];
      return rt.$utf8(key(v)).concat([0xff]);
    },
    // A provided `Hasher::write_u32(x)` of your own hasher.
    $hasherWrite(h, x, bits) {
      return ownMethod(h, "write")(rt.$toBytes(x, bits, true));
    },
    // `x.into()` with `x: T` where `T: Into<i64>` (or `u64`, `i128`, `u128`): any narrower
    // integer (a number) or a `bool` becomes a BigInt.
    $intoBig(x) {
      return typeof x === "bigint" ? x : BigInt(x);
    },
    // ... and into a number kind (`T: Into<f64>`, `T: Into<i32>`): a `bool` becomes 0 or 1.
    $intoNum(x) {
      return typeof x === "boolean" ? Number(x) : x;
    },
    // `u8::try_from(x)` / `x.try_into()` between integer types: `Err` when out of range.
    $tryInt(x, bits, signed, big) {
      const v = BigInt(x);
      const b = BigInt(bits);
      const min = signed ? -(1n << (b - 1n)) : 0n;
      const max = (signed ? 1n << (b - 1n) : 1n << b) - 1n;
      if (v < min || v > max) return new Res(1, new ParseError("TryFromIntError", v < min ? "NegOverflow" : "PosOverflow"));
      return new Res(0, big ? v : Number(v));
    },
    // `u8::try_from(c)`: `Err` past U+00FF.
    $tryU8Char(c) {
      const v = c.codePointAt(0);
      return v > 255 ? new Res(1, new ParseError("TryFromCharError", "")) : new Res(0, v);
    },
    // `char::try_from(n)`: `Err` past U+10FFFF and for surrogates.
    $tryChar(n) {
      const v = Number(n);
      if (v > 0x10ffff || (v >= 0xd800 && v <= 0xdfff)) return new Res(1, new ParseError("CharTryFromError", ""));
      return new Res(0, String.fromCodePoint(v));
    },
    // An `IntoIterator` argument (a Vec, set, map or iterator) as an iterator.
    $intoIter(x) {
      return new Iter((x instanceof HashMap ? x.$entries() : x)[Symbol.iterator]());
    },
    // A token value's text for `quote!` (`None` is nothing).
    $tt(x) {
      return x == null ? "" : x.__tt();
    },
    // Tokens as text: a token value, or an iterable of them (a `Punct` that's `Joint` gets no
    // space after it).
    $tokensJoin(x) {
      if (x == null) return "";
      if (typeof x.__tt === "function") return x.__tt();
      let s = "";
      for (const t of x) {
        const text = rt.$tokensJoin(t);
        if (!text) continue;
        s += text;
        if (!(t != null && typeof t.__joint === "function" && t.__joint())) s += " ";
      }
      return s.trim();
    },
    // `quote!`'s `#( .. ) sep *`: `f` over the variables' items together (as far as the shortest
    // goes), joined by the separator.
    $quoteRep(lists, f, sep) {
      const arrays = lists.map((x) => (Array.isArray(x) ? x : Array.from(x instanceof HashMap ? x.$entries() : x)));
      const n = arrays.length ? Math.min(...arrays.map((a) => a.length)) : 0;
      const out = [];
      for (let i = 0; i < n; i++) out.push(f(...arrays.map((a) => a[i])));
      return out.join(sep ? `${sep} ` : " ");
    },
    // `std::iter::repeat(x)` (each item a clone), `once`, `empty`, `repeat_with`, `from_fn`,
    // `successors`.
    $iterRepeat(x) {
      return Iter.of(function* () {
        for (;;) yield clone(x);
      });
    },
    $iterOnce(x) {
      return new Iter(new ArrayIt([x], 0, 1));
    },
    // `core::ascii::escape_default(b)`: the escape's bytes (`\t \r \n \' \" \\`, printable ASCII
    // as it is, anything else `\xNN` in lowercase hex).
    $asciiEscape(b) {
      const named = { 9: "\\t", 10: "\\n", 13: "\\r", 34: '\\"', 39: "\\'", 92: "\\\\" };
      const s = named[b] ?? (b >= 0x20 && b < 0x7f ? String.fromCharCode(b) : "\\x" + b.toString(16).padStart(2, "0"));
      const out = Array.from(s, (c) => c.charCodeAt(0));
      return new Iter(new ArrayIt(out, 0, out.length));
    },
    $iterEmpty() {
      return new Iter(new ArrayIt([], 0, 0));
    },
    $repeatWith(f) {
      return Iter.of(function* () {
        for (;;) yield f();
      });
    },
    $fromFn(f) {
      return Iter.of(function* () {
        for (;;) {
          const y = f();
          if (y == null) return;
          yield y;
        }
      });
    },
    $successors(first, f) {
      return Iter.of(function* () {
        for (let x = first; x != null; x = f(x)) yield x;
      });
    },
    // A range value's bounds (`r.start`, `r.end`, `r.start()`), where it has got to.
    $rangeOf(r) {
      const it = r.it;
      return { start: it.i, end: it.hi };
    },
    $rangeHas(r, x) {
      const it = r.it;
      if (it instanceof CharRangeIt) {
        const c = x.codePointAt(0);
        return c >= it.c && c < it.e;
      }
      return x >= it.i && (it.hi === null || (it.incl ? x <= it.hi : x < it.hi));
    },
    // `len()` without using the range up.
    $rangeLen(r) {
      const it = r.it;
      const n = it.end - it.i;
      return n > 0 ? n : typeof n === "bigint" ? 0n : 0;
    },
    $rangeEmpty(r) {
      const it = r.it;
      return it.hi !== null && (it.incl ? !(it.i <= it.hi) : !(it.i < it.hi));
    },
    // `v[r]` / `&s[r]` with a range value: `slice` / `strSlice` with its bounds.
    $sliceBy(name, v, r, loc) {
      const it = r.it;
      return rt[name](v, it.i, it.hi, it.incl, loc);
    },
    // `lo..hi`, `lo..=hi` and `lo..` (hi null); chars when `isChar`, skipping surrogates.
    $range(lo, hi, inclusive, isChar) {
      if (isChar) return new Iter(new CharRangeIt(lo, hi, inclusive));
      // `i128` / `u128` ranges step in BigInts.
      const one = typeof (lo ?? hi) === "bigint" ? 1n : 1;
      const end = hi === null ? Infinity : inclusive ? hi + one : hi;
      return new Iter(new RangeIt(lo ?? one - one, end, one, hi, inclusive, lo === null));
    },
    $split(s, p) {
      return new Iter(rt.$strPieces(s, p)[Symbol.iterator]());
    },
    $splitWhitespace(s) {
      return new Iter(s.split(/\s+/).filter((w) => w !== "")[Symbol.iterator]());
    },
    $lines(s) {
      return new Iter(lines(s)[Symbol.iterator]());
    },
    $windows(v, n) {
      if (n === 0) throw new CarciniPanic("window size must be non-zero", "<std>");
      return new Iter(new SlicesIt(arr(v), n, 1, true));
    },
    $chunksExact(v, n) {
      if (n === 0) throw new CarciniPanic("chunk size must be non-zero", "<std>");
      return new Iter(new SlicesIt(arr(v), n, n, true));
    },
    // `s.split_at(mid)`, with slicing's panics.
    $splitAt(s, mid, location) {
      return [rt.$strSlice(s, 0, mid, false, location), rt.$strSlice(s, mid, null, false, location)];
    },
    $chunks(v, n) {
      if (n === 0) throw new CarciniPanic("chunk size must be non-zero", "<std>");
      return new Iter(new SlicesIt(arr(v), n, n, false));
    },

    // Vec methods taking closures.
    $forEachIndex(v, f) {
      for (let i = 0; i < v.length; i++) f(i);
    },
    $sortByKey(v, f) {
      v = arr(v);
      const keyed = v.map((x) => [f(x), x]);
      keyed.sort((a, b) => cmp(a[0], b[0]));
      for (let i = 0; i < v.length; i++) v[i] = keyed[i][1];
    },
    $retain(v, p) {
      const a = arr(v);
      let j = 0;
      for (let i = 0; i < a.length; i++) if (p(a[i])) a[j++] = a[i];
      a.length = j;
      if (a !== v) v.$sync();
    },
    $dedup(v) {
      rt.$dedupByKey(v, (x) => x);
    },
    $dedupByKey(v, f) {
      const a = arr(v);
      if (a.length === 0) return;
      let j = 1;
      let last = f(a[0]);
      for (let i = 1; i < a.length; i++) {
        const k = f(a[i]);
        if (!eq(k, last)) {
          a[j++] = a[i];
          last = k;
        }
      }
      a.length = j;
      if (a !== v) v.$sync();
    },

    // Strings.
    $utf8len(s) {
      return s.length < strInfoMin ? utf8Len(s) : strInfo(s).len;
    },
    // `s.as_bytes()[i]`, without building the bytes when `s` is ASCII.
    $byteAt(s, i, location) {
      const info = strInfo(s);
      if (info.ascii) {
        if (i >= 0 && i < s.length) return s.charCodeAt(i);
        return rt.$oob(s, i, location);
      }
      const b = strBytes(info);
      return i >= 0 && i < b.length ? b[i] : rt.$oob(b, i, location);
    },
    $truncChars(s, n) {
      return Array.from(s).slice(0, n).join("");
    },

    // Formatting.
    $fmtF: fmtF,
    $dbgF: dbgF,
    // `f32`: the shortest digits that read back as the same f32 (`0.1`, not the double's
    // `0.10000000149011612`), then formatted like an f64.
    $fmtF32: (x) => fmtF(shortF32(x)),
    $dbgF32: (x) => (dbgPrec !== null ? rt.$fixed(x, dbgPrec) : dbgF(shortF32(x))),
    // `{:.3?}`: `f` formats the value with that precision for its floats.
    $withDbgPrec(p, f) {
      const saved = dbgPrec;
      dbgPrec = p;
      try {
        return f();
      } finally {
        dbgPrec = saved;
      }
    },
    // A 64-bit integer: past 2^53 the double's exact digits (`1 << 60` is
    // 1152921504606846976, where JS prints 1152921504606847000).
    // 2^64 itself (`0usize.wrapping_sub(1)` as a double) isn't a 64-bit value: `u64::MAX`.
    $fmtI64(x) {
      if (x === 2 ** 64) return "18446744073709551615";
      return typeof x === "number" && !Number.isSafeInteger(x) && Number.isInteger(x) ? BigInt(x).toString() : String(x);
    },
    // `{:.p}`: like `toFixed`, except that an exact tie rounds to even, as Rust does
    // (`format!("{:.0}", 2.5)` is "2"; JS's `toFixed` rounds ties up). From 1e21 on (where
    // `toFixed` gives exponent notation) the double's exact digits; `-0.0` keeps its sign.
    $fixed(x, p) {
      if (!Number.isFinite(x)) return fmtF(x);
      if (Object.is(x, -0)) return "-" + rt.$fixed(0, p);
      if (Math.abs(x) >= 1e21) return BigInt(x).toString() + (p > 0 ? "." + "0".repeat(p) : "");
      const up = x.toFixed(p);
      if (Math.abs(x) < 1e21) {
        // Every double this size has an exact decimal expansion within 100 digits.
        const exact = Math.abs(x).toFixed(100);
        const [int, frac] = exact.split(".");
        if (frac[p] === "5" && /^0*$/.test(frac.slice(p + 1))) {
          const kept = p > 0 ? `${int}.${frac.slice(0, p)}` : int;
          if (Number(kept[kept.length - 1]) % 2 === 0) {
            return expandExponent((x < 0 ? "-" : "") + kept);
          }
        }
      }
      return expandExponent(up);
    },
    // `{:p}`: JS has no addresses, so a made-up one (`0x10000` up, 16 apart), the same each time
    // for one object.
    $fmtPtr(x, size) {
      // (A pointer into a buffer: the buffer's address, stepped by the element size.)
      if (x instanceof Ptr && !(x instanceof ObjPtr) && typeof x.i === "number") {
        return "0x" + (BigInt(rt.$fmtPtr(x.b).slice(2), 16) + BigInt(x.i * (size ?? 8))).toString(16);
      }
      if (x instanceof ObjPtr) x = x.b[0];
      const obj = (x !== null && typeof x === "object") || typeof x === "function";
      let n = obj ? PTRS.get(x) : undefined;
      if (n === undefined) {
        n = nextPtr++;
        if (obj) PTRS.set(x, n);
      }
      return "0x" + (0x10000 + n * 16).toString(16);
    },
    // `{:x}` / `{:o}` / `{:b}` (`#` adds the prefix): negative values print the two's
    // complement of their `bits`-wide type, as Rust does.
    $radix(x, radix, upper, alt, bits) {
      let n = x;
      if (n < 0) n = bits > 32 ? BigInt.asUintN(bits, BigInt(n)) : n + 2 ** bits;
      let digits = n.toString(radix);
      if (upper) digits = digits.toUpperCase();
      const prefix = alt ? (radix === 16 ? "0x" : radix === 8 ? "0o" : "0b") : "";
      return prefix + digits;
    },
    // `{:X}` / `{:o}` / `{:e}` .. (`tr` is the trait: `"UpperHex"`) of a value that may have its
    // own impl (`fmt$UpperHex`, given the spec `o` through its Formatter) or is a number. `bits`
    // is the integer type's width; a generic number's isn't known, so a negative one prints as
    // an `i32`'s two's complement (an `i64`'s past `i32`'s range).
    $fmtTr(v, tr, o, bits) {
      if (v !== null && typeof v === "object" && typeof v["fmt$" + tr] === "function") {
        const f = { s: "", o };
        v["fmt$" + tr](f);
        return f.s;
      }
      let s;
      if (tr === "LowerExp" || tr === "UpperExp") {
        s = rt.$exp(typeof v === "bigint" ? Number(v) : v, o?.p ?? null, tr === "UpperExp");
      } else {
        const radix = tr === "Octal" ? 8 : tr === "Binary" ? 2 : 16;
        bits ??= typeof v === "bigint" || v < -(2 ** 31) ? 64 : 32;
        s = rt.$radix(v, radix, tr === "UpperHex", !!o?.alt, bits);
      }
      if (o?.plus) s = rt.$plus(s);
      if (o?.w != null) s = rt.$pad(s, o.w, o.align, o.fill, o.zero, true);
      return s;
    },
    // `fmt::UpperHex::fmt(&self.0, f)` in an impl: the value written with `f`'s spec.
    $fmtTrInto(f, v, tr, bits) {
      return rt.$write(f, rt.$fmtTr(v, tr, f.o, bits), false);
    },
    // `{:e}` / `{:.2e}` / `{:E}`: `1.2345e3`, Rust's form (no `+` in the exponent).
    $exp(x, p, upper) {
      if (!Number.isFinite(x)) return fmtF(x);
      const s = (Object.is(x, -0) ? "-" : "") + (p == null ? x.toExponential() : x.toExponential(p)).replace("e+", "e");
      return upper ? s.toUpperCase() : s;
    },
    // `{:#?}`: re-lays the one-line `{:?}` text one item per line, indented by four spaces,
    // with a trailing comma, like Rust's pretty `Debug`. String and char literals are kept.
    $pretty(s) {
      s = String(s);
      let out = "";
      let depth = 0;
      const nl = () => "\n" + "    ".repeat(depth);
      for (let i = 0; i < s.length; i++) {
        const ch = s[i];
        if (ch === '"' || (ch === "'" && s[i + 2] === "'") || (ch === "'" && s[i + 1] === "\\")) {
          // A string or char literal, with its escapes.
          const q = ch;
          let j = i + 1;
          while (j < s.length && s[j] !== q) j += s[j] === "\\" ? 2 : 1;
          out += s.slice(i, j + 1);
          i = j;
          continue;
        }
        if (ch === "{" || ch === "[" || ch === "(") {
          const close = ch === "{" ? "}" : ch === "[" ? "]" : ")";
          if (s[i + 1] === close) {
            out += ch + close;
            i += 1;
            continue;
          }
          depth++;
          out += ch + nl();
          if (ch === "{" && s[i + 1] === " ") i += 1;
          continue;
        }
        if (ch === "}" || ch === "]" || ch === ")") {
          depth--;
          out = out.replace(/ $/, "");
          // `(1,)` already ends its item with a comma.
          if (!out.endsWith(",")) out += ",";
          out += nl() + ch;
          continue;
        }
        if (ch === "," && s[i + 1] === " " && depth > 0) {
          out += "," + nl();
          i += 1;
          continue;
        }
        if (ch === " " && s[i + 1] === "}") continue;
        out += ch;
      }
      return out;
    },
    $dbgStr(s) {
      return `"${Array.from(s, (c) => escapeChar(c, '"')).join("")}"`;
    },
    $dbgTuple(t, fmts) {
      const parts = t.map((x, i) => fmts[i](x));
      return parts.length === 1 ? `(${parts[0]},)` : `(${parts.join(", ")})`;
    },
    $dbgMap(m, kf, vf) {
      return `{${Array.from(m.$slots(), ([k, v]) => `${kf(k)}: ${vf(v)}`).join(", ")}}`;
    },
    $dbgSet(s, fmt) {
      return `{${Array.from(s, (x) => fmt(x)).join(", ")}}`;
    },
    $dbgOpt(x, fmt) {
      return x == null ? "None" : `Some(${fmt(unsome(x))})`;
    },
    $dbgVec(v, fmt) {
      return `[${v.map((x) => fmt(x)).join(", ")}]`;
    },
    $dbgChar(c) {
      return `'${escapeChar(c, "'")}'`;
    },
    // Values whose type the compiler doesn't know yet (NS results until phase 2 bindings).
    $disp(x) {
      if (typeof x === "number") return fmtF(x);
      if (x !== null && typeof x === "object" && typeof x.fmt === "function") return rt.$display(x);
      if (x === undefined) return "()";
      return String(x);
    },
    $dbg(x) {
      if (typeof x === "number") return dbgF(x);
      if (typeof x === "string") return rt.$dbgStr(x);
      if (x === undefined) return "()";
      if (x !== null && typeof x.$dbg === "function") return x.$dbg();
      // `js::Date`: `Date(2024-03-01T12:00:00.000Z)`
      if (x instanceof Date) return `Date(${Number.isNaN(x.getTime()) ? "Invalid Date" : x.toISOString()})`;
      return String(x);
    },
    // `{:?}` of a generic value, whose type is erased: whole numbers print as integers (so a
    // whole-number float prints without `.0`).
    $dbgAny(x) {
      if (typeof x === "number" && Number.isInteger(x) && !Object.is(x, -0)) return String(x);
      if (typeof x === "string") return rt.$dbgStr(x);
      if (Array.isArray(x)) return `[${x.map(rt.$dbgAny).join(", ")}]`;
      return rt.$dbg(x);
    },
    // A struct or variant's `{:?}`: `Point { x: 1, y: 2 }`, or `Meters(5.0)` when `names` is null.
    $dbgStruct(name, names, vals) {
      if (names === null) return `${name}(${vals.join(", ")})`;
      if (vals.length === 0) return name;
      return `${name} { ${vals.map((v, i) => `${names[i]}: ${v}`).join(", ")} }`;
    },
    // `*r = v` for a `&mut` struct or enum (or a `Vec` or other collection): the object keeps
    // its identity, its contents change.
    $replace,
    // `*p` of a raw pointer to a struct, enum or collection: the object a whole-object pointer is,
    // or the place a pointer into a container reads.
    $deref(p, loc) {
      if (p instanceof Ptr) return p[0];
      if (p == null) throw new CarciniPanic("null pointer dereference", loc ?? "<unknown>");
      return p;
    },
    // `*p = v` / `p.write(v)` of the same: a container's slot takes `v`; a whole object takes
    // its contents (in place, as `*r = v` through a `&mut`).
    $ptrWrite(p, v) {
      if (p instanceof Ptr) p[0] = v;
      else $replace(p, v);
    },
    // `p.read()` / `ptr::read(p)` of the same: the value, as a shallow copy of a whole object
    // (a later write through the pointer replaces its contents, which the copy must survive).
    $ptrRead(p) {
      if (p instanceof Ptr && !(p instanceof ObjPtr)) return p[0];
      const o = p instanceof ObjPtr ? p[0] : p;
      if (o === null || typeof o !== "object") return o;
      if (Array.isArray(o)) return o.slice();
      if (o instanceof HashSet || o instanceof HashMap || o instanceof Deque) return o;
      return Object.assign(Object.create(Object.getPrototypeOf(o)), o);
    },
    // `p.replace(v)` / `ptr::replace(p, v)`: the old value, and `v` in its place (`cell`: a
    // pointer to a number, string, bool or Option, whose `[0]` is the place).
    $ptrReplace(p, v, cell) {
      if (cell) {
        const old = p[0];
        p[0] = v;
        return old;
      }
      const old = rt.$ptrRead(p);
      rt.$ptrWrite(p, v);
      return old;
    },
    // `p.swap(q)` / `ptr::swap(p, q)`: the two places exchange values.
    $ptrSwap(p, q, cell) {
      if (cell || (p instanceof Ptr && !(p instanceof ObjPtr) && q instanceof Ptr && !(q instanceof ObjPtr))) {
        const t = p[0];
        p[0] = q[0];
        q[0] = t;
        return;
      }
      const a = rt.$ptrRead(p);
      const b = rt.$ptrRead(q);
      rt.$ptrWrite(p, b);
      rt.$ptrWrite(q, a);
    },
    // `ptr::swap_nonoverlapping(p, q, n)`: `n` places from each exchange values.
    $ptrSwapN(p, q, n, cell) {
      for (let i = 0; i < n; i++) rt.$ptrSwap(rt.$ptrAdd(p, i), rt.$ptrAdd(q, i), cell);
    },
    // `slice::from_raw_parts(p, n)`: the `n` elements from `p` on, as a view of `p`'s buffer (the
    // buffer itself when that's all of it).
    $fromRawParts(p, n, loc, mut) {
      n = Number(n);
      if (n === 0) return [];
      // (Through a wrapper's field: a copy of those fields, read-only.)
      if (p instanceof Ptr && p.proj !== undefined) {
        if (mut) throw new CarciniPanic("`from_raw_parts_mut` through a cast from a wrapper type (`MaybeUninit<T>`) isn't supported: cast the slice's elements instead", loc);
        const out = [];
        for (let j = 0; j < n; j++) out.push(new Ptr(p.b, p.i + j, loc, p.proj).$r());
        return out;
      }
      if (Array.isArray(p) && !(p instanceof Ptr)) {
        if (n !== 1) throw new CarciniPanic("`from_raw_parts` of more than one element needs a pointer into a Vec, array or slice", loc);
        return sliceView(p, 0, 1);
      }
      if (!(p instanceof Ptr) || p instanceof ObjPtr || typeof p.i !== "number") {
        throw new CarciniPanic("`from_raw_parts` needs a pointer into a Vec, array or slice (`as_ptr()`)", loc);
      }
      if (p.i < 0 || p.i + n > p.b.length) {
        throw new CarciniPanic(`\`from_raw_parts\` out of bounds: the buffer's len is ${p.b.length} but the slice is ${p.i}..${p.i + n}`, loc);
      }
      if (p.i === 0 && n === p.b.length) return p.b;
      return sliceView(p.b, p.i, n);
    },
    // `p.cast::<T>()` of a pointer to a transparent wrapper of `T`: the pointer into its field `k`.
    $ptrProj(p, k) {
      if (p instanceof Ptr) return new Ptr(p.b, p.i, p.loc, [...(p.proj ?? []), k]);
      return new Ptr([p], 0, "<unknown>", [k]);
    },
    // The reverse cast, back to the wrapper: only of a pointer that came from one.
    $ptrUnproj(p, k, loc) {
      if (p instanceof Ptr && p.proj !== undefined && p.proj[p.proj.length - 1] === k) {
        const rest = p.proj.slice(0, -1);
        return new Ptr(p.b, p.i, p.loc, rest.length ? rest : undefined);
      }
      throw new CarciniPanic("casting a pointer to a value to a pointer to its wrapper isn't supported unless the pointer came from that wrapper: the value isn't stored inside one", loc);
    },
    // `*const [T; N]` to `*const T`: a pointer at the array's first element.
    $ptrDecay(p, loc) {
      const a = p instanceof Ptr ? p[0] : p;
      if (!Array.isArray(a)) throw new CarciniPanic("null pointer dereference", loc);
      return rt.$bufPtr(a, 0, loc);
    },
    // `*const T` to `*const [T; N]`: `N` elements read and written together.
    $ptrGather(p, n, loc) {
      if (!(p instanceof Ptr) || p instanceof ObjPtr || typeof p.i !== "number") {
        throw new CarciniPanic("a cast to a pointer to an array is only supported on pointers into a Vec, array or slice", loc);
      }
      return new GatherPtr(p.b, p.i, loc, Number(n), p.proj);
    },
    // `ptr::copy(src, dst, n)` / `copy_nonoverlapping`: every value is read before any is written
    // (memmove), and copies of structs are clones, as a bitwise copy shares nothing.
    $ptrCopy(src, dst, n, cloned, cell) {
      n = Number(n);
      const at = (p, i) => (i === 0 ? p : rt.$ptrAdd(p, i, p.loc));
      const vals = [];
      for (let i = 0; i < n; i++) {
        const v = cell ? at(src, i)[0] : rt.$ptrRead(at(src, i));
        vals.push(cloned ? clone(v) : v);
      }
      for (let i = 0; i < n; i++) {
        if (cell) at(dst, i)[0] = vals[i];
        else rt.$ptrWrite(at(dst, i), vals[i]);
      }
    },
    // `ptr::write_bytes(p, b, n)`: `n` values from `p` on set to `mk()` (zero, or the byte).
    $ptrFill(p, n, mk, cell) {
      n = Number(n);
      for (let i = 0; i < n; i++) {
        const q = i === 0 ? p : rt.$ptrAdd(p, i, p.loc);
        if (cell) q[0] = mk();
        else rt.$ptrWrite(q, mk());
      }
    },
    // `Vec::from_raw_parts(p, len, cap)`: the Vec `p` points at the start of, with length `len`.
    $vecFromRaw(p, len, loc) {
      len = Number(len);
      if (!(p instanceof Ptr) || p instanceof ObjPtr || typeof p.i !== "number") {
        throw new CarciniPanic("`Vec::from_raw_parts` needs a pointer from a Vec's `as_mut_ptr()`", loc);
      }
      if (p.i === 0) {
        rt.$vecSetLen(p.b, len);
        return p.b;
      }
      return p.b.slice(p.i, p.i + len);
    },
    // `v.set_len(n)`: elements past the old length were written through a pointer already.
    $vecSetLen(v, n) {
      n = Number(n);
      const s = (v[SPARE] ??= new Map());
      for (let i = n; i < v.length; i++) s.set(i, v[i]);
      for (let i = v.length; i < n; i++) v[i] = s.get(i);
      v.length = n;
    },
    // `p.as_ref()` / `p.as_mut()` of the same: `None` for a null pointer, else the value.
    $ptrAsRef(p) {
      return p == null ? null : p instanceof Ptr ? p[0] : p;
    },
    // `p.as_ref()` on a raw pointer to a cell: the value, or `None` for a null pointer.
    $ptrGet(cell) {
      return cell == null ? null : cell[0];
    },
    // `c[i]` with `c` of a type parameter bounded `Index<Ix>`: a Vec's (or deque's) element, or
    // your type's `index`.
    $indexAny(c, i, loc) {
      if (Array.isArray(c) || c instanceof Deque) {
        if (!(i >= 0 && i < c.length)) rt.$oob(c, i, loc);
        return c instanceof Deque ? c.b[c.$p(i)] : c[i];
      }
      // (`$op$index` picks among several impls by the index: a number or a range, say.)
      const f = typeof c?.$op$index === "function" ? c.$op$index : opFn(c, "index");
      if (typeof f === "function") return f.call(c, i);
      throw new TypeError(`${loc}: this value can't be indexed`);
    },
    // `c[i] = v` / `c[i] += 1` with `c` of a type parameter bounded `IndexMut<Ix>`: a cell over
    // the Vec's (or deque's) element, or what your type's `index_mut` hands out.
    $indexAnyMut(c, i, loc) {
      if (Array.isArray(c) || c instanceof Deque) {
        if (!(i >= 0 && i < c.length)) rt.$oob(c, i, loc);
        if (c instanceof Deque) {
          const k = c.$p(i);
          return rt.$cell(() => c.b[k], ($v) => {
            c.b[k] = $v;
          });
        }
        return rt.$cell(() => c[i], ($v) => {
          c[i] = $v;
        });
      }
      const f = typeof c?.$op$index_mut === "function" ? c.$op$index_mut : opFn(c, "index_mut");
      if (typeof f === "function") return f.call(c, i);
      throw new TypeError(`${loc}: this value can't be indexed`);
    },
    // `slice[i]` with `i: I` of `I: SliceIndex<[T]>` (smallvec's `impl<I: SliceIndex<[T]>>
    // Index<I>`, also `Index::index(s, r)` of a string): an element for a number, a copy of that
    // part for a range.
    $sliceIndex(v, i, loc) {
      if (i instanceof Iter && i.it instanceof RangeIt) {
        return rt.$sliceBy(typeof v === "string" ? "$strSlice" : "$slice", v, i, loc);
      }
      return rt.$get(v, i, loc);
    },
    // `&mut slice[i]` of the same: a cell over the element, a view of that part for a range (a
    // string's part is a copy: JS strings are values).
    $sliceIndexMut(v, i, loc) {
      if (i instanceof Iter && i.it instanceof RangeIt) {
        return rt.$sliceBy(typeof v === "string" ? "$strSlice" : "$sliceMut", v, i, loc);
      }
      const a = arr(v);
      const k = rt.$ix(v, i, loc);
      return rt.$cell(() => a[k], ($v) => {
        a[k] = $v;
      });
    },
    // `ptr::eq(a, b)`: the same place: the same object, slots over the same box, pointers at the
    // same element.
    $ptrEq: ptrEq,
    // `v.as_ptr()` / `p.add(n)` of numbers, strings or bools: a pointer at element `i` of the Vec,
    // array or slice `a`. `[0]` / `[1]` read and write the element, bounds-checked where Rust's
    // access would be undefined behavior (`loc`: where the pointer was made).
    $bufPtr(a, i, loc) {
      // (A view of part of a Vec: a pointer into the Vec itself.)
      const t = Array.isArray(a) ? a[VIEW] : undefined;
      if (t) return new Ptr(t.v, t.lo + i, loc);
      return new Ptr(a, i, loc);
    },
    // `p.add(n)` / `sub` / `offset`: the pointer `n` elements on in the same buffer.
    $ptrAdd(p, n, loc) {
      if (!(p instanceof Ptr) || p instanceof ObjPtr || typeof p.i !== "number") {
        throw new CarciniPanic("pointer arithmetic is only supported on pointers into a Vec, array or slice (`as_ptr()`)", loc);
      }
      if (p instanceof GatherPtr) return new GatherPtr(p.b, p.i + Number(n) * p.n, p.loc, p.n, p.proj);
      return new Ptr(p.b, p.i + Number(n), p.loc, p.proj);
    },
    // `p == q` / `p < end` of raw pointers: their order in one buffer, else 0 for the same place
    // and 1 for different ones.
    $ptrCmp: ptrCmp,
    // `p.offset_from(q)`: how many elements `q` is before `p` in their buffer.
    $ptrDiff(p, q, loc) {
      if (!(p instanceof Ptr) || !(q instanceof Ptr) || p.b !== q.b || typeof p.i !== "number") {
        throw new CarciniPanic("`offset_from` needs two pointers into the same Vec, array or slice", loc);
      }
      return p.i - q.i;
    },
    // `p.as_mut()` of a pointer to a number, string or bool: null, or a slot (`[1]` too) over
    // the place its cell or slot reads and writes.
    $ptrSlot(cell) {
      return cell == null ? null : rt.$cellSlot(cell);
    },
    // `mem::transmute::<From, To>(x)` between same-size numbers (and `char`, `bool`): the bytes
    // reinterpreted. 64-bit integers are JS numbers, 128-bit ones BigInts.
    $transmute(x, from, to) {
      const dv = new DataView(new ArrayBuffer(16));
      switch (from) {
        case "i8": case "u8": dv.setUint8(0, Number(x) & 0xff); break;
        case "bool": dv.setUint8(0, x ? 1 : 0); break;
        case "i16": case "u16": dv.setUint16(0, Number(x) & 0xffff, true); break;
        case "i32": case "u32": dv.setUint32(0, Number(x) >>> 0, true); break;
        case "char": dv.setUint32(0, x.codePointAt(0), true); break;
        case "f32": dv.setFloat32(0, x, true); break;
        case "f64": dv.setFloat64(0, x, true); break;
        case "i64": case "u64": dv.setBigUint64(0, BigInt.asUintN(64, BigInt(x)), true); break;
        default: {
          const v = BigInt.asUintN(128, BigInt(x));
          dv.setBigUint64(0, v & 0xffffffffffffffffn, true);
          dv.setBigUint64(8, v >> 64n, true);
        }
      }
      switch (to) {
        case "i8": return dv.getInt8(0);
        case "u8": return dv.getUint8(0);
        case "bool": return dv.getUint8(0) !== 0;
        case "i16": return dv.getInt16(0, true);
        case "u16": return dv.getUint16(0, true);
        case "i32": return dv.getInt32(0, true);
        case "u32": return dv.getUint32(0, true);
        case "char": return String.fromCodePoint(dv.getUint32(0, true));
        case "f32": return dv.getFloat32(0, true);
        case "f64": return dv.getFloat64(0, true);
        case "i64": return Number(dv.getBigInt64(0, true));
        case "u64": return Number(dv.getBigUint64(0, true));
        default: {
          const v = dv.getBigUint64(0, true) | (dv.getBigUint64(8, true) << 64n);
          return to === "i128" ? BigInt.asIntN(128, v) : v;
        }
      }
    },
    // `f.debug_struct("P")` and friends; see `DbgBuilder`.
    DbgBuilder,
    // `fmt::Error`.
    $fmtError: new ParseError("Error", ""),
    // `w.write_str(s)` / `write!(w, ..)` for a `w: &mut W` with `W: fmt::Write`: `c` is its cell,
    // holding a `String`, a Formatter or your own writer.
    $fmtWriteCall(c, method, s) {
      const w = c[0];
      if (typeof w === "string") {
        c[0] = w + s;
        return new Res(0, undefined);
      }
      if (w !== null && typeof w === "object" && typeof w[method] === "function") return w[method](s);
      return rt.$write(w, s, false);
    },
    // A `String` or `Formatter` as a `&mut dyn fmt::Write` (a struct field, a closure's
    // parameter, a `Box`): a writer whose methods write into the cell `c` over it.
    $fmtWriter(c) {
      const put = (s) => rt.$fmtWriteCall(c, "", s);
      return {
        write_str: put,
        write_char: put,
        write_fmt: put,
        __write_str: put,
      };
    },
    // Awaiting a hand-written future (`impl Future for X`, whose class's `then` calls this):
    // poll it with a context from `mkCx` (the task prelude's `__task_context`), and after each
    // `Pending` wait until its waker is woken (a future that never wakes it never finishes).
    async $drive(fut, method, mkCx) {
      for (;;) {
        let wake;
        const woken = new Promise((r) => (wake = r));
        const r = fut[method](mkCx(() => wake()));
        if (r.$tag === 0) return r[0];
        await woken;
      }
    },
    // `fut.poll(cx)` on a future that may be a promise (an async fn's or block's): `Pending`
    // until it settles (then the context's waker is woken), then `Ready` with its value. A
    // hand-written future's own `poll` is called.
    $poll(fut, cx, method, Poll) {
      if (fut !== null && typeof fut === "object" && typeof fut[method] === "function") {
        return fut[method](cx);
      }
      let st = fut.$pollState;
      if (st === undefined) {
        st = fut.$pollState = { done: false, failed: false, value: undefined, wakers: [] };
        Promise.resolve(fut).then(
          (v) => {
            st.done = true;
            st.value = v;
            for (const w of st.wakers.splice(0)) w.wake_by_ref();
          },
          (e) => {
            st.failed = true;
            st.value = e;
            for (const w of st.wakers.splice(0)) w.wake_by_ref();
          },
        );
      }
      if (st.failed) throw st.value;
      if (st.done) return Poll.Ready(st.value);
      st.wakers.push(cx.waker());
      return Poll.Pending;
    },
    // `Display` impls write into a Formatter: `{ s: "" }`.
    $write(f, s, nl) {
      f.s += nl ? s + "\n" : s;
      return new Res(0, undefined);
    },
    $display(v) {
      const f = { s: "" };
      v.fmt(f);
      return f.s;
    },
    // `{}` / `{:?}` of a `dyn Tr` through `impl Display` / `Debug for Box<dyn Tr>`: `fmt` is
    // that impl's, called with the value as `self`.
    $fmtVia(v, fmt) {
      const f = { s: "" };
      fmt.call(v, f);
      return f.s;
    },
    // `==` on `Vec`s / `Option`s of such a `dyn Tr` (`impl PartialEq for Box<dyn Tr>`): element
    // by element through that impl's `eq`.
    $eqBy(a, b, eq) {
      return a.length === b.length && a.every((x, i) => eq(x, b[i]));
    },
    $eqOptBy(a, b, eq) {
      return a == null ? b == null : b != null && eq(unsome(a), unsome(b));
    },
    // `{:>8}` / `{:.2?}` of a value with its own `fmt`: the impl gets the spec
    // `o = { w, p, align, fill, plus, alt, zero }` (`f.width()`, `f.precision()`, ..) and, like
    // Rust, pads only if it asks to (`f.pad(..)`). A derived `{:?}` (`dbg`) is padded here.
    $displaySpec(v, o) {
      const f = { s: "", o };
      v.fmt(f);
      return f.s;
    },
    $dbgSpec(v, o, dbg) {
      if (v !== null && typeof v === "object" && typeof v.fmt$dbg === "function") {
        // (Through `dbg`, which hands its type parameters' formatters to `$dbg`, `o` with them.)
        rt.$dbgSpecO = o;
        try {
          return dbg(v);
        } finally {
          rt.$dbgSpecO = undefined;
        }
      }
      // (A derived `{:.1?}` hands the precision to its floats.)
      let s = o.p != null ? rt.$withDbgPrec(o.p, () => dbg(v)) : dbg(v);
      if (o.alt) s = rt.$pretty(s);
      // (Each number, `bool` and `()` inside pads on its own: Rust's derive hands them the width.)
      if (o.w != null || o.plus) s = rt.$padDbg(s, o.w ?? 0, o.align, o.fill, o.zero, o.plus);
      return s;
    },
    // A Debug builder's value (`f.debug_struct("W").field("x", &self.0)`) with the Formatter's
    // spec `o`, as Rust's builders write it: a number takes the precision, sign and width, a
    // `bool` the width and the precision as a cut (`{:.2?}` of `true` is `tr`), a `str` / `char`
    // none, and a value with its own `fmt` gets them through its Formatter. A derived `{:?}`
    // (`Some(1.0)`, `[1]`, `None`) takes only the precision, for its floats: Rust pads its
    // numbers one by one, which this doesn't. (`{:#?}` is laid out once, by the outermost
    // builder.)
    $dbgOpts(o, x, base, kind) {
      if (o == null || (o.w == null && o.p == null && !o.plus)) return base(x);
      if (o.alt) o = { ...o, alt: false };
      if (x !== null && typeof x === "object" && typeof x.fmt$dbg === "function") {
        return rt.$dbgSpec(x, o, base);
      }
      // (A generic value: its kind by what it is now; a whole float counts as an integer.)
      if (kind === "any") {
        if (typeof x === "bigint" || (typeof x === "number" && Number.isInteger(x))) kind = "int";
        else if (typeof x === "number") kind = "float";
        else if (typeof x === "string") kind = "str";
        else if (typeof x === "boolean") kind = "bool";
      }
      if (kind === "str") return base(x);
      if (kind === "bool") {
        let s = String(base(x));
        if (o.p != null) s = rt.$truncChars(s, o.p);
        return o.w != null ? rt.$pad(s, o.w, o.align, o.fill, false, false) : s;
      }
      if (kind !== "int" && kind !== "float") {
        // (A derived value, `Some(1)` / `[1, 2]`: its numbers, bools and `()` pad one by one.)
        const s = o.p != null ? rt.$withDbgPrec(o.p, () => base(x)) : base(x);
        return o.w != null || o.plus ? rt.$padDbg(s, o.w ?? 0, o.align, o.fill, o.zero, o.plus) : s;
      }
      let s = o.p != null && kind === "float" ? rt.$fixed(x, o.p) : base(x);
      if (o.plus) s = rt.$plus(s);
      if (o.w != null) s = rt.$pad(s, o.w, o.align, o.fill, o.zero, true);
      return s;
    },
    // The `{:#?}` / width options `$dbgSpec` hands the value's `$dbg`; nested values get none.
    $takeDbgSpec() {
      const o = rt.$dbgSpecO;
      rt.$dbgSpecO = undefined;
      return o;
    },
    // `f.pad(s)`: cut to the precision, then pad to the width (left-aligned by default).
    $fmtPad(f, s, cut) {
      const o = f.o;
      if (o && cut && o.p != null) s = rt.$truncChars(s, o.p);
      if (o && o.w != null) s = rt.$pad(s, o.w, o.align, o.fill, false, false);
      return rt.$write(f, s, false);
    },
    RefCell,
    // `c.borrow()` / `c.borrow_mut()` as a temporary: panics while a held borrow conflicts.
    $refBorrow(c, mut, location) {
      if (mut ? c.b !== 0 : c.b < 0) {
        throw new CarciniPanic(mut ? "RefCell already borrowed" : "RefCell already mutably borrowed", location);
      }
      return c;
    },
    // `let g = c.borrow_mut();`: the borrow is held until the returned release runs (the end of
    // the block, or `drop(g)`).
    $refHold(c, mut, location) {
      rt.$refBorrow(c, mut, location);
      c.b = mut ? -1 : c.b + 1;
      let held = true;
      return () => {
        if (held) c.b = mut ? 0 : c.b - 1;
        held = false;
      };
    },
    // `c.try_borrow()` / `c.try_borrow_mut()`: `Ok` of the value, or the `Err` a held borrow makes.
    $tryBorrow(c, mut) {
      if (mut ? c.b !== 0 : c.b < 0) return rt.Err(new ParseError(mut ? "BorrowMutError" : "BorrowError", ""));
      return rt.Ok(c.v);
    },
    $cellReplace(c, v) {
      const old = c.v;
      c.v = v;
      return old;
    },
    // Result.
    Ok: (v) => new Res(0, v),
    Err: (e) => new Res(1, e),
    $dbgRes(r, tf, ef) {
      return r.$tag ? `Err(${ef(r[0])})` : `Ok(${tf(r[0])})`;
    },
    $resUnwrap(r, ef, location) {
      if (r.$tag) throw new CarciniPanic(`called \`Result::unwrap()\` on an \`Err\` value: ${ef(r[0])}`, location);
      return r[0];
    },
    $resExpect(r, msg, ef, location) {
      if (r.$tag) throw new CarciniPanic(`${msg}: ${ef(r[0])}`, location);
      return r[0];
    },
    $resUnwrapErr(r, tf, location) {
      if (!r.$tag) throw new CarciniPanic(`called \`Result::unwrap_err()\` on an \`Ok\` value: ${tf(r[0])}`, location);
      return r[0];
    },
    $resExpectErr(r, msg, tf, location) {
      if (!r.$tag) throw new CarciniPanic(`${msg}: ${tf(r[0])}`, location);
      return r[0];
    },
    $resOr(r, d) {
      return r.$tag ? d : r[0];
    },
    $resOrElse(r, f) {
      return r.$tag ? f(r[0]) : r[0];
    },
    // `r.as_mut()` unwrapped, of a number: `Ok` of a slot over the payload, which stays in `r`.
    $resSlot(r) {
      if (r.$tag) return r;
      return new Res(
        0,
        rt.$cell(
          () => r[0],
          (v) => {
            r[0] = v;
          },
        ),
      );
    },
    $resOk(r) {
      return r.$tag ? null : r[0];
    },
    $resErr(r) {
      return r.$tag ? r[0] : null;
    },
    $resMap(r, f) {
      return r.$tag ? r : new Res(0, f(r[0]));
    },
    $resMapErr(r, f) {
      return r.$tag ? new Res(1, f(r[0])) : r;
    },
    $resAndThen(r, f) {
      return r.$tag ? r : f(r[0]);
    },
    $resOrElseRes(r, f) {
      return r.$tag ? f(r[0]) : r;
    },
    // `r.or(other)` / `r.and(other)`.
    $resOr2(r, o) {
      return r.$tag ? o : r;
    },
    $resAnd2(r, o) {
      return r.$tag ? r : o;
    },
    $resIsOkAnd(r, f) {
      return !r.$tag && f(r[0]);
    },
    $resIsErrAnd(r, f) {
      return r.$tag === 1 && f(r[0]);
    },
    $resMapOr(r, d, f) {
      return r.$tag ? d : f(r[0]);
    },
    $resMapOrElse(r, d, f) {
      return r.$tag ? d(r[0]) : f(r[0]);
    },
    $okOr(x, e) {
      return x == null ? new Res(1, e) : new Res(0, x);
    },
    $okOrElse(x, f) {
      return x == null ? new Res(1, f()) : new Res(0, x);
    },
    // `str::parse`, following std's rules: an optional sign (`-` only for signed types), then
    // ASCII digits; no whitespace.
    $parseInt(s, min, max) {
      const err = (kind) => new Res(1, new ParseError("ParseIntError", kind));
      if (s === "") return err("Empty");
      let body = s;
      let neg = false;
      if (body[0] === "+" || body[0] === "-") {
        neg = body[0] === "-";
        body = body.slice(1);
        if (neg && min >= 0) return err("InvalidDigit");
      }
      if (body === "" || !/^[0-9]+$/.test(body)) return err("InvalidDigit");
      const v = BigInt(neg ? "-" + body : body);
      if (v > BigInt(max)) return err("PosOverflow");
      if (v < BigInt(min)) return err("NegOverflow");
      return new Res(0, Number(v));
    },
    // `i32::from_str_radix(s, 16)`: digits up to the radix (either case), an optional sign.
    // `u128::from_str_radix(s, 16)`: a BigInt.
    $fromStrRadixBig(s, radix, signed, bits) {
      const B = BigInt(bits);
      const min = signed ? -(1n << (B - 1n)) : 0n;
      const max = signed ? (1n << (B - 1n)) - 1n : (1n << B) - 1n;
      const r = rt.$fromStrRadix(s, radix, min, max, true);
      return r;
    },
    $fromStrRadix(s, radix, min, max, big = false) {
      const err = (kind) => new Res(1, new ParseError("ParseIntError", kind));
      if (s === "") return err("Empty");
      let body = s;
      let neg = false;
      if (body[0] === "+" || body[0] === "-") {
        neg = body[0] === "-";
        body = body.slice(1);
        if (neg && min >= 0) return err("InvalidDigit");
      }
      if (body === "") return err("InvalidDigit");
      let v = 0n;
      for (const c of body) {
        const d = /^[0-9a-zA-Z]$/.test(c) ? parseInt(c, 36) : 99;
        if (d >= radix) return err("InvalidDigit");
        v = v * BigInt(radix) + BigInt(d);
      }
      if (neg) v = -v;
      if (v > BigInt(max)) return err("PosOverflow");
      if (v < BigInt(min)) return err("NegOverflow");
      return new Res(0, big ? v : Number(v));
    },
    // `t.as_ref()` with an impl's `T: AsRef<[u8]>`: a string's UTF-8 bytes, else the bytes as they are.
    $asRefBytes(v) {
      return typeof v === "string" ? rt.$utf8(v) : rt.$asRefAny(v);
    },
    // `t.as_ref()` with a function's own `T: AsRef<X>` that stayed generic: a string or array as
    // it is, else your type's `as_ref` (or `borrow` / `as_mut`).
    $asRefAny(v) {
      if (v == null || typeof v !== "object" || Array.isArray(v)) return v;
      for (const k of ["AsRef$as_ref", "as_ref", "Borrow$borrow", "borrow", "AsMut$as_mut", "as_mut"]) {
        if (typeof v[k] === "function") return v[k]();
      }
      return v;
    },
    // `s.as_bytes()`: UTF-8.
    $utf8(s) {
      const info = strInfo(s);
      if (!info.ascii) return Array.from(strBytes(info));
      const a = new Array(s.length);
      for (let i = 0; i < s.length; i++) a[i] = s.charCodeAt(i);
      return a;
    },
    // (`owned`: `String::from_utf8`, whose error is a `FromUtf8Error` holding the bytes.)
    $fromUtf8(bytes, owned) {
      try {
        return new Res(0, new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(Uint8Array.from(bytes)));
      } catch {
        return new Res(1, new Utf8Error(bytes, owned));
      }
    },
    $fromUtf8Lossy(bytes) {
      return new TextDecoder("utf-8", { ignoreBOM: true }).decode(Uint8Array.from(bytes));
    },
    // `String::from_utf8_lossy` as a `Cow<str>`: `mk(owned, s)` builds `Owned` when a byte was replaced.
    $fromUtf8LossyCow(bytes, mk) {
      const u = Uint8Array.from(bytes);
      try {
        return mk(false, new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(u));
      } catch {
        return mk(true, new TextDecoder("utf-8", { ignoreBOM: true }).decode(u));
      }
    },
    $parseFloat(s) {
      const err = (kind) => new Res(1, new ParseError("ParseFloatError", kind));
      if (s === "") return err("Empty");
      if (!/^[+-]?(inf|infinity|nan|([0-9]+\.?[0-9]*|\.[0-9]+)([eE][+-]?[0-9]+)?)$/i.test(s)) return err("Invalid");
      const neg = s[0] === "-";
      const body = s.replace(/^[+-]/, "").toLowerCase();
      if (body === "inf" || body === "infinity") return new Res(0, neg ? -Infinity : Infinity);
      if (body === "nan") return new Res(0, NaN);
      return new Res(0, Number(s));
    },
    $parseBool(s) {
      if (s === "true") return new Res(0, true);
      if (s === "false") return new Res(0, false);
      return new Res(1, new ParseError("ParseBoolError", ""));
    },
    $parseChar(s) {
      const cs = Array.from(s);
      if (cs.length === 1) return new Res(0, cs[0]);
      return new Res(1, new ParseError("ParseCharError", cs.length ? "TooManyChars" : "EmptyString"));
    },

    // `&v[lo..hi]` (hi null for `lo..`): a copy, with core's bounds checks and messages.
    $slice(v, lo, hi, inclusive, location) {
      const n = v.length;
      if (hi === null) {
        if (uz(lo) > n) throw new CarciniPanic(`range start index ${usz(lo)} out of range for slice of length ${n}`, location);
        return v.slice(lo);
      }
      const end = inclusive ? hi + 1 : hi;
      if (uz(lo) > uz(end)) throw new CarciniPanic(`slice index starts at ${usz(lo)} but ends at ${usz(end)}`, location);
      if (uz(end) > n) throw new CarciniPanic(`range end index ${usz(hi)} out of range for slice of length ${n}`, location);
      return v.slice(lo, end);
    },
    // `&mut v[lo..hi]`: a view of that part of `v` (a Proxy), so writes, sorts and swaps through it
    // reach `v`. Bounds checks as `$slice`.
    $sliceMut(v, lo, hi, inclusive, location) {
      const n = v.length;
      const end = hi === null ? n : inclusive ? hi + 1 : hi;
      if (hi === null && uz(lo) > n) throw new CarciniPanic(`range start index ${usz(lo)} out of range for slice of length ${n}`, location);
      if (uz(lo) > uz(end)) throw new CarciniPanic(`slice index starts at ${usz(lo)} but ends at ${usz(end)}`, location);
      if (uz(end) > n) throw new CarciniPanic(`range end index ${usz(hi)} out of range for slice of length ${n}`, location);
      // A view of a view is a view of its base; a deque's contents are its backing array.
      const base = v[VIEW];
      if (base !== undefined) return sliceView(base.v, base.lo + lo, end - lo);
      return sliceView(arr(v), lo, end - lo);
    },
    // `v.get(lo..hi)` / `v.get_mut(lo..hi)` (hi null for `lo..`): the slice (a view for
    // `get_mut`), or `None` (null) when the range doesn't fit.
    $getRange(v, lo, hi, inclusive, mutable) {
      const n = v.length;
      const end = hi === null ? n : inclusive ? hi + 1 : hi;
      if (lo > end || end > n) return null;
      return mutable ? this.$sliceMut(v, lo, hi, inclusive, "<std>") : v.slice(lo, end);
    },
    // `v.get(r)` with a range value (`get_mut` too, a view, with `r` of an `R: SliceIndex<[T],
    // Output = [T]>`).
    $getRangeBy(v, r, mutable = false) {
      if (!(r instanceof Iter && r.it instanceof RangeIt)) return null;
      const it = r.it;
      return this.$getRange(v, it.i, it.hi, it.incl, mutable);
    },
    // `v.split_at_mut(mid)`: views of both halves.
    $splitAtMut(v, mid, location) {
      if (mid > v.length) throw new CarciniPanic("mid > len", location);
      return [this.$sliceMut(v, 0, mid, false, location), this.$sliceMut(v, mid, null, false, location)];
    },
    // `&s[lo..hi]` with UTF-8 byte offsets, panicking like `str` indexing does.
    $strSlice(s, lo, hi, inclusive, location) {
      // ASCII: byte offsets are UTF-16 offsets.
      if (strInfo(s).ascii) {
        const len = s.length;
        const end = hi === null ? len : inclusive ? hi + 1 : hi;
        if (uz(lo) > len) throw new CarciniPanic(`start byte index ${usz(lo)} is out of bounds for string of length ${len}`, location);
        if (uz(end) > len) throw new CarciniPanic(`end byte index ${usz(end)} is out of bounds for string of length ${len}`, location);
        if (uz(lo) > uz(end)) throw new CarciniPanic(`byte range starts at ${usz(lo)} but ends at ${usz(end)}`, location);
        return s.slice(lo, end);
      }
      // UTF-8 offset of each code point, and the matching UTF-16 offset.
      const bytes = [];
      const units = [];
      const chars = [];
      let b = 0;
      let u = 0;
      for (const c of s) {
        bytes.push(b);
        units.push(u);
        chars.push(c);
        const cp = c.codePointAt(0);
        b += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
        u += c.length;
      }
      const len = b;
      const end = hi === null ? len : inclusive ? hi + 1 : hi;
      const fail = (msg) => {
        throw new CarciniPanic(msg, location);
      };
      if (uz(lo) > len) fail(`start byte index ${usz(lo)} is out of bounds for string of length ${len}`);
      if (uz(end) > len) fail(`end byte index ${usz(end)} is out of bounds for string of length ${len}`);
      if (uz(lo) > uz(end)) fail(`byte range starts at ${usz(lo)} but ends at ${usz(end)}`);
      const unit = (byte) => {
        if (byte === len) return u;
        const i = bytes.indexOf(byte);
        return i < 0 ? -1 : units[i];
      };
      for (const [which, at] of [["start", lo], ["end", end]]) {
        if (unit(at) < 0) {
          const i = bytes.findIndex((x, k) => x < at && (k + 1 === bytes.length ? len : bytes[k + 1]) > at);
          const next = i + 1 < bytes.length ? bytes[i + 1] : len;
          fail(
            `${which} byte index ${at} is not a char boundary; it is inside ${rt.$dbgChar(chars[i])} (bytes ${bytes[i]}..${next} of string)`,
          );
        }
      }
      return s.slice(unit(lo), unit(end));
    },
    // ---- std surface: strings
    // A `[char]` pattern as the predicate the pattern helpers below take.
    $charPat(cs) {
      return (c) => cs.includes(c);
    },
    // A string pattern as a predicate over one char, or null for a `&str` pattern.
    $strFind(s, p, rev) {
      let at;
      if (typeof p === "function") {
        const units = [];
        let u = 0;
        for (const c of s) {
          if (p(c)) units.push(u);
          u += c.length;
        }
        at = units.length ? (rev ? units[units.length - 1] : units[0]) : -1;
      } else {
        at = rev ? s.lastIndexOf(p) : s.indexOf(p);
      }
      return at < 0 ? null : strInfo(s).ascii ? at : utf8Len(s.slice(0, at));
    },
    // Where pattern `p` matches in `s`: [start, end] in UTF-16 units, first or last.
    $splitOnce(s, p, rev) {
      let at, len;
      if (typeof p === "function") {
        let u = 0;
        at = -1;
        for (const c of s) {
          if (p(c) && (rev || at < 0)) {
            at = u;
            len = c.length;
          }
          u += c.length;
        }
      } else {
        at = rev ? s.lastIndexOf(p) : s.indexOf(p);
        len = p.length;
      }
      return at < 0 ? null : [s.slice(0, at), s.slice(at + len)];
    },
    $stripPrefix(s, p) {
      if (typeof p === "function") {
        const c = Array.from(s)[0];
        return c !== undefined && p(c) ? s.slice(c.length) : null;
      }
      return s.startsWith(p) ? s.slice(p.length) : null;
    },
    $stripSuffix(s, p) {
      if (typeof p === "function") {
        const cs = Array.from(s);
        const c = cs[cs.length - 1];
        return c !== undefined && p(c) ? s.slice(0, s.length - c.length) : null;
      }
      return s.endsWith(p) ? s.slice(0, s.length - p.length) : null;
    },
    $trimMatches(s, p, start, end) {
      if (typeof p === "function" || Array.from(p).length === 1) {
        const test = typeof p === "function" ? p : (c) => c === p;
        const cs = Array.from(s);
        let i = 0;
        let j = cs.length;
        if (start) while (i < j && test(cs[i])) i++;
        if (end) while (j > i && test(cs[j - 1])) j--;
        return cs.slice(i, j).join("");
      }
      if (p === "") return s;
      if (start) while (s.startsWith(p)) s = s.slice(p.length);
      if (end) while (s.endsWith(p)) s = s.slice(0, s.length - p.length);
      return s;
    },
    $strContains(s, p) {
      return typeof p === "function" ? Array.from(s).some(p) : s.includes(p);
    },
    $strStartsWith(s, p) {
      return rt.$stripPrefix(s, p) !== null;
    },
    $strEndsWith(s, p) {
      return rt.$stripSuffix(s, p) !== null;
    },
    // `replace` (n = Infinity) / `replacen`.
    $strReplace(s, p, to, n) {
      let out = "";
      let count = 0;
      if (typeof p === "function") {
        for (const c of s) {
          if (count < n && p(c)) {
            out += to;
            count++;
          } else out += c;
        }
        return out;
      }
      if (p === "") {
        // Rust inserts `to` between every char (and at both ends).
        const cs = Array.from(s);
        for (let i = 0; i <= cs.length; i++) {
          if (count < n) {
            out += to;
            count++;
          }
          if (i < cs.length) out += cs[i];
        }
        return out;
      }
      let i = 0;
      while (count < n) {
        const at = s.indexOf(p, i);
        if (at < 0) break;
        out += s.slice(i, at) + to;
        i = at + p.length;
        count++;
      }
      return out + s.slice(i);
    },
    $charIndices(s) {
      return Iter.of(function* () {
        let b = 0;
        for (const c of s) {
          yield [b, c];
          const cp = c.codePointAt(0);
          b += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
        }
      });
    },
    $bytes(s) {
      // (An `ArrayIt`, so rand's `iter.choose` sees its exact length.)
      const b = Array.from(new TextEncoder().encode(s));
      return new Iter(new ArrayIt(b, 0, b.length));
    },
    // The pieces between matches of `p`, left to right.
    $strPieces(s, p) {
      if (typeof p !== "function") return s.split(p);
      const out = [];
      let cur = "";
      for (const c of s) {
        if (p(c)) {
          out.push(cur);
          cur = "";
        } else cur += c;
      }
      out.push(cur);
      return out;
    },
    $rsplit(s, p) {
      return new Iter(rt.$strPieces(s, p).reverse()[Symbol.iterator]());
    },
    $splitTerminator(s, p) {
      const parts = rt.$strPieces(s, p);
      if (parts.length && parts[parts.length - 1] === "") parts.pop();
      return new Iter(parts[Symbol.iterator]());
    },
    $strMatches(s, p) {
      const out = [];
      if (typeof p === "function") {
        for (const c of s) if (p(c)) out.push(c);
      } else if (p !== "") {
        let i = 0;
        for (;;) {
          const at = s.indexOf(p, i);
          if (at < 0) break;
          out.push(p);
          i = at + p.length;
        }
      }
      return new Iter(out[Symbol.iterator]());
    },
    // `splitn` / `rsplitn`: at most n pieces; the last holds the rest of the string.
    $splitn(s, n, p, rev) {
      const parts = rt.$strPieces(s, p);
      if (n === 0) return new Iter([][Symbol.iterator]());
      if (parts.length <= n) return new Iter((rev ? parts.reverse() : parts)[Symbol.iterator]());
      const sep = typeof p === "function" ? null : p;
      if (sep === null) {
        // Closure patterns: rebuild the rest from the original string.
        const cs = Array.from(s);
        const out = [];
        let cur = "";
        let i = rev ? cs.length - 1 : 0;
        const step = rev ? -1 : 1;
        while (rev ? i >= 0 : i < cs.length) {
          if (out.length === n - 1) {
            cur = rev ? cs.slice(0, i + 1).join("") : cs.slice(i).join("");
            break;
          }
          if (p(cs[i])) {
            out.push(cur);
            cur = "";
          } else cur = rev ? cs[i] + cur : cur + cs[i];
          i += step;
        }
        out.push(cur);
        return new Iter(out[Symbol.iterator]());
      }
      const out = rev ? parts.slice(parts.length - n + 1).reverse() : parts.slice(0, n - 1);
      const rest = rev ? parts.slice(0, parts.length - n + 1).join(sep) : parts.slice(n - 1).join(sep);
      out.push(rest);
      return new Iter(out[Symbol.iterator]());
    },
    $eqIgnoreAsciiCase(a, b) {
      return rt.$asciiLower(a) === rt.$asciiLower(b);
    },
    $isCharBoundary(s, i) {
      if (i === 0) return true;
      const info = strInfo(s);
      if (info.ascii) return i <= s.length;
      if (s.length >= strInfoMin) {
        // Not a UTF-8 continuation byte (0b10xxxxxx).
        const bytes = strBytes(info);
        return i === bytes.length || (i < bytes.length && (bytes[i] & 0xc0) !== 0x80);
      }
      let b = 0;
      for (const c of s) {
        if (b === i) return true;
        if (b > i) return false;
        const cp = c.codePointAt(0);
        b += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
      }
      return b === i;
    },
    // The UTF-16 offset of byte offset `i`, or -1 if it isn't on a char boundary.
    $unitOf(s, i) {
      if (strInfo(s).ascii) return i <= s.length ? i : -1;
      let b = 0;
      let u = 0;
      for (const c of s) {
        if (b === i) return u;
        if (b > i) return -1;
        const cp = c.codePointAt(0);
        b += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
        u += c.length;
      }
      return b === i ? u : -1;
    },
    $strInsert(s, i, x, location) {
      const u = rt.$unitOf(s, i);
      if (u < 0) throw new CarciniPanic("assertion failed: self.is_char_boundary(idx)", location);
      return s.slice(0, u) + x + s.slice(u);
    },
    $strTruncate(s, n, location) {
      if (n >= rt.$utf8len(s)) return s;
      const u = rt.$unitOf(s, n);
      if (u < 0) throw new CarciniPanic("assertion failed: self.is_char_boundary(new_len)", location);
      return s.slice(0, u);
    },
    $strPop(s) {
      const cs = Array.from(s);
      if (!cs.length) return [null, s];
      const c = cs.pop();
      return [c, s.slice(0, s.length - c.length)];
    },
    $strRemove(s, i, location) {
      const u = rt.$unitOf(s, i);
      if (i >= rt.$utf8len(s)) throw new CarciniPanic("cannot remove a char from the end of a string", location);
      if (u < 0) throw new CarciniPanic("assertion failed: self.is_char_boundary(idx)", location);
      const c = String.fromCodePoint(s.codePointAt(u));
      return [c, s.slice(0, u) + s.slice(u + c.length)];
    },

    // `s.retain(f)`: the chars `f` keeps.
    $strRetain(s, f) {
      let out = "";
      for (const c of s) if (f(c)) out += c;
      return out;
    },
    // `s.replace_range(range, x)`, with slicing's panics.
    $strReplaceRange(s, lo, hi, inclusive, x, location) {
      rt.$strSlice(s, lo, hi, inclusive, location);
      const end = hi === null ? null : inclusive ? hi + 1 : hi;
      return rt.$strSlice(s, 0, lo, false, location) + x + (end === null ? "" : rt.$strSlice(s, end, null, false, location));
    },
    // `s.drain(range)`: [the range's chars, the string without them].
    $strDrain(s, lo, hi, inclusive, location) {
      const mid = rt.$strSlice(s, lo, hi, inclusive, location);
      const end = hi === null ? null : inclusive ? hi + 1 : hi;
      const rest = rt.$strSlice(s, 0, lo, false, location) + (end === null ? "" : rt.$strSlice(s, end, null, false, location));
      return [new Iter(Array.from(mid)[Symbol.iterator]()), rest];
    },
    // `s.split_off(at)`: [the tail, the head].
    $strSplitOff(s, at, location) {
      const u = rt.$unitOf(s, at);
      if (u < 0) throw new CarciniPanic("assertion failed: self.is_char_boundary(at)", location);
      return [s.slice(u), s.slice(0, u)];
    },
    // `s.match_indices(p)` / `rmatch_indices(p)`: (byte offset, matched text), non-overlapping.
    $matchIndices(s, p, rev) {
      const out = [];
      let u = 0;
      let b = 0;
      const bytesTo = (to) => {
        // Advance the byte count from UTF-16 offset `u` to `to`.
        b += utf8Len(s.slice(u, to));
        u = to;
        return b;
      };
      if (typeof p === "function") {
        for (const c of s) {
          if (p(c)) out.push([bytesTo(u), c]);
          bytesTo(u + c.length);
        }
      } else if (p === "") {
        for (const c of s) {
          out.push([bytesTo(u), ""]);
          bytesTo(u + c.length);
        }
        out.push([bytesTo(s.length), ""]);
      } else if (rev) {
        // From the end, as std's searcher does (matters for overlapping patterns like "aa").
        const at = [];
        let i = s.length;
        while (i >= p.length) {
          const k = s.lastIndexOf(p, i - p.length);
          if (k < 0) break;
          at.push(k);
          i = k;
        }
        for (const k of at.reverse()) out.push([bytesTo(k), p]);
      } else {
        let i = 0;
        for (;;) {
          const k = s.indexOf(p, i);
          if (k < 0) break;
          out.push([bytesTo(k), p]);
          i = k + p.length;
        }
      }
      return new Iter((rev ? out.reverse() : out)[Symbol.iterator]());
    },
    // `s.split_inclusive(p)`: the pieces, each ending with its match; no empty last piece.
    $splitInclusive(s, p) {
      const out = [];
      let cur = "";
      if (typeof p === "function") {
        for (const c of s) {
          cur += c;
          if (p(c)) {
            out.push(cur);
            cur = "";
          }
        }
      } else if (p === "") {
        for (const c of s) out.push(c);
      } else {
        let i = 0;
        for (;;) {
          const k = s.indexOf(p, i);
          if (k < 0) break;
          out.push(s.slice(i, k + p.length));
          i = k + p.length;
        }
        cur = s.slice(i);
      }
      if (cur !== "") out.push(cur);
      return new Iter(out[Symbol.iterator]());
    },
    $splitAsciiWhitespace(s) {
      return new Iter(s.split(/[ \t\n\f\r]+/).filter((w) => w !== "")[Symbol.iterator]());
    },
    $encodeUtf16(s) {
      return Iter.of(function* () {
        for (let i = 0; i < s.length; i++) yield s.charCodeAt(i);
      });
    },
    // `s.escape_debug()` / `escape_default()` / `escape_unicode()`, as a string. (Debug escapes
    // grapheme extenders only at the start.)
    $strEscape(s, how) {
      let out = "";
      let first = true;
      for (const c of s) {
        out += how === "debug" && !first && /^\p{Grapheme_Extend}$/u.test(c) ? c : rt.$escapeChar(c, how);
        first = false;
      }
      return out;
    },
    // `char::decode_utf16(units)`: `Ok` of each character, `Err` of each unpaired surrogate (a
    // high one's next unit is read again).
    $decodeUtf16(units) {
      const it = rt.$iter(units)[Symbol.iterator]();
      return Iter.of(function* () {
        let held = null;
        for (;;) {
          let u;
          if (held !== null) {
            u = held;
            held = null;
          } else {
            const r = it.next();
            if (r.done) return;
            u = r.value;
          }
          if (u < 0xd800 || u > 0xdfff) yield new Res(0, String.fromCharCode(u));
          else if (u >= 0xdc00) yield new Res(1, new DecodeUtf16Error(u));
          else {
            const r = it.next();
            if (r.done) {
              yield new Res(1, new DecodeUtf16Error(u));
              return;
            }
            const lo = r.value;
            if (lo >= 0xdc00 && lo <= 0xdfff) yield new Res(0, String.fromCharCode(u, lo));
            else {
              held = lo;
              yield new Res(1, new DecodeUtf16Error(u));
            }
          }
        }
      });
    },
    // `String::from_utf16(&units)`: an error on a lone surrogate.
    $fromUtf16(units) {
      for (let i = 0; i < units.length; i++) {
        const u = units[i];
        if (u >= 0xd800 && u <= 0xdbff && i + 1 < units.length && units[i + 1] >= 0xdc00 && units[i + 1] <= 0xdfff) i++;
        else if (u >= 0xd800 && u <= 0xdfff) return new Res(1, new ParseError("FromUtf16Error", "LoneSurrogate"));
      }
      return new Res(0, rt.$fromUtf16Lossy(units));
    },
    $fromUtf16Lossy(units) {
      let out = "";
      for (let i = 0; i < units.length; i++) {
        const u = units[i];
        if (u >= 0xd800 && u <= 0xdbff && i + 1 < units.length && units[i + 1] >= 0xdc00 && units[i + 1] <= 0xdfff) {
          out += String.fromCharCode(u, units[i + 1]);
          i++;
        } else out += u >= 0xd800 && u <= 0xdfff ? "�" : String.fromCharCode(u);
      }
      return out;
    },


    // ---- std surface: numbers
    $checked(r, min, max) {
      return Number.isFinite(r) && r >= min && r <= max ? r : null;
    },
    $checkedDiv(a, b) {
      return b === 0 ? NaN : Math.trunc(a / b);
    },
    $checkedRem(a, b) {
      return b === 0 ? NaN : a % b;
    },
    $saturate(r, min, max) {
      return r < min ? min : r > max ? max : r;
    },
    // Bits of `x` as a two's-complement integer of `bits` width.
    $bitsOf(x, bits) {
      return BigInt.asUintN(bits, BigInt(Math.trunc(x)));
    },
    $countOnes(x, bits) {
      let v = rt.$bitsOf(x, bits);
      let n = 0;
      while (v) {
        n += Number(v & 1n);
        v >>= 1n;
      }
      return n;
    },
    $countZeros(x, bits) {
      return bits - rt.$countOnes(x, bits);
    },
    $leadingZeros(x, bits) {
      const v = rt.$bitsOf(x, bits);
      return v === 0n ? bits : bits - v.toString(2).length;
    },
    $leadingOnes(x, bits) {
      const s = rt.$bitsOf(x, bits).toString(2);
      if (s.length < bits) return 0;
      const z = s.indexOf("0");
      return z < 0 ? bits : z;
    },
    $trailingOnes(x, bits) {
      let v = rt.$bitsOf(x, bits);
      let n = 0;
      while (v & 1n) {
        v >>= 1n;
        n++;
      }
      return n;
    },
    $trailingZeros(x, bits) {
      let v = rt.$bitsOf(x, bits);
      if (v === 0n) return bits;
      let n = 0;
      while (!(v & 1n)) {
        v >>= 1n;
        n++;
      }
      return n;
    },
    $isPowerOfTwo(x) {
      return x > 0 && rt.$countOnes(x, 64) === 1;
    },
    // `f64::total_cmp`: -0 < +0, and NaN after everything.
    $totalCmp(a, b) {
      const key = (x) => (Number.isNaN(x) ? [2, 0] : [1, Object.is(x, -0) ? -Number.MIN_VALUE / 2 : x]);
      const [ka, va] = key(a);
      const [kb, vb] = key(b);
      if (ka !== kb) return ka < kb ? -1 : 1;
      if (Object.is(a, -0) && Object.is(b, 0)) return -1;
      if (Object.is(a, 0) && Object.is(b, -0)) return 1;
      return va < vb ? -1 : va > vb ? 1 : 0;
    },
    $fromDigit(d, radix) {
      if (radix > 36) throw new CarciniPanic("from_digit: radix is too high (maximum 36)", "<std>");
      return d < radix ? d.toString(radix) : null;
    },
    $fromU32(n) {
      return n > 0x10ffff || (n >= 0xd800 && n <= 0xdfff) ? null : String.fromCodePoint(n);
    },

    // ---- std surface: Vec
    // std's binary search: `f` compares an element with the target.
    $binarySearchBy(v, f) {
      v = arr(v);
      let size = v.length;
      if (size === 0) return new Res(1, 0);
      let base = 0;
      while (size > 1) {
        const half = size >> 1;
        const mid = base + half;
        if (f(v[mid]) <= 0) base = mid;
        size -= half;
      }
      const c = f(v[base]);
      return c === 0 ? new Res(0, base) : new Res(1, base + (c < 0 ? 1 : 0));
    },
    $splitAt(v, n, location) {
      if (n > v.length) throw new CarciniPanic("mid > len", location);
      return [v.slice(0, n), v.slice(n)];
    },
    $vecStartsWith(v, p) {
      v = arr(v);
      return p.length <= v.length && p.every((x, i) => eq(x, v[i]));
    },
    $vecEndsWith(v, p) {
      v = arr(v);
      const off = v.length - p.length;
      return off >= 0 && p.every((x, i) => eq(x, v[off + i]));
    },
    $vecRepeatAll(v, n) {
      const out = [];
      for (let i = 0; i < n; i++) for (const x of v) out.push(clone(x));
      return out;
    },
    $isSorted(v) {
      v = arr(v);
      for (let i = 1; i < v.length; i++) if (!(cmp(v[i - 1], v[i]) <= 0)) return false;
      return true;
    },
    $drain(v, lo, hi, inclusive, location) {
      const out = rt.$slice(v, lo, hi, inclusive, location);
      v.splice(lo, out.length);
      return new Iter(out[Symbol.iterator]());
    },
    $splitOff(v, at, location) {
      if (uz(at) > v.length) {
        throw new CarciniPanic(`\`at\` split index (is ${usz(at)}) should be <= len (is ${v.length})`, location);
      }
      const out = v.splice(at);
      return v instanceof Deque ? Deque.from(out) : out;
    },
    $append(v, other) {
      for (const x of other) v.push(x);
      other.length = 0;
    },
    $fill(v, x) {
      v = arr(v);
      for (let i = 0; i < v.length; i++) v[i] = clone(x);
    },
    $copyFromSlice(v, src, location) {
      v = arr(v);
      if (src.length !== v.length) {
        throw new CarciniPanic(
          `source slice length (${src.length}) does not match destination slice length (${v.length})`,
          location,
        );
      }
      for (let i = 0; i < v.length; i++) v[i] = clone(src[i]);
    },
    // `d.range(lo..hi)` of a `VecDeque`, with slicing's panics.
    $dequeRange(d, lo, hi, inclusive, location) {
      return new Iter(rt.$slice(d.$arr(), lo, hi, inclusive, location)[Symbol.iterator]());
    },
    // `d.range_mut(r)` of numbers, strings or bools: slots over the elements in the range.
    $dequeRangeSlots(d, lo, hi, inclusive, location) {
      const n = rt.$slice(d.$arr(), lo, hi, inclusive, location).length;
      const start = lo ?? 0;
      const slots = [];
      for (let i = start; i < start + n; i++) slots.push(rt.$vecSlot(d, i));
      return new Iter(slots[Symbol.iterator]());
    },
    $rotate(v, k, left, location) {
      if (k > v.length) {
        const what = v instanceof Deque ? "n" : left ? "mid" : "k";
        throw new CarciniPanic(`assertion failed: ${what} <= self.len()`, location);
      }
      const n = left ? k : v.length - k;
      // (A view can't grow or shrink: rotate a copy and write it back.)
      if (v[VIEW] !== undefined) {
        const c = v.slice();
        rt.$writeBack(v, 0, c.slice(n).concat(c.slice(0, n)));
        return;
      }
      const moved = v.splice(0, n);
      for (const x of moved) v.push(x);
    },
    $swapRemove(v, i, location) {
      if (uz(i) >= v.length) {
        throw new CarciniPanic(`swap_remove index (is ${usz(i)}) should be < len (is ${v.length})`, location);
      }
      v = arr(v);
      const x = v[i];
      const last = v.pop();
      if (i < v.length) v[i] = last;
      return x;
    },

    // ---- std::mem on `&mut` parameters (objects shared with the caller)
    $swapContents(a, b) {
      if (Array.isArray(a) && Array.isArray(b)) {
        const t = a.splice(0, a.length, ...b);
        b.splice(0, b.length, ...t);
        return;
      }
      const t = Object.assign(Object.create(Object.getPrototypeOf(a)), a);
      rt.$replace(a, b);
      rt.$replace(b, t);
    },
    $replaceContents(a, value) {
      if (Array.isArray(a)) return a.splice(0, a.length, ...value);
      const old = Object.assign(Object.create(Object.getPrototypeOf(a)), a);
      rt.$replace(a, value);
      return old;
    },
    // A generic type's class with its type arguments' classes (`W::<f64>` as `T`): its consts that
    // read them (`const ZERO: Self = W(T::ZERO);`) read `this.$targs`.
    $tv(cls, targs) {
      const view = Object.create(cls);
      view.$targs = targs;
      return view;
    },
    // A struct's class with its const generic arguments (`Buf::<4>` as `T`, or for
    // `Default::default()`): its associated functions read them as `this.$cargs`.
    $cv(cls, args) {
      const view = Object.create(cls);
      view.$cargs = args;
      return view;
    },
    // A generic type's class passed for a type parameter (`go::<W<A>>()`): its associated
    // functions with the classes they take for the `impl`'s parameters filled in. `fns` maps a
    // function to its parameter count and its class arguments, `null` for the ones the caller
    // passes (the function's own type parameters'); the rest of the caller's arguments follow.
    $sv(cls, fns) {
      const view = Object.create(cls);
      for (const k of Object.keys(fns)) {
        const [n, ds] = fns[k];
        const f = cls[k];
        view[k] = function (...a) {
          const out = a.slice(0, n);
          let j = n;
          for (const d of ds) out.push(d === null ? a[j++] : d);
          return f.apply(this, out.concat(a.slice(j)));
        };
      }
      return view;
    },
    // A trait's default methods, added to an implementing class unless it defines its own.
    // A trait's default methods, unless the class defines its own; also as `Trait$name`, for
    // `Trait::name(&x)` calls.
    $mixin(cls, defaults, tr, statics) {
      const into = (target, from) => {
        for (const k of Object.getOwnPropertyNames(from)) {
          for (const name of tr ? [k, `${tr}$${k}`] : [k]) {
            // (A class's own `name` and `length` aren't its items: those may be replaced. Its
            // own constants (`static N = 5`) override a trait's default ones.)
            const own = Object.getOwnPropertyDescriptor(target, name);
            if (!own || (target === cls && (name === "name" || name === "length"))) {
              Object.defineProperty(target, name, Object.getOwnPropertyDescriptor(from, k));
            }
          }
        }
      };
      into(cls.prototype, defaults);
      // Default functions without `self`: on the class itself.
      if (statics) into(cls, statics);
    },
    // Impls of one trait for other instantiations of a class (`impl Get for W<u16>` next to
    // `impl Get for W<u8>`), whose methods are `name$1`, ..: each map (`{get: "get$1", twice:
    // "twice$1"}`) gives the default methods that impl inherits under its keys, called on a view
    // of `self` whose method names go to that impl's.
    $altMixin(cls, defaults, maps) {
      for (const map of maps) {
        for (const [name, key] of Object.entries(map)) {
          if (Object.prototype.hasOwnProperty.call(cls.prototype, key) || typeof defaults[name] !== "function") continue;
          const f = defaults[name];
          cls.prototype[key] = function (...a) {
            return f.call(rt.$altSelf(this, map), ...a);
          };
        }
      }
    },
    // The class of `W<u16>` passed for a type parameter where `W<u8>` has impls of the same
    // traits: `cls` reading the names in `map` (`T::make`, `T::ZERO`) as that impl's, and
    // `$dcallT` calling its methods.
    $altT(cls, map) {
      return new Proxy(cls, {
        get(t, k, r) {
          if (k === "$altMap") return map;
          return Reflect.get(t, Object.prototype.hasOwnProperty.call(map, k) ? map[k] : k, r);
        },
      });
    },
    $altSelf(x, map) {
      return new Proxy(x, {
        get(t, k) {
          // (`Self::K` in a default: `this.constructor.K`, that impl's.)
          if (k === "constructor") return rt.$altT(t.constructor, map);
          return Reflect.get(t, Object.prototype.hasOwnProperty.call(map, k) ? map[k] : k);
        },
      });
    },
    // Stand-ins for a built-in type's class, passed for `T::default()` and friends.
    $prims: {
      num: { default: () => 0, dbg: String },
      big: { default: () => 0n, dbg: String },
      str: { default: () => "", from_iter: (it) => rt.$iter(it).$collectString(), from_str: (s) => new Res(0, s), dbg: (s) => rt.$dbgStr(s) },
      bool: { default: () => false, from_str: (s) => rt.$parseBool(s), dbg: String },
      char: { default: () => "\0", from_str: (s) => rt.$parseChar(s), dbg: (c) => rt.$dbgChar(c) },
      vec: { default: () => [], from_iter: (it) => Array.from(it), vec: true },
      option: { default: () => null, opt: true },
      refcell: { refcell: true },
      unit: { default: () => undefined },
      // (Collections: `C::default()`, and `collect()` into a `C: FromIterator<T>`.)
      ...Object.fromEntries(
        ["Map", "Set", "Deque", "BTreeMap", "BTreeSet", "IndexMap", "IndexSet", "Heap"].map((k) => {
          const from_iter = (it) => rt.$iter(it)[`$collect${k}`]();
          return [k, { default: () => from_iter([]), from_iter }];
        }),
      ),
    },
    // A fixed-size array's class (`[u8; 4]`): a `Vec`'s, whose `default()` has `n` elements.
    $arrT(n, elem) {
      const d = elem === undefined ? rt.$prims.vec : rt.$withElem(rt.$prims.vec, elem);
      return { ...d, len: n, default: () => Array.from({ length: n }, () => elem?.default?.()) };
    },
    // A `Vec<T>`'s or `Option<T>`'s class with `T`'s (`impl<T> S<Vec<T>>` reads it as `.elem`).
    $withElem(prim, elem) {
      return { ...prim, elem };
    },
    // The built-in class a wrapped one (`$withStatics`) stands for, for identity checks.
    $p(d) {
      return d?.$prim ?? d;
    },
    // A built-in type's class with the associated functions and consts of your trait impls for
    // it (`ext`: `impl Array for [T; 4]`, `impl Kind for String`), for `A::size()`.
    $withStatics(d, ext) {
      const o = { ...d };
      o.$prim = rt.$p(d);
      for (const k of Object.getOwnPropertyNames(ext)) {
        if (k === "prototype" || ((k === "name" || k === "length") && typeof ext[k] !== "function")) continue;
        const desc = Object.getOwnPropertyDescriptor(ext, k);
        if (!desc.get && typeof desc.value === "function") o[k] = ext[k].bind(ext);
        // (Associated consts, `T::SIZE`: read off the impl class, with this class as `this`, so
        // a const of `impl<T> Tr for Vec<T>` reads `T`'s class as `this.elem`.)
        else if (k[0] !== "$")
          Object.defineProperty(o, k, {
            get: () => (desc.get ? desc.get.call(o) : ext[k]),
            enumerable: true,
            configurable: true,
          });
      }
      return o;
    },
    // A reference's (or box's) class passed for a `T` (`g(&x)` for `fn g<T: Tr>(t: T)`), whose
    // trait has an impl for `&T` that does more than `T`'s: `wrap` is `ref`, `refmut` or `box`,
    // `elem` the referent's class. Its associated functions are the `&T` impl's (handed the
    // referent's class where `$wrapReg` says), else the referent's.
    $wrapT(regs, kind, inner) {
      const o = Object.create(inner ?? null);
      o.wrap = kind;
      o.elem = inner;
      for (const { cls, statics } of regs.wraps?.[kind] ?? []) {
        for (const [k, n] of Object.entries(statics)) {
          o[k] = (...a) => {
            // (An impl for a concrete box, `impl Tr for Box<str>`: takes no class.)
            if (n < 0) return cls[k](...a);
            const out = a.slice(0, n);
            out.push(inner);
            return cls[k](...out);
          };
        }
      }
      return o;
    },
    $wrapReg(regs, kind, cls, statics) {
      ((regs.wraps ??= {})[kind] ??= []).push({ cls, statics: statics ?? {} });
    },
    // `x.f()` through a reference's class: the `&T` impl's method, handed the referent's class
    // (`(**self).f()` in it goes by that), else the referent's impl.
    $wrapCall(regs, cls, x, name, args) {
      const w = (regs.wraps?.[cls.wrap] ?? []).find((r) => typeof r.cls.prototype[name] === "function");
      if (w) return rt.$callElem(cls.elem, w.cls.prototype[name], x, ...args);
      // (`impl Tr for &A` next to `impl Tr for A`: the struct's own `m$ref`.)
      if (x !== null && typeof x === "object" && typeof x[`${name}$${cls.wrap}`] === "function") {
        return x[`${name}$${cls.wrap}`](...args);
      }
      // (`impl Inv for &f32` next to `impl Inv for f32`: the referent's class's `inv$ref`.)
      const kind = cls.elem?.kind;
      const r = (regs.kinds[Array.isArray(x) ? "array" : typeof x] ?? []).find(
        (r) => typeof r.cls.prototype[`${name}$${cls.wrap}`] === "function" && (kind === undefined || r.cls.name === "$ext$" + kind),
      );
      if (r) return r.cls.prototype[`${name}$${cls.wrap}`].call(x, ...args);
      return rt.$dcallT(regs, cls.elem, x, name, ...args);
    },
    // An owned `String`'s or `Vec<T>`'s class `d` passed for a `T` whose trait also has a `str` /
    // `[T]` impl (one type in JS): `own` makes `$dcallT` take the owned impl's methods (`m$own`),
    // and its associated functions are the owned impl's (`T::tag()`).
    $ownT(d) {
      const o = { ...d, own: true };
      for (const k of Object.keys(d)) if (k.endsWith("$own")) o[k.slice(0, -4)] = d[k];
      return o;
    },
    // The registered impl with an owned twin of `name` (`name$own`) for the string or array `x`.
    $ownImpl(regs, x, name) {
      const kind = Array.isArray(x) ? "array" : typeof x;
      return (regs.kinds[kind] ?? []).find((r) => typeof r.cls.prototype[name + "$own"] === "function") ?? null;
    },
    // A tuple's class: its length, and its elements' classes as `elem` (for a tuple impl's
    // methods, see `$dcallT`).
    $tupT(elem) {
      return { tup: elem.length, elem };
    },
    // With impls of one trait for two tuples of one length (`(u8, u8)`, `(String, String)`):
    // the key of `name` whose impl's element classes fit the elements' classes `elem` when the
    // caller passed them, else the values of the tuple `x` (a whole number reaches an integer
    // impl before a float one, as in `$dcall`).
    $tupAlt(cls, name, x, elem) {
      // (Concrete impls before generic ones, as specialization: `[u8]` before `[T]`.)
      const nulls = (ds) => ds.filter((d) => d == null).length;
      const alts = (cls.$altsV ??= Object.fromEntries(Object.entries(cls.$alts()).map(([n, es]) => [n, es.sort((a, b) => nulls(a[1]) - nulls(b[1]))])))[name];
      if (!alts) return name;
      // (A `Vec`'s element class, against `[T]`'s one parameter.)
      if (elem != null && !Array.isArray(elem)) elem = [elem];
      for (const strict of [true, false]) {
        for (const [k, ds] of alts) {
          if (ds.every((d, i) => (elem ? rt.$classFits(d, elem[i]) : rt.$valueFits(d, x?.[i], strict)))) return k;
        }
      }
      return name;
    },
    // Several impls of one generic trait for one type (`Scale<f64>` and `Scale<Feet>` for
    // `Meters`), whose methods are `name`, `name$1`, ..: `P[name]` becomes a dispatcher to the
    // impl whose parameter classes (`table()`: `[key, [class or null per parameter]]`) the
    // arguments fit, for calls through a type parameter or `dyn` (a whole number reaches an
    // integer impl before a float one, as in `$tupAlt`).
    $altDispatch(P, name, table) {
      const first = P[name];
      let t = null;
      P[name] = function (...a) {
        t ??= table().map(([k, ds, ts, own]) => [k === name ? first : P[k], ds, ts ?? [], own ?? 0]);
        // (Called through a bound: the trait arguments' classes come after the arguments and
        // `own` classes of the method's own type parameters, and pick the impl where the values
        // can't, `Scale<f64>` against `Scale<i32>`.)
        for (const [f, ds, ts, own] of t) {
          const at = ds.length + own;
          if (!ts.length || a.length < at + ts.length) continue;
          const cs = a.slice(at, at + ts.length);
          if (cs.some((c) => c != null) && ts.every((d, i) => rt.$classFits(d, cs[i]))) return f.call(this, ...a);
        }
        for (const strict of [true, false]) {
          for (const [f, ds] of t) if (ds.every((d, i) => rt.$valueFits(d, a[i], strict))) return f.call(this, ...a);
        }
        return (first ?? t[0][0]).call(this, ...a);
      };
    },
    // `is::<T>()` / `downcast_ref::<T>()` / `downcast::<T>()` on a `dyn Any` with `T` a type
    // parameter whose class `d` the caller passed: whether `v` holds a `T`, by its shape (as the
    // checks of a concrete `T` are).
    $anyIsT(v, d) {
      if (d == null) return false;
      if (typeof d === "function") return v instanceof d;
      if (d.kind !== undefined) {
        if (d.big) return typeof v === "bigint";
        if (d.float) return typeof v === "number";
        if (typeof v !== "number" || !Number.isInteger(v)) return false;
        if (d.bits >= 53) return d.signed || v >= 0;
        return d.signed ? v >= -(2 ** (d.bits - 1)) && v < 2 ** (d.bits - 1) : v >= 0 && v < 2 ** d.bits;
      }
      const p = rt.$p(d);
      if (p === rt.$prims.str) return typeof v === "string";
      if (p === rt.$prims.char) return typeof v === "string" && [...v].length === 1;
      if (p === rt.$prims.bool) return typeof v === "boolean";
      if (p === rt.$prims.unit) return v === undefined;
      if (p === rt.$prims.Map) return v instanceof rt.HashMap;
      if (p === rt.$prims.Set) return v instanceof rt.HashSet;
      if (d.tup !== undefined) return Array.isArray(v) && v.length === d.tup;
      if (d.vec) return Array.isArray(v);
      return false;
    },
    // Whether an impl's element class `d` (`null`: a type parameter) is the class `c` passed for
    // the element (`undefined` when the caller had none).
    $classFits(d, c) {
      if (d == null || c == null || d === c) return true;
      if (typeof d === "function") return Object.prototype.isPrototypeOf.call(d, c);
      if (d.kind !== undefined || c.kind !== undefined) return d.kind === c.kind;
      if (d.tup !== undefined) return c.tup === d.tup && d.elem.every((e, i) => rt.$classFits(e, c.elem[i]));
      if (d.vec || d.opt) return !!d.vec === !!c.vec && !!d.opt === !!c.opt && rt.$classFits(d.elem, c.elem);
      for (const p of ["str", "bool", "char", "unit"]) if (rt.$p(d) === rt.$prims[p] || rt.$p(c) === rt.$prims[p]) return false;
      return true;
    },
    // Whether the element value `v` could be of the impl's element class `d`. `strict`: a whole
    // number isn't a float's.
    $valueFits(d, v, strict) {
      if (d == null) return true;
      if (typeof d === "function") return v instanceof d;
      if (d.kind !== undefined) {
        if (d.big) return typeof v === "bigint";
        return typeof v === "number" && (!strict || d.float !== Number.isInteger(v));
      }
      if (rt.$p(d) === rt.$prims.str || rt.$p(d) === rt.$prims.char) return typeof v === "string";
      if (rt.$p(d) === rt.$prims.bool) return typeof v === "boolean";
      if (d.tup !== undefined) {
        return Array.isArray(v) && v.length === d.tup && d.elem.every((e, i) => rt.$valueFits(e, v[i], strict));
      }
      if (d.vec) return Array.isArray(v);
      return true;
    },
    // A tuple's or `Vec`'s class `cls`: the impl of `name` among the array ones (a tuple's of its
    // length, a `Vec`'s of none), which all JS arrays reach by value alike.
    $arrayImpl(regs, cls, name) {
      if (cls?.tup === undefined && !cls?.vec) return null;
      for (const r of regs.kinds.array ?? []) {
        if (typeof r.cls.prototype[name] === "function" && r.arity === cls.tup) return r.cls;
      }
      return null;
    },
    // `impl<T> Tr for Option<T>`'s methods that use `T`'s class take it on their first line
    // (`$takeElem`) from the caller that knows it (`$callElem`); anyone else leaves none.
    $nextElem: undefined,
    $callElem(elem, f, self, ...args) {
      rt.$nextElem = elem;
      return f.call(self, ...args);
    },
    $takeElem() {
      const e = rt.$nextElem;
      rt.$nextElem = undefined;
      return e;
    },
    // The `{:?}` formatter of a type parameter's class (`this.$T` of an `impl<T>`'s value): a
    // number kind's or primitive's, a struct's or enum's `$dbg`, else by the run-time value.
    $dbgOf(c) {
      if (c == null) return rt.$dbgAny;
      if (typeof c.dbg === "function") return c.dbg;
      // (A tuple's class, `$tupT`: `(1, 5)`, each element by its own class.)
      if (c.tup !== undefined && Array.isArray(c.elem)) return (v) => rt.$dbgTuple(v, c.elem.map((e) => rt.$dbgOf(e)));
      if (typeof c === "function" && c.prototype && typeof c.prototype.$dbg === "function") return (v) => v.$dbg();
      return rt.$dbgAny;
    },
    // `x.money()` on a `T: Money` with `impl Money for i32` and `impl Money for f64`: `T`'s
    // class says which impl (a whole `f64` would otherwise reach the integer impl).
    // The same for a `&mut self` method, with the receiver's cell `c` (`$dcallMut`).
    $dcallMutT(regs, cls, c, name, ...args) {
      if (cls?.$altMap && c[0] !== null && typeof c[0] === "object") return rt.$dcallT(regs, cls, c[0], name, ...args);
      if (cls?.wrap) return rt.$wrapCall(regs, cls, c[0], name, args);
      if (cls?.own) {
        const r = rt.$ownImpl(regs, c[0], name);
        if (r) return r.cls.prototype[name + "$own"].call(r.cls.$mut?.has(name + "$own") ? c : c[0], ...args);
      }
      const kind = cls?.kind;
      const x = c[0];
      const arr = rt.$arrayImpl(regs, cls, name);
      if (arr) {
        const f = arr.prototype[arr.$alts ? rt.$tupAlt(arr, name, x, cls.elem) : name];
        return arr.$elem?.has(name) ? rt.$callElem(cls.elem, f, x, ...args) : f.call(x, ...args);
      }
      // (An `Option`'s, a `HashMap<K, V>`'s or a `HashSet<T>`'s class: its impl, handed the
      // element's class, as `$dcallT` does; the cell when the method assigns `*self`.)
      const coll = cls?.opt ? "option" : cls?.elem === undefined ? null
        : x instanceof HashMap ? (x instanceof BTreeMap ? null : "map")
        : x instanceof HashSet && !(x instanceof BTreeSet) ? "set" : null;
      if (coll) {
        for (const r of regs.kinds[coll] ?? []) {
          const f = r.cls.prototype[name];
          if (typeof f !== "function") continue;
          const self = r.cls.$mut?.has(name) ? c : x;
          return r.cls.$elem?.has(name) ? rt.$callElem(cls.elem, f, self, ...args) : f.call(self, ...args);
        }
      }
      if (kind !== undefined) {
        for (const r of regs.kinds[typeof x] ?? []) {
          if (r.cls.name === "$ext$" + kind && typeof r.cls.prototype[name] === "function") {
            return r.cls.prototype[name].call(r.cls.$mut?.has(name) ? c : x, ...args);
          }
        }
      }
      // (A blanket impl's method there takes `cls`.)
      if (typeof cls === "function" || typeof cls?.default === "function") rt.$blanketCls = cls;
      return rt.$dcallMut(regs, c, name, ...args);
    },
    $dcallT(regs, cls, x, name, ...args) {
      // (`W<u16>`'s class with impls of its own next to `W<u8>`'s: that impl's method.)
      const alt = cls?.$altMap;
      if (alt && Object.prototype.hasOwnProperty.call(alt, name) && x !== null && typeof x === "object" && typeof x[alt[name]] === "function") {
        return x[alt[name]](...args);
      }
      // (A function pointer's: the impl for its arity, on your impls' class `$ext$FnPtr`.)
      if (alt && Object.prototype.hasOwnProperty.call(alt, name) && typeof x === "function" && typeof cls.prototype?.[alt[name]] === "function") {
        return cls.prototype[alt[name]].call(x, ...args);
      }
      if (cls?.wrap) return rt.$wrapCall(regs, cls, x, name, args);
      if (cls?.own) {
        const r = rt.$ownImpl(regs, x, name);
        if (r) return r.cls.prototype[name + "$own"].call(x, ...args);
      }
      // (An `Option`'s class: its impl, whatever the value, handed the element's class.)
      if (cls?.opt) {
        for (const r of regs.kinds.option ?? []) {
          const f = r.cls.prototype[name];
          if (typeof f === "function") return r.cls.$elem?.has(name) ? rt.$callElem(cls.elem, f, x, ...args) : f.call(x, ...args);
        }
      }
      // (A `Cell<T>`'s or `RefCell<T>`'s: its impl, handed the element's class.)
      if (cls?.refcell && x instanceof RefCell) {
        for (const r of regs.kinds.refcell ?? []) {
          if (typeof r.cls.prototype[name] !== "function") continue;
          // (Impls for two instantiations, `Cell<u8>` and `Cell<u16>`: by the element's class.)
          const f = r.cls.prototype[r.cls.$alts ? rt.$tupAlt(r.cls, name, x, cls.elem ?? null) : name];
          if (typeof f === "function") return r.cls.$elem?.has(name) ? rt.$callElem(cls.elem, f, x, ...args) : f.call(x, ...args);
        }
      }
      // (A tuple's or `Vec`'s: the impl for it, handed the elements' classes.)
      const arr = rt.$arrayImpl(regs, cls, name);
      if (arr) {
        const f = arr.prototype[arr.$alts ? rt.$tupAlt(arr, name, x, cls.elem) : name];
        return arr.$elem?.has(name) ? rt.$callElem(cls.elem, f, x, ...args) : f.call(x, ...args);
      }
      // (A `HashMap<K, V>`'s or `HashSet<T>`'s: its impl, handed the key's and value's classes
      // or the element's.)
      if (cls?.elem !== undefined && (x instanceof HashMap ? !(x instanceof BTreeMap) : x instanceof HashSet && !(x instanceof BTreeSet))) {
        for (const r of regs.kinds[x instanceof HashMap ? "map" : "set"] ?? []) {
          const f = r.cls.prototype[name];
          if (typeof f === "function") return r.cls.$elem?.has(name) ? rt.$callElem(cls.elem, f, x, ...args) : f.call(x, ...args);
        }
      }
      const kind = cls?.kind;
      if (kind !== undefined) {
        for (const r of regs.kinds[typeof x] ?? []) {
          if (r.cls.name === "$ext$" + kind && typeof r.cls.prototype[name] === "function") {
            return r.cls.prototype[name].call(x, ...args);
          }
        }
      }
      if (typeof cls === "function" || typeof cls?.default === "function") rt.$blanketCls = cls;
      return rt.$dcall(regs, x, name, ...args);
    },
    // A number type as a type parameter's class (`T = u8`): its `default()` and kind, for
    // generic arithmetic.
    // With `ext` (the class of your trait impls for the type: `impl Zero for i32`), also its
    // associated functions, for `T::zero()`.
    $numT(kind, ext) {
      if (ext) {
        // (Per impl class: each script has its own `$ext$u32`.)
        let byKind = NUM_EXT.get(ext);
        if (byKind === undefined) NUM_EXT.set(ext, (byKind = {}));
        let d = byKind[kind];
        if (d === undefined) {
          d = byKind[kind] = Object.create(rt.$numT(kind));
          for (const k of Object.getOwnPropertyNames(ext)) {
            // (A class's own `name` and `length`, unless the impl declares `fn name()`.)
            if (k === "prototype" || ((k === "name" || k === "length") && typeof ext[k] !== "function")) continue;
            const desc = Object.getOwnPropertyDescriptor(ext, k);
            if (!desc.get && typeof desc.value === "function") d[k] = ext[k].bind(ext);
            // (Its associated consts, `T::ZERO`: lazy getters that turn into values.)
            else if (k[0] !== "$") Object.defineProperty(d, k, { get: () => ext[k] });
          }
        }
        return d;
      }
      let t = NUM_TYPES[kind];
      if (t === undefined) {
        const float = kind[0] === "f";
        // (Only the 128-bit kinds are BigInts; `i64` / `u64` are numbers like `usize`.)
        const big = /^[iu]128$/.test(kind);
        const bits = float ? 64 : kind.endsWith("size") ? 64 : Number(kind.slice(1));
        const signed = kind[0] !== "u";
        t = NUM_TYPES[kind] = {
          kind,
          float,
          big,
          bits,
          signed,
          dbg: float ? dbgF : String,
          default: big ? () => 0n : () => 0,
          from_str: float
            ? (s) => rt.$parseFloat(s)
            : big
              ? (s) => rt.$parseInt128(s, signed, bits)
              : (s) => rt.$parseInt(s, signed ? -(2 ** (bits - 1)) : 0, signed ? 2 ** (bits - 1) - 1 : 2 ** bits - 1),
        };
      }
      return t;
    },
    // `&a | &b` (and `&`, `-`, `^`) on two sets: a new set of the same kind, of clones.
    $setOp(op, a, b) {
      const m =
        op === "|" ? "$union" : op === "&" ? "$intersection" : op === "-" ? "$difference" : "$symmetricDifference";
      const s = new a.constructor();
      for (const x of a[m](b)) s.$insert(clone(x));
      return s;
    },
    // `a + b` (and `-`, `*`, `/`, `%`) where `a: T`: a struct's own operator, else arithmetic
    // as `T`'s kind does it (integer division truncates and panics on zero, results wrap).
    $gop(op, a, b, T, loc) {
      if (a !== null && typeof a === "object") return a["$op$" + OP_METHODS[op]](b);
      const k = T?.kind === undefined ? null : T;
      if (op.length === 2 || op === "&" || op === "|" || op === "^") {
        if (typeof a === "boolean") return op === "&" ? a && b : op === "|" ? a || b : a !== b;
        return bitOp(op, a, b, k);
      }
      if (typeof a === "bigint") {
        if ((op === "/" || op === "%") && b === 0n) throw new CarciniPanic(divZero(op), loc);
        const r = op === "+" ? a + b : op === "-" ? a - b : op === "*" ? a * b : op === "/" ? a / b : a % b;
        return k ? rt.$w128(r, k.signed, k.bits) : r;
      }
      if (!k || k.float) {
        const r = op === "+" ? a + b : op === "-" ? a - b : op === "*" ? a * b : op === "/" ? a / b : a % b;
        return k?.kind === "f32" ? Math.fround(r) : r;
      }
      if (op === "/" || op === "%") {
        if (b === 0) throw new CarciniPanic(divZero(op), loc);
        if (k.signed && b === -1 && k.bits <= 32 && a === -(2 ** (k.bits - 1))) {
          throw new CarciniPanic(op === "/" ? "attempt to divide with overflow" : "attempt to calculate the remainder with overflow", loc);
        }
        return op === "/" ? Math.trunc(a / b) : a % b;
      }
      const r = op === "+" ? a + b : op === "-" ? a - b : k.bits <= 32 ? Math.imul(a, b) : a * b;
      return wrapInt(r, k);
    },
    // `s.parse::<T>()` with `T: FromStr`.
    $tparse(T, s) {
      return T.from_str(s);
    },
    // `T::from(x)` with `T: From<X>` (`src` names `X`): a number conversion, or the type's
    // `From<X>` impl.
    $tfrom(T, src, x) {
      if (T.kind !== undefined) {
        const v = typeof x === "string" ? x.codePointAt(0) : x;
        return T.big ? BigInt(v) : Number(v);
      }
      if (rt.$p(T) === rt.$prims.str) return String(x);
      if (rt.$p(T) === rt.$prims.char) return String.fromCodePoint(Number(x));
      const f = T["$from$" + src];
      return f ? f.call(T, x) : T.from(x);
    },
    // `T::try_from(x)` with `T: TryFrom<X>`: an integer kind checks the range; a type's own
    // `TryFrom<X>` impl, else its `From<X>` (std's blanket impl) as `Ok`.
    $ttryfrom(T, src, x) {
      if (T.kind !== undefined) {
        const v = typeof x === "string" ? x.codePointAt(0) : typeof x === "boolean" ? Number(x) : x;
        return T.float ? new Res(0, Number(v)) : rt.$tryInt(v, T.bits, T.signed, T.big);
      }
      if (rt.$p(T) === rt.$prims.char) return rt.$tryChar(x);
      if (rt.$p(T) === rt.$prims.str) return new Res(0, String(x));
      const f = T["$tryfrom$" + src];
      if (f) return f.call(T, x);
      const g = T["$from$" + src];
      return g ? new Res(0, g.call(T, x)) : T.try_from(x);
    },
    // `iter.sum::<T>()` / `product` with `T: Sum`: the type's own `sum`, else by its kind.
    $gsum(it, T, product) {
      const own = product ? T?.product : T?.sum;
      if (T?.kind === undefined && typeof own === "function") return own.call(T, it);
      let acc = T?.big ? (product ? 1n : 0n) : product ? 1 : T?.float ? -0 : 0;
      for (const x of it) acc = rt.$gop(product ? "*" : "+", acc, x, T, "<std>");
      return acc;
    },
    // `a += b` where `a: T`: a struct's `add_assign` changes it in place; numbers get the result.
    $gopAssign(op, a, b, T, loc) {
      if (a !== null && typeof a === "object") {
        a["$op$" + OP_METHODS[op] + "_assign"](b);
        return a;
      }
      return rt.$gop(op, a, b, T, loc);
    },
    // `!a` where `a: T`.
    $gnot(a, T) {
      if (a !== null && typeof a === "object") return a.$op$not();
      if (typeof a === "boolean") return !a;
      if (typeof a === "bigint") return rt.$w128(~a, T.signed, T.bits);
      if (T.bits === 64) return rt.$not64(a, T.signed);
      return wrapInt(~a, T);
    },
    // `-a` where `a: T`.
    $gneg(a, T) {
      if (a !== null && typeof a === "object") return a.$op$neg();
      if (typeof a === "bigint") return T?.kind ? rt.$w128(-a, T.signed, T.bits) : -a;
      if (!T?.kind || T.float) return -a;
      return wrapInt(-a, T);
    },
    // `Ord::max` / `Ord::min`: on ties `max` returns the second argument and `min` the first.
    $max(a, b) {
      return cmp(b, a) >= 0 ? b : a;
    },
    $min(a, b) {
      return cmp(b, a) < 0 ? b : a;
    },
    $plus(s) {
      s = String(s);
      return s.startsWith("-") || s === "NaN" ? s : "+" + s;
    },
    // A width (and `+`) on `{:?}` of a value made of others (a Vec, tuple, `Option`, derived
    // struct): Rust hands the Formatter to each number, `bool` and `()` inside, which pad one by
    // one, while strings, chars, names and punctuation don't. `s` is the formatted text; its
    // leaves are found by their spelling, skipping string and char literals.
    $padDbg(s, width, align, fill, zero, plus) {
      s = String(s);
      let out = "";
      let i = 0;
      const n = s.length;
      const ident = /[A-Za-z_][A-Za-z0-9_]*/y;
      const num = /-?\d+(\.\d+)?(e-?\d+)?/y;
      while (i < n) {
        const c = s[i];
        if (c === '"' || c === "'") {
          let j = i + 1;
          while (j < n && s[j] !== c) j += s[j] === "\\" ? 2 : 1;
          out += s.slice(i, j + 1);
          i = j + 1;
          continue;
        }
        if (c === "(" && s[i + 1] === ")") {
          out += rt.$pad("()", width, align, fill, false, false);
          i += 2;
          continue;
        }
        ident.lastIndex = i;
        let m = ident.exec(s);
        if (m) {
          const w = m[0];
          if (w === "true" || w === "false") out += rt.$pad(w, width, align, fill, false, false);
          else if (w === "NaN" || w === "inf") out += rt.$pad(plus && w === "inf" ? "+inf" : w, width, align, fill, false, true);
          else out += w;
          i += w.length;
          continue;
        }
        num.lastIndex = i;
        m = num.exec(s);
        if (m && (c !== "-" || s[i + 1] !== "i")) {
          let w = m[0];
          if (plus && w[0] !== "-") w = "+" + w;
          out += rt.$pad(w, width, align, fill, zero, true);
          i += m[0].length;
          continue;
        }
        if (c === "-" && s.startsWith("-inf", i)) {
          out += rt.$pad("-inf", width, align, fill, false, true);
          i += 4;
          continue;
        }
        out += c;
        i++;
      }
      return out;
    },
    $pad(s, width, align, fill, zero, numeric) {
      s = String(s);
      const len = Array.from(s).length;
      if (len >= width) return s;
      const n = width - len;
      if (zero && numeric) {
        // Zeros go after the sign and any `0x` / `0o` / `0b` prefix.
        const sign = /^[+-]?(0[xob])?/.exec(s)[0];
        return sign + "0".repeat(n) + s.slice(sign.length);
      }
      const a = align ?? (numeric ? ">" : "<");
      if (a === "<") return s + fill.repeat(n);
      if (a === ">") return fill.repeat(n) + s;
      const left = Math.floor(n / 2);
      return fill.repeat(left) + s + fill.repeat(n - left);
    },
  };

  // ---- `js::JSON`: serde_json's format, by a schema of the static type that codegen writes
  // (`{t:"struct", cls, fields: [{key, js, s, def}]}`, ..). Definitions of structs and enums are
  // `{t:"lazy", get}`, so recursive types work.

  /// Why `JSON::parse` failed (`message()`, `{}`), as serde_json words it, without a position.
  class JsonError {
    constructor(msg) {
      this.msg = msg;
    }
    message() {
      return this.msg;
    }
    toString() {
      return this.msg;
    }
    $dbg() {
      return `JsonError(${rt.$dbgStr(this.msg)})`;
    }
  }
  rt.JsonError = JsonError;
  // (`#[serde(try_from = "T")]`: the `TryFrom` impl's value, or its error's text as serde's error.)
  rt.$jsonTryFrom = (r) => {
    if (r.$tag === 0) return r[0];
    throw new JsonError(rt.$disp(r[0]));
  };

  function jsonSchema(s) {
    if (s.t === "lazy") {
      s.v ??= s.get();
      return s.v;
    }
    return s;
  }

  // A float as serde_json writes it (ryu): shortest digits, `1.0` for whole numbers, an
  // exponent past 1e16 (f64) / 1e13 (f32) or below 1e-5 / 1e-6.
  function ryu(x, f32) {
    if (x === 0) return Object.is(x, -0) ? "-0.0" : "0.0";
    let text = x.toExponential();
    if (f32) {
      for (let p = 1; p <= 9; p++) {
        const s = x.toPrecision(p);
        if (Math.fround(Number(s)) === x) {
          text = Number(s).toExponential();
          break;
        }
      }
    }
    const m = /^(-?)(\d)(?:\.(\d+))?e([+-]\d+)$/.exec(text);
    const sign = m[1];
    const digits = m[2] + (m[3] ?? "");
    const kk = Number(m[4]) + 1;
    const len = digits.length;
    const k = kk - len;
    const [maxK, minK] = f32 ? [13, -6] : [16, -5];
    let out;
    if (k >= 0 && kk <= maxK) out = digits + "0".repeat(k) + ".0";
    else if (kk > 0 && kk <= maxK) out = digits.slice(0, kk) + "." + digits.slice(kk);
    else if (kk > minK && kk <= 0) out = "0." + "0".repeat(-kk) + digits;
    else {
      // (serde_json writes `1e+16` / `1e-7`.)
      const e = kk - 1 >= 0 ? `e+${kk - 1}` : `e${kk - 1}`;
      out = len === 1 ? digits + e : `${digits[0]}.${digits.slice(1)}${e}`;
    }
    return sign + out;
  }

  rt.$ryu = (x) => ryu(x, false);

  // ---- `Drop`: a value going out of scope runs its type's `drop`, then its fields' (in
  // declaration order) and its elements'. Each object is dropped once, however it's reached.
  const dropped = new WeakSet();
  // Fields moved out of a struct (`let x = s.inner;`), by struct: dropping it skips them.
  const movedOut = new WeakMap();
  rt.$moveOut = (o, k) => {
    const v = o[k];
    if (v !== null && typeof v === "object") {
      let s = movedOut.get(o);
      if (!s) movedOut.set(o, (s = new Set()));
      s.add(k);
    }
    return v;
  };
  rt.$drop = (v) => {
    // A closure drops the values it owns (`move` captures, see `$own`).
    if (typeof v === "function" && v.$caps && !dropped.has(v)) {
      dropped.add(v);
      for (const x of v.$caps) rt.$drop(x);
      return;
    }
    if (v === null || typeof v !== "object" || dropped.has(v)) return;
    // (`ManuallyDrop` / `MaybeUninit`: what they hold is dropped only when asked.)
    if (v.constructor?.$noDrop) return;
    dropped.add(v);
    if (v.constructor?.$dropImpl) v.drop();
    if (Array.isArray(v)) {
      for (const x of v) rt.$drop(x);
    } else if (v instanceof Map) {
      for (const x of v.values()) rt.$drop(x);
    } else if (typeof v.$entries === "function") {
      for (const [k, x] of v.$entries()) {
        rt.$drop(k);
        rt.$drop(x);
      }
    } else if (typeof v[Symbol.iterator] === "function" && !(v instanceof Iter)) {
      for (const x of v) rt.$drop(x);
    } else if (v instanceof rt.RefCell) {
      rt.$drop(v.v);
    } else if (!(v instanceof Iter)) {
      const gone = movedOut.get(v);
      for (const k of Object.keys(v)) if (k !== "$tag" && !gone?.has(k)) rt.$drop(v[k]);
    }
  };
  // `mem::forget(v)`: never dropped (nor what it holds).
  rt.$forget = (v) => {
    if ((v !== null && typeof v === "object") || typeof v === "function") dropped.add(v);
  };
  // `panic::catch_unwind(f)`: `Ok(f())`, or `Err` of the panic's message once the panic is
  // reported (to stderr, as Rust's hook does before unwinding).
  // (`f` may be an `AssertUnwindSafe` of the closure: a tuple struct, the closure at `[0]`.)
  rt.$catchUnwind = (f) => {
    try {
      return rt.Ok(typeof f === "function" ? f() : f[0]());
    } catch (e) {
      if (!(e instanceof CarciniPanic)) throw e;
      rt.$eprintln(`thread '${threadName}' panicked at ${e.location}:\n${e.panicMessage}`);
      return rt.Err(e.panicMessage);
    }
  };
  // The thread a panic report names: the test running, in a test build.
  let threadName = "main";
  // A test build's `main(ns)`: runs the `#[test]` functions in name order and reports like
  // libtest (`cargo test -- --test-threads=1`), to the terminal under Bitburner or to stdout.
  // Each test's output is kept and shown only if it fails. `ns.args` are libtest's: name
  // filters (substrings; whole names with `--exact`), `--ignored` and `--include-ignored`.
  // Each test is `{ name, f, at, shouldPanic, ignore, dbg }`: `at` is where the test is
  // (`file:line:col`), `shouldPanic` is `true` or the expected substring, `ignore` is `true` or
  // the reason, and `dbg` formats the `Err` of a test that returns a `Result`.
  rt.$runTests = async (ns, tests) => {
    const say = typeof ns?.tprintf === "function" ? (s) => ns.tprintf("%s", s) : (s) => rt.$println(s);
    const args = (ns?.args ?? []).map(String);
    const filters = args.filter((a) => !a.startsWith("--"));
    const exact = args.includes("--exact");
    const onlyIgnored = args.includes("--ignored");
    const withIgnored = args.includes("--include-ignored");
    const picked = tests
      .filter((t) => !filters.length || filters.some((f) => (exact ? t.name === f : t.name.includes(f))))
      .filter((t) => !onlyIgnored || t.ignore)
      .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
    const start = Date.now();
    let [passed, ignored] = [0, 0];
    const failures = [];
    // (Rust's panic hook adds the backtrace note to the first panic only.)
    let noted = false;
    say("");
    say(`running ${picked.length} test${picked.length === 1 ? "" : "s"}`);
    for (const t of picked) {
      const head = `test ${t.name}${t.shouldPanic ? " - should panic" : ""} ...`;
      if (t.ignore && !onlyIgnored && !withIgnored) {
        ignored++;
        say(`${head} ignored${t.ignore === true ? "" : `, ${t.ignore}`}`);
        continue;
      }
      // The test's output (stdout and stderr, as libtest captures them).
      let out = "";
      const sinks = [outSink, errSink];
      rt.$flush();
      outSink = errSink = (line) => {
        out += line + "\n";
      };
      threadName = t.name;
      let ok;
      try {
        try {
          const r = await t.f();
          if (r != null && r.$tag === 1 && t.dbg) {
            rt.$eprintln(`Error: ${t.dbg(r[0])}`);
            ok = false;
          } else if (t.shouldPanic) {
            rt.$print(`note: test did not panic as expected at ${t.at}`);
            ok = false;
          } else ok = true;
        } catch (e) {
          if (e?.name === "CarciniExit") throw e;
          const message = e instanceof CarciniPanic ? e.panicMessage : String(e?.stack ?? e);
          const location = e instanceof CarciniPanic ? e.location : "<js>";
          rt.$eprintln(`\nthread '${t.name}' panicked at ${location}:\n${message}`);
          if (!noted) rt.$eprintln("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
          noted = true;
          if (typeof t.shouldPanic === "string" && !message.includes(t.shouldPanic)) {
            rt.$print(
              "note: panic did not contain expected string\n" +
                `      panic message: ${rt.$dbgStr(message)}\n` +
                ` expected substring: ${rt.$dbgStr(t.shouldPanic)}`,
            );
            ok = false;
          } else ok = !!t.shouldPanic;
        }
      } finally {
        // (A line the test left unfinished is part of its output.)
        out += outBuf + errBuf;
        outBuf = errBuf = "";
        [outSink, errSink] = sinks;
        threadName = "main";
      }
      say(`${head} ${ok ? "ok" : "FAILED"}`);
      if (ok) passed++;
      else failures.push([t.name, out]);
    }
    if (failures.length) {
      say("");
      say("failures:");
      const shown = failures.filter(([, out]) => out);
      if (shown.length) say("");
      for (const [name, out] of shown) {
        say(`---- ${name} stdout ----`);
        for (const line of out.split("\n")) say(line);
      }
      say("");
      say("failures:");
      for (const [name] of failures) say(`    ${name}`);
    }
    const secs = ((Date.now() - start) / 1000).toFixed(2);
    say("");
    say(
      `test result: ${failures.length ? "FAILED" : "ok"}. ${passed} passed; ${failures.length} failed; ` +
        `${ignored} ignored; 0 measured; ${tests.length - picked.length} filtered out; finished in ${secs}s`,
    );
    say("");
    return !failures.length;
  };
  // A closure that owns captured values with a `Drop` impl: they drop when it does.
  rt.$own = (f, caps) => {
    f.$caps = caps;
    return f;
  };
  // An `async move` block that owns captured values with a `Drop` impl: they drop when it
  // finishes (before whoever awaits it goes on).
  rt.$ownAsync = (p, caps) => {
    const done = () => {
      for (const x of caps) rt.$drop(x);
    };
    p.then(done, done);
    return p;
  };
  // The end of a block: its values, last declared first.
  rt.$dropAll = (list) => {
    for (let i = list.length - 1; i >= 0; i--) list[i]();
  };
  // A `Cursor`'s data as bytes: a string's UTF-8 (kept for the next read), or the array itself.
  let ioBytesOf = null;
  let ioBytes = null;
  rt.$ioBytes = (x) => {
    if (typeof x !== "string") return x;
    if (ioBytesOf !== x) {
      ioBytes = rt.$utf8(x);
      ioBytesOf = x;
    }
    return ioBytes;
  };
  // `Cow::to_mut`: a borrowed cow (tag 0) becomes owned (tag 1) by a copy, in place.
  rt.$cowToMut = (c) => {
    if (c.$tag === 0) {
      c.$tag = 1;
      c[0] = rt.$clone(c[0]);
    }
    return c[0];
  };

  function jsonOut(v, s, pretty, ind) {
    s = jsonSchema(s);
    const inner = ind + "  ";
    const arr = (items) => {
      if (items.length === 0) return "[]";
      return pretty ? `[\n${items.map((i) => inner + i).join(",\n")}\n${ind}]` : `[${items.join(",")}]`;
    };
    const obj = (pairs) => {
      if (pairs.length === 0) return "{}";
      const sep = pretty ? ": " : ":";
      const items = pairs.map(([k, x]) => JSON.stringify(k) + sep + x);
      return pretty ? `{\n${items.map((i) => inner + i).join(",\n")}\n${ind}}` : `{${items.join(",")}}`;
    };
    const sub = (x, ss) => jsonOut(x, ss, pretty, inner);
    switch (s.t) {
      case "int":
        return String(v);
      case "big":
        return v.toString();
      case "float":
        return Number.isFinite(v) ? ryu(v, s.f32) : "null";
      case "bool":
        return v ? "true" : "false";
      case "str":
      case "char":
        return JSON.stringify(v);
      case "unit":
        return "null";
      case "opt":
        return v == null ? "null" : jsonOut(unsome(v), s.s, pretty, ind);
      case "vec":
      case "set":
        return arr(Array.from(v, (x) => sub(x, s.s)));
      case "tuple":
        return arr(s.s.map((e, i) => sub(v[i], e)));
      case "map":
        return obj(Array.from(v.$entries(), ([k, x]) => [String(k), sub(x, s.v)]));
      // (`#[serde(transparent)]`, `into = "T"`: written as what `out` makes of it.)
      case "conv":
        return s.out ? jsonOut(s.out(v), s.so, pretty, ind) : jsonOut(v, s.base, pretty, ind);
      case "cell":
        return jsonOut(v.v, s.s, pretty, ind);
      case "jsonvalue":
        return s.out(v, pretty, ind);
      case "result":
        return obj([[v.$tag === 0 ? "Ok" : "Err", sub(v[0], v.$tag === 0 ? s.ok : s.err)]]);
      case "struct":
        // `#[serde(tag = "..")]` on a struct: its name as a field before its own.
        if (s.tag !== undefined) return obj(jsonPairs(v, s, sub));
        return jsonFields(v, s.shape, s.fields, pretty, ind, obj, arr, sub);
      case "enum": {
        const variant = s.variants[v.$tag];
        // `#[serde(untagged)]`: the content alone (`null` for a unit variant).
        if (s.untagged) return jsonFields(v, variant.shape, variant.fields, pretty, ind, obj, arr, sub);
        // `#[serde(tag = "..")]`: an object with the variant's name as a field.
        if (s.tag !== undefined) return obj(jsonPairs(v, s, sub));
        if (variant.shape === "unit") return JSON.stringify(variant.key);
        return obj([[variant.key, sub(v, variantSchema(variant))]]);
      }
      default:
        return JSON.stringify(v) ?? "null";
    }
  }

  // A variant's content as a struct schema (the variant object has the same properties).
  const variantSchema = (variant) => ({ t: "struct", shape: variant.shape, fields: variant.fields });

  // The `key: text` pairs of a value written as a JSON object (`sub` writes a nested value), or
  // `null` for a value that isn't one: a struct's fields, a map's entries, a tagged enum's tag
  // and content, a `#[serde(flatten)]` field's pairs in place of its own key.
  function jsonPairs(v, s, sub) {
    s = jsonSchema(s);
    const tag = (key) => [s.tag, JSON.stringify(key)];
    switch (s.t) {
      case "struct": {
        if (s.shape !== "named") return null;
        const pairs = fieldPairs(v, s.fields, sub);
        return s.tag === undefined ? pairs : [tag(s.name), ...pairs];
      }
      case "map":
        return Array.from(v.$entries(), ([k, x]) => [String(k), sub(x, s.v)]);
      case "opt":
        return v == null ? [] : jsonPairs(unsome(v), s.s, sub);
      case "conv":
        return s.out ? jsonPairs(s.out(v), s.so, sub) : jsonPairs(v, s.base, sub);
      case "cell":
        return jsonPairs(v.v, s.s, sub);
      case "enum": {
        const variant = s.variants[v.$tag];
        const content = () => {
          if (variant.shape === "named") return fieldPairs(v, variant.fields, sub);
          if (variant.shape === "unit") return [];
          return variant.fields.length === 1 ? jsonPairs(v[0], variant.fields[0].s, sub) : null;
        };
        if (s.untagged) return content();
        if (s.tag === undefined) return variant.shape === "unit" ? null : [[variant.key, sub(v, variantSchema(variant))]];
        // Adjacently tagged (`content = ".."`): the content under its own key.
        if (s.content !== undefined) {
          return variant.shape === "unit" ? [tag(variant.key)] : [tag(variant.key), [s.content, sub(v, variantSchema(variant))]];
        }
        // Internally tagged: the content's own pairs after the tag (a newtype variant's struct).
        const c = content();
        return c && [tag(variant.key), ...c];
      }
      default:
        return null;
    }
  }

  function fieldPairs(v, fields, sub) {
    const out = [];
    for (const f of fields) {
      if (f.skipOut || (f.skipIf && f.skipIf(v[f.js]))) continue;
      if (f.flatten) {
        const pairs = jsonPairs(v[f.js], f.s, sub);
        if (pairs === null) throw new JsonError("can only flatten structs and maps");
        out.push(...pairs);
      } else out.push([f.key, sub(v[f.js], f.s)]);
    }
    return out;
  }

  // A struct's (or variant's) fields: an object, an array (tuple), the value itself (one
  // unnamed field), or `null` (unit).
  function jsonFields(v, shape, fields, pretty, ind, obj, arr, sub) {
    if (shape === "unit") return "null";
    if (shape === "tuple") {
      if (fields.length === 1) return jsonOut(v[0], fields[0].s, pretty, ind);
      return arr(fields.map((f, i) => sub(v[i], f.s)));
    }
    return obj(fieldPairs(v, fields, sub));
  }

  // `#[serde(skip_serializing_if = "Vec::is_empty")]` (or a string's, a map's, ..).
  rt.$jsonEmpty = (v) => (typeof v?.$len === "function" ? v.$len() === 0 : v.length === 0);
  rt.$jsonStringify = (v, schema, pretty) => jsonOut(v, schema, pretty, "");
  // `serde_wasm_bindgen::from_value::<T>(v)` / `to_value(&x)`: through JSON, by `T`'s schema.
  rt.$swbFrom = (v, schema) => rt.$jsonParse(v === undefined ? "null" : JSON.stringify(v), schema);
  rt.$swbTo = (v, schema) => rt.Ok(JSON.parse(jsonOut(v, schema, false, "")));

  // ---- the `js` crate's other helpers
  // An array-like value (`NodeList`, `HTMLCollection`) as an array; null as empty.
  rt.$arrayOf = (x) => (x == null ? [] : Array.from(x));
  // `Url::parse`: the URL, or null when it doesn't parse.
  rt.$urlParse = (text, base) => {
    try {
      return new URL(text, base);
    } catch {
      return null;
    }
  };
  // The bundled `rand` crate, as rand 0.8 computes it. A seeded generator gives rand's own
  // numbers: `StdRng` (and `ChaCha12Rng`) is ChaCha12, `ChaCha8Rng` / `ChaCha20Rng` ChaCha with
  // 8 / 20 rounds, `SmallRng` Xoshiro256++, each seeded by `seed_from_u64` / `from_seed` as rand
  // does. `thread_rng()` (one shared generator seeded from `Math.random`) and `from_entropy()`
  // are xoshiro128**, which is fast in JS. Sampling (`gen`, `gen_range`, `gen_bool`, `shuffle`,
  // `choose`, ..) follows rand's algorithms word for word, by the type's class
  // (`κσ.$numT("u8")`). A `u64` is a JS number: rand's 64 bits, rounded past 2^53.
  class RandRng {
    // `next_u64()` as `[lo, hi]` 32-bit halves.
    u64() {
      const lo = this.u32();
      return [lo, this.u32()];
    }
    // `fill_bytes`: the words' bytes, little-endian; a partly used word is dropped.
    bytes(n) {
      const out = [];
      while (out.length < n) {
        const w = this.u32();
        for (let b = 0; b < 4 && out.length < n; b++) out.push((w >>> (8 * b)) & 255);
      }
      return out;
    }
    // `gen::<f64>()`: 53 bits of `next_u64()`, in [0, 1).
    f64() {
      const [lo, hi] = this.u64();
      return (hi * 2097152 + (lo >>> 11)) / 9007199254740992;
    }
    // `next_u64()` as a BigInt.
    bigU64() {
      const [lo, hi] = this.u64();
      return (BigInt(hi) << 32n) | BigInt(lo);
    }
  }
  // xoshiro128**: `thread_rng()` and `from_entropy()`.
  class XoshiroRng extends RandRng {
    constructor(seed) {
      super();
      // splitmix32 spreads the seed over the four words of state.
      let x = seed >>> 0;
      const next = () => {
        x = (x + 0x9e3779b9) >>> 0;
        let z = x;
        z = Math.imul(z ^ (z >>> 16), 0x85ebca6b);
        z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35);
        return (z ^ (z >>> 16)) >>> 0;
      };
      this.s = [next(), next(), next(), next()];
      if (this.s.every((w) => w === 0)) this.s[0] = 1;
    }
    u32() {
      const s = this.s;
      const r = Math.imul(rotl(Math.imul(s[1], 5), 7), 9) >>> 0;
      const t = s[1] << 9;
      s[2] ^= s[0];
      s[3] ^= s[1];
      s[1] ^= s[2];
      s[0] ^= s[3];
      s[2] ^= t;
      s[3] = rotl(s[3], 11);
      return r;
    }
  }
  // rand_chacha's `ChaChaXRng`: the key is the seed's eight little-endian words, the block
  // counter is 64 bits from 0 and the stream is 0; the words come out block by block.
  class ChaChaRng extends RandRng {
    constructor(key, rounds) {
      super();
      this.key = key;
      this.rounds = rounds;
      this.ctr = 0;
      this.buf = new Uint32Array(16);
      this.i = 16;
    }
    block() {
      const k = this.key;
      const input = [
        0x61707865, 0x3320646e, 0x79622d32, 0x6b206574,
        k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7],
        this.ctr >>> 0, Math.floor(this.ctr / 4294967296) >>> 0, 0, 0,
      ];
      const x = input.slice();
      const qr = (a, b, c, d) => {
        x[a] = (x[a] + x[b]) | 0;
        x[d] = rotl(x[d] ^ x[a], 16);
        x[c] = (x[c] + x[d]) | 0;
        x[b] = rotl(x[b] ^ x[c], 12);
        x[a] = (x[a] + x[b]) | 0;
        x[d] = rotl(x[d] ^ x[a], 8);
        x[c] = (x[c] + x[d]) | 0;
        x[b] = rotl(x[b] ^ x[c], 7);
      };
      for (let r = 0; r < this.rounds; r += 2) {
        qr(0, 4, 8, 12);
        qr(1, 5, 9, 13);
        qr(2, 6, 10, 14);
        qr(3, 7, 11, 15);
        qr(0, 5, 10, 15);
        qr(1, 6, 11, 12);
        qr(2, 7, 8, 13);
        qr(3, 4, 9, 14);
      }
      for (let j = 0; j < 16; j++) this.buf[j] = (x[j] + input[j]) >>> 0;
      this.ctr++;
      this.i = 0;
    }
    u32() {
      if (this.i >= 16) this.block();
      return this.buf[this.i++];
    }
  }
  // rand 0.8's `SmallRng` on a 64-bit target: Xoshiro256++, in 32-bit halves (`[lo, hi]`).
  class Xoshiro256Rng extends RandRng {
    constructor(words) {
      super();
      // (Four u64s, each as `[lo, hi]`.)
      this.s = words;
    }
    u64() {
      const [s0, s1, s2, s3] = this.s;
      const r = add64(rotl64(add64(s0, s3), 23), s0);
      const t = shl64(s1, 17);
      xor64(s2, s0);
      xor64(s3, s1);
      xor64(s1, s2);
      xor64(s0, s3);
      xor64(s2, t);
      this.s[3] = rotl64(s3, 45);
      return r;
    }
    // (The upper half: the low bits are weaker.)
    u32() {
      return this.u64()[1];
    }
    // `fill_bytes`: whole `next_u64()`s, then the rest from one more `next_u64` (5..7 bytes)
    // or `next_u32` (1..4).
    bytes(n) {
      const out = [];
      const push = (w, k) => {
        for (let b = 0; b < k; b++) out.push((w >>> (8 * b)) & 255);
      };
      while (n - out.length >= 8) {
        const [lo, hi] = this.u64();
        push(lo, 4);
        push(hi, 4);
      }
      const left = n - out.length;
      if (left > 4) {
        const [lo, hi] = this.u64();
        push(lo, 4);
        push(hi, left - 4);
      } else if (left > 0) {
        push(this.u32(), left);
      }
      return out;
    }
  }
  function add64(a, b) {
    const lo = (a[0] + b[0]) >>> 0;
    const carry = lo < a[0] >>> 0 ? 1 : 0;
    return [lo, (a[1] + b[1] + carry) >>> 0];
  }
  function xor64(a, b) {
    a[0] = (a[0] ^ b[0]) >>> 0;
    a[1] = (a[1] ^ b[1]) >>> 0;
  }
  function shl64(a, k) {
    return k < 32 ? [(a[0] << k) >>> 0, ((a[1] << k) | (a[0] >>> (32 - k))) >>> 0] : [0, (a[0] << (k - 32)) >>> 0];
  }
  function rotl64(a, k) {
    if (k >= 32) {
      a = [a[1], a[0]];
      k -= 32;
    }
    if (k === 0) return [a[0], a[1]];
    return [((a[0] << k) | (a[1] >>> (32 - k))) >>> 0, ((a[1] << k) | (a[0] >>> (32 - k))) >>> 0];
  }
  function rotl(x, k) {
    return (x << k) | (x >>> (32 - k));
  }
  const M64 = (1n << 64n) - 1n;
  // A `u64` seed (a number or a BigInt) as a BigInt.
  function seedU64(n) {
    return BigInt.asUintN(64, typeof n === "bigint" ? n : BigInt(Math.trunc(n)));
  }
  // `SeedableRng::seed_from_u64` for the ChaCha generators: PCG32 fills the 32-byte seed.
  function pcgSeed(n) {
    let state = seedU64(n);
    const words = [];
    for (let i = 0; i < 8; i++) {
      state = (state * 6364136223846793005n + 11634580027462260723n) & M64;
      const xs = Number((((state >> 18n) ^ state) >> 27n) & 0xffffffffn);
      const rot = Number(state >> 59n);
      words.push(((xs >>> rot) | (xs << ((32 - rot) & 31))) >>> 0);
    }
    return words;
  }
  // `Xoshiro256PlusPlus::seed_from_u64`: SplitMix64 fills the seed (for an all-zero `from_seed`).
  function splitMixSeed(n) {
    let state = seedU64(n);
    const words = [];
    for (let i = 0; i < 4; i++) {
      state = (state + 0x9e3779b97f4a7c15n) & M64;
      let z = state;
      z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & M64;
      z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & M64;
      z ^= z >> 31n;
      words.push([Number(z & 0xffffffffn), Number(z >> 32n)]);
    }
    return words;
  }
  const leWords = (bytes) => Array.from({ length: bytes.length >> 2 }, (_, i) => (bytes[4 * i] | (bytes[4 * i + 1] << 8) | (bytes[4 * i + 2] << 16) | (bytes[4 * i + 3] << 24)) >>> 0);
  function makeRng(kind, words) {
    if (kind === "small") {
      const s = [0, 1, 2, 3].map((i) => [words[2 * i], words[2 * i + 1]]);
      // (An all-zero seed is `seed_from_u64(0)`'s.)
      return new Xoshiro256Rng(words.every((w) => w === 0) ? splitMixSeed(0) : s);
    }
    return new ChaChaRng(words, kind === "chacha8" ? 8 : kind === "chacha20" ? 20 : 12);
  }
  let threadRng = null;
  // `(hi, lo)` of the 64-bit product of two `u32`s, exactly.
  function wmul32(v, r) {
    const hi = Math.floor(((v >>> 16) * r + Math.floor(((v & 0xffff) * r) / 65536)) / 65536);
    return [hi, Math.imul(v, r) >>> 0];
  }
  // What `rng.gen::<u32 / u64 / u128>()` of an integer type's "large" unsigned kind gives:
  // rand samples 8- to 32-bit integers through `u32`, 64-bit ones through `u64` (BigInt here)
  // and 128-bit ones through `u128`.
  function largeOf(T) {
    return T.big ? 128 : T.bits === 64 ? 64 : 32;
  }
  function genLarge(rng, large) {
    if (large === 32) return rng.u32();
    if (large === 64) return rng.bigU64();
    const x = rng.bigU64();
    return (rng.bigU64() << 64n) | x;
  }
  // `UniformInt::sample_single_inclusive(low, high)`: widening multiply with rejection (the
  // zone a fast approximation, except for 8- and 16-bit types).
  function intInclusive(rng, lo, hi, T) {
    const large = largeOf(T);
    const bits = T.bits;
    if (large === 32) {
      const range = (hi - lo + 1) % 2 ** bits;
      if (range === 0) return rand.gen(rng, T);
      const zone = bits <= 16 ? 4294967295 - ((4294967296 - range) % range) : ((range << Math.clz32(range)) >>> 0) - 1;
      for (;;) {
        const [h, l] = wmul32(rng.u32(), range);
        if (l <= zone) return lo + h;
      }
    }
    const L = BigInt(large);
    const mask = (1n << L) - 1n;
    const blo = BigInt(lo);
    const range = (BigInt(hi) - blo + 1n) & ((1n << BigInt(bits)) - 1n);
    if (range === 0n) return rand.gen(rng, T);
    const lz = L - BigInt(range.toString(2).length);
    const zone = ((range << lz) & mask) - 1n;
    for (;;) {
      const p = genLarge(rng, large) * range;
      if ((p & mask) <= zone) {
        const v = blo + (p >> L);
        return T.big ? rt.$w128(v, T.signed, T.bits) : Number(v);
      }
    }
  }
  // `Uniform::new_inclusive(low, high).sample(rng)` of an integer type: the zone kept exactly.
  function intUniform(rng, lo, hi, T) {
    const large = largeOf(T);
    if (large === 32) {
      const range = (hi - lo + 1) % 2 ** T.bits;
      if (range === 0) return rand.gen(rng, T);
      const zone = 4294967295 - ((4294967296 - range) % range);
      for (;;) {
        const [h, l] = wmul32(rng.u32(), range);
        if (l <= zone) return lo + h;
      }
    }
    const L = BigInt(large);
    const mask = (1n << L) - 1n;
    const blo = BigInt(lo);
    const range = (BigInt(hi) - blo + 1n) & ((1n << BigInt(T.bits)) - 1n);
    if (range === 0n) return rand.gen(rng, T);
    const zone = mask - (((mask + 1n) - range) % range);
    for (;;) {
      const p = genLarge(rng, large) * range;
      if ((p & mask) <= zone) {
        const v = blo + (p >> L);
        return T.big ? rt.$w128(v, T.signed, T.bits) : Number(v);
      }
    }
  }
  const U32T = { kind: "u32", bits: 32, signed: false, big: false, float: false };
  // rand's `gen_index`: a `u32` `gen_range(0..n)` (a `usize` one past `u32::MAX`).
  function genIndex(rng, n) {
    return n <= 4294967295 ? intInclusive(rng, 0, n - 1, U32T) : intInclusive(rng, 0, n - 1, rt.$numT("usize"));
  }
  // A float in [0, 1) from the top 52 (`f64`) / 23 (`f32`) bits of a word: `value1_2 - 1.0`.
  function unitFloat(rng, f32) {
    if (f32) return (rng.u32() >>> 9) / 8388608;
    const [lo, hi] = rng.u64();
    return (hi * 1048576 + (lo >>> 12)) / 4503599627370496;
  }
  // The float one ulp below `x` (rand's `decrease_masked`).
  function floatDown(x, f32) {
    const dv = new DataView(new ArrayBuffer(8));
    if (f32) {
      dv.setFloat32(0, x);
      dv.setUint32(0, dv.getUint32(0) - 1);
      return dv.getFloat32(0);
    }
    dv.setFloat64(0, x);
    dv.setBigUint64(0, dv.getBigUint64(0) - 1n);
    return dv.getFloat64(0);
  }
  // `UniformFloat::sample_single(low, high)` / `new_inclusive(low, high).sample(rng)`.
  function floatRange(rng, lo, hi, inclusive, f32) {
    const r = f32 ? Math.fround : (x) => x;
    if (inclusive) {
      if (!(lo <= hi)) throw new CarciniPanic("Uniform::new_inclusive called with `low > high`", "<rand>");
      const maxRand = f32 ? 1 - 2 ** -23 : 1 - 2 ** -52;
      let scale = r(r(hi - lo) / maxRand);
      if (!Number.isFinite(scale)) throw new CarciniPanic("Uniform::new_inclusive: range overflow", "<rand>");
      while (r(r(scale * maxRand) + lo) > hi) scale = floatDown(scale, f32);
      return r(r(unitFloat(rng, f32) * scale) + lo);
    }
    if (!(lo < hi)) throw new CarciniPanic("UniformSampler::sample_single: low >= high", "<rand>");
    let scale = r(hi - lo);
    if (!Number.isFinite(scale)) throw new CarciniPanic("UniformSampler::sample_single: range overflow", "<rand>");
    for (;;) {
      const res = r(r(unitFloat(rng, f32) * scale) + lo);
      if (res < hi) return res;
    }
  }
  // `Bernoulli { p_int }.sample(rng)`: `u64::MAX` is always true.
  function bernoulli(rng, pInt) {
    return pInt === null || rng.bigU64() < pInt;
  }
  const SCALE64 = 2 ** 64;
  function bernoulliInt(p) {
    if (p === 1) return null;
    const x = p * SCALE64;
    return x >= SCALE64 ? M64 : BigInt(Math.trunc(x));
  }
  // `rand::seq::index::sample(rng, length, amount)`: the indices `choose_multiple` picks.
  function indexSample(rng, length, amount) {
    if (amount > length) throw new CarciniPanic("`amount` of samples must be less than or equal to `length`", "<rand>");
    const f = Math.fround;
    const j = length < 500000 ? 0 : 1;
    let inplace;
    if (length > 4294967295) inplace = null;
    else if (amount < 163) {
      const C = [
        [1.6, f(8 / 45)],
        [10, f(70 / 9)],
      ];
      const m4 = f(f(C[0][j]) * amount);
      inplace = amount > 11 && f(length) < f(f(f(C[1][j]) + m4) * amount);
      if (!inplace) {
        // Floyd's algorithm (shuffled by insertion when `amount < 50`).
        const shuffled = amount < 50;
        const idx = [];
        for (let k = length - amount; k < length; k++) {
          const t = intInclusive(rng, 0, k, U32T);
          const pos = idx.indexOf(t);
          if (pos >= 0) {
            if (shuffled) idx.splice(pos, 0, k);
            else idx.push(k);
            continue;
          }
          idx.push(t);
        }
        if (!shuffled) {
          for (let i = amount - 1; i > 0; i--) {
            const k = intInclusive(rng, 0, i, U32T);
            [idx[i], idx[k]] = [idx[k], idx[i]];
          }
        }
        return idx;
      }
    } else {
      const C = [270, f(330 / 9)];
      inplace = f(length) < f(f(C[j]) * amount);
    }
    if (inplace) {
      const idx = Array.from({ length }, (_, i) => i);
      for (let i = 0; i < amount; i++) {
        const k = intInclusive(rng, i, length - 1, U32T);
        [idx[i], idx[k]] = [idx[k], idx[i]];
      }
      return idx.slice(0, amount);
    }
    // Rejection sampling with a set of the indices seen.
    const T = length > 4294967295 ? rt.$numT("usize") : U32T;
    const seen = new Set();
    const idx = [];
    for (let i = 0; i < amount; i++) {
      let pos = intUniform(rng, 0, length - 1, T);
      while (seen.has(pos)) pos = intUniform(rng, 0, length - 1, T);
      seen.add(pos);
      idx.push(pos);
    }
    return idx;
  }
  const rand = {
    thread() {
      if (threadRng === null) threadRng = new XoshiroRng(Math.floor(Math.random() * 4294967296));
      return threadRng;
    },
    // `StdRng::seed_from_u64(n)` (`kind`: "std", "chacha8", "chacha20" or "small"): rand_core's
    // PCG32 fill of the seed for each (`SmallRng` doesn't forward to Xoshiro's own).
    seeded(n, kind = "std") {
      return makeRng(kind, pcgSeed(n));
    },
    // `StdRng::from_seed(bytes)`.
    fromSeed(bytes, kind = "std") {
      return makeRng(kind, leWords(bytes));
    },
    entropy() {
      return new XoshiroRng(Math.floor(Math.random() * 4294967296));
    },
    // The other generators' `seed_from_u64` / `from_seed`.
    seededSmall: (n) => rand.seeded(n, "small"),
    fromSeedSmall: (b) => rand.fromSeed(b, "small"),
    seededChaCha8: (n) => rand.seeded(n, "chacha8"),
    fromSeedChaCha8: (b) => rand.fromSeed(b, "chacha8"),
    seededChaCha20: (n) => rand.seeded(n, "chacha20"),
    fromSeedChaCha20: (b) => rand.fromSeed(b, "chacha20"),
    // `rng.gen::<T>()`: integers over their whole range, floats in [0, 1), bools.
    gen(rng, T) {
      if (rt.$p(T) === rt.$prims.bool) return (rng.u32() | 0) < 0;
      if (rt.$p(T) === rt.$prims.char) {
        let n = intUniform(rng, 0x800, 0x10ffff, U32T);
        if (n <= 0xdfff) n -= 0x800;
        return String.fromCodePoint(n);
      }
      if (T?.kind === undefined || T.float) {
        if (T?.kind === "f32") return (rng.u32() >>> 8) / 16777216;
        return rng.f64();
      }
      if (T.big) return rt.$w128(genLarge(rng, 128), T.signed, T.bits);
      if (T.bits === 64) {
        const [lo, hi] = rng.u64();
        return (T.signed ? hi | 0 : hi) * 4294967296 + lo;
      }
      return wrapInt(rng.u32(), T);
    },
    // `rng.gen_range(lo..hi)` / `lo..=hi`.
    range(rng, lo, hi, inclusive, T) {
      if (inclusive ? !(lo <= hi) : !(lo < hi)) throw new CarciniPanic("cannot sample empty range", "<rand>");
      if (T?.float || (T?.kind === undefined && (!Number.isInteger(lo) || !Number.isInteger(hi)))) {
        return floatRange(rng, lo, hi, inclusive, T?.kind === "f32");
      }
      T = T?.kind === undefined ? rt.$numT("i32") : T;
      return intInclusive(rng, lo, inclusive ? hi : hi - (typeof hi === "bigint" ? 1n : 1), T);
    },
    range2(rng, lo, hi, T) {
      return rand.range(rng, lo, hi, false, T);
    },
    // The bundled `Uniform::new_inclusive(lo, hi).sample(rng)` of an integer type (`new(lo, hi)`
    // passes `hi - 1`, as rand 0.8 does).
    // The bundled `Geometric`'s `gen::<u64>() & ((1 << k) - 1)`, from the exact 64 bits.
    lowU64(rng, k) {
      const [lo, hi] = rng.u64();
      return Number(((BigInt(hi) << 32n) | BigInt(lo)) & ((1n << BigInt(k)) - 1n));
    },
    uniformInt(rng, lo, hi, T) {
      return intUniform(rng, lo, hi, T?.kind === undefined ? rt.$numT("i32") : T);
    },
    // The bundled `UniformFloat { low, scale }.sample(rng)`: `value0_1 * scale + low`.
    uniformFloat(rng, low, scale, T) {
      const f32 = T?.kind === "f32";
      const r = f32 ? Math.fround : (x) => x;
      return r(r(unitFloat(rng, f32) * scale) + low);
    },
    // `rng.fill(&mut buf)`: `fill_bytes` over the buffer's bytes, little-endian per element.
    fill(rng, buf, T) {
      if (T?.kind === undefined || T.float || rt.$p(T) === rt.$prims.bool) {
        for (let i = 0; i < buf.length; i++) buf[i] = rand.gen(rng, T);
        return new Res(0, undefined);
      }
      const size = T.big ? 16 : T.bits / 8;
      const bytes = rng.bytes(buf.length * size);
      for (let i = 0; i < buf.length; i++) {
        let v = 0n;
        for (let b = size - 1; b >= 0; b--) v = (v << 8n) | BigInt(bytes[i * size + b]);
        buf[i] = T.big ? rt.$w128(v, T.signed, T.bits) : Number(T.signed ? BigInt.asIntN(size * 8, v) : v);
      }
      return new Res(0, undefined);
    },
    bool(rng, p) {
      if (!(p >= 0 && p <= 1)) throw new CarciniPanic(`p=${rt.$dbgF(p)} is outside range [0.0, 1.0]`, "<rand>");
      return bernoulli(rng, bernoulliInt(p));
    },
    ratio(rng, num, den) {
      if (den === 0 || num > den) throw new CarciniPanic(`p=${num}/${den} is outside range [0, 1]`, "<rand>");
      return bernoulli(rng, num === den ? null : bernoulliInt(num / den));
    },
    // `v.shuffle(&mut rng)`: Fisher-Yates from the end, in place.
    shuffle(v, rng) {
      for (let i = v.length - 1; i > 0; i--) {
        const j = genIndex(rng, i + 1);
        const t = v[i];
        v[i] = v[j];
        v[j] = t;
      }
    },
    choose(v, rng) {
      return v.length === 0 ? null : v[genIndex(rng, v.length)];
    },
    // `v.choose_multiple(&mut rng, n)`: `n` distinct elements (all of them if fewer), as an
    // iterator.
    chooseMultiple(v, rng, n) {
      const idx = indexSample(rng, v.length, Math.min(n, v.length));
      return rt.$iter(idx.map((i) => v[i]));
    },
    // `iter.choose(&mut rng)`, following rand's use of the iterator's `size_hint`: `mode` is
    // "exact" (a Vec's or a range's iterator: one index), "chars" (`s.chars()`: at least a
    // quarter of the bytes left) or neither (a `filter`ed one: reservoir sampling).
    // When the adapters are ones `chooseHint` follows, the iterator is driven as it is, with
    // Rust's `size_hint` read off it as it goes (`chain`, `skip`, `take` over `chars()` ..);
    // `mode` is then unused.
    iterChoose(it, rng, mode) {
      const walked = it instanceof Iter ? chooseHint(it.it, (s) => (it.it = s)) : null;
      if (walked !== null) {
        const next = () => it.it.next();
        const nth = (k) => {
          for (let i = 0; i < k; i++) if (next().done) return null;
          const r = next();
          return r.done ? null : r.value;
        };
        let [lower, upper] = walked();
        if (upper === lower) return lower === 0 ? null : nth(genIndex(rng, lower));
        let consumed = 0;
        let result = null;
        for (;;) {
          if (lower > 1) {
            const ix = genIndex(rng, lower + consumed);
            let skip = lower;
            if (ix < lower) {
              result = nth(ix);
              skip = lower - (ix + 1);
            }
            if (upper === lower) return result;
            consumed += lower;
            if (skip > 0) nth(skip - 1);
          } else {
            const r = next();
            if (r.done) return result;
            consumed += 1;
            if (genIndex(rng, consumed) === 0) result = r.value;
          }
          [lower, upper] = walked();
        }
      }
      const all = Array.from(it);
      const n = all.length;
      let pos = 0;
      let bytesLeft = mode === "chars" ? all.reduce((s, c) => s + utf8Len(c), 0) : 0;
      const hint = () => {
        if (mode === "exact") return [n - pos, n - pos];
        if (mode === "chars") return [Math.floor((bytesLeft + 3) / 4), bytesLeft];
        return [0, null];
      };
      const nth = (k) => {
        if (pos + k >= n) {
          pos = n;
          bytesLeft = 0;
          return null;
        }
        for (let i = 0; i < k; i++) bytesLeft -= mode === "chars" ? utf8Len(all[pos + i]) : 0;
        const x = all[pos + k];
        if (mode === "chars") bytesLeft -= utf8Len(x);
        pos += k + 1;
        return x;
      };
      let [lower, upper] = hint();
      if (upper === lower) return lower === 0 ? null : all[pos + genIndex(rng, lower)];
      let consumed = 0;
      let result = null;
      for (;;) {
        if (lower > 1) {
          const ix = genIndex(rng, lower + consumed);
          let skip = lower;
          if (ix < lower) {
            result = nth(ix);
            skip = lower - (ix + 1);
          }
          if (upper === lower) return result;
          consumed += lower;
          if (skip > 0) nth(skip - 1);
        } else {
          if (pos >= n) return result;
          const elem = nth(0);
          consumed += 1;
          if (genIndex(rng, consumed) === 0) result = elem;
        }
        [lower, upper] = hint();
      }
    },
    iterChooseExact(it, rng) {
      return rand.iterChoose(it, rng, "exact");
    },
    iterChooseChars(it, rng) {
      return rand.iterChoose(it, rng, "chars");
    },
    iterChooseMultiple(it, rng, n) {
      const out = [];
      let i = 0;
      for (const x of it) {
        if (out.length < n) {
          out.push(x);
          continue;
        }
        const k = genIndex(rng, i + 1 + n);
        if (k < n) out[k] = x;
        i++;
      }
      return out;
    },
    nextU32(rng) {
      return rng.u32();
    },
    // `rand::random::<T>()` and friends: on the thread's generator.
    random(T) {
      return rand.gen(rand.thread(), T);
    },
    randomRange(lo, hi, inclusive, T) {
      return rand.range(rand.thread(), lo, hi, inclusive, T);
    },
    randomBool(p) {
      return rand.bool(rand.thread(), p);
    },
    randomRatio(num, den) {
      return rand.ratio(rand.thread(), num, den);
    },
    // (A `u64` is a JS number: rand's 64 bits, rounded past 2^53.)
    nextU64(rng) {
      const [lo, hi] = rng.u64();
      return hi * 4294967296 + lo;
    },
    // `rng.sample(d)` / `rng.sample_iter(d)`: the distribution's own `sample`.
    sampleDist(rng, d) {
      return d.sample(rng);
    },
    sampleDistIter(rng, d) {
      return Iter.of(function* () {
        for (;;) yield d.sample(rng);
      });
    },
  };
  // The distributions whose output is the caller's type, as `rng.sample(StandardNormal)` (the
  // RNG first) or `StandardNormal.sample(&mut rng)` (the RNG second), and their `sample_iter`.
  // rand_distr 0.4.3's `ziggurat_tables.rs` (MIT / Apache-2.0): `StandardNormal` and `Exp1`.
  const zigTables = {
    normx: [3.91075795953709,3.654152885361009,3.4492782985609645,3.320244733839166,3.224575052047029,3.14788928951715,3.083526132001233,3.0278377917686354,2.978603279880845,2.9343668672078542,2.894121053612348,2.8571387308721325,2.822877396825325,2.7909211740007858,2.7609440052788226,2.732685359042827,2.705933656121858,2.680514643284522,2.6562830375755024,2.6331163936303246,2.6109105184875485,2.589575986706995,2.5690354526805366,2.5492215503234608,2.530075232158517,2.5115444416253423,2.4935830412696807,2.4761499396691433,2.4592083743333113,2.4427253181989568,2.426670984935726,2.4110184138996855,2.3957431197804806,2.380822795170626,2.3662370567158186,2.35196722737766,2.3379961487950314,2.324308018869623,2.31088825059985,2.2977233489013296,2.284800802722946,2.272108990226824,2.259637095172218,2.2473750329458078,2.235313384928328,2.2234433400909057,2.2117566428825444,2.200245546609648,2.1889027716247207,2.1777214677386416,2.166695180352646,2.1558178198750633,2.1450836340462036,2.13448718284432,2.1240233156878157,2.113687150684934,2.103474055713147,2.0933796311370503,2.083399693996552,2.0735302635169788,2.0637675478099564,2.054107931648865,2.044547965215733,2.0350843537278087,2.025713947862033,2.0164337349043717,2.007240830558685,1.9981324713565642,1.9891060076155713,1.9801588968985984,1.9712886979317696,1.962493064942462,1.953769742382734,1.945116560006754,1.936531428273759,1.9280123340507183,1.9195573365912288,1.9111645637692822,1.9028322085484464,1.89455852566871,1.8863418285347764,1.8781804862909777,1.8700729210692368,1.8620176053976323,1.8540130597581481,1.8460578502831198,1.8381505865807286,1.8302899196806666,1.8224745400917832,1.8147031759641676,1.8069745913486934,1.7992875845475802,1.79164098655001,1.7840336595472763,1.776464495522345,1.768932414909078,1.7614363653167067,1.753975320315455,1.746548278279493,1.739154261283669,1.7317923140507072,1.7244615029457757,1.7171609150155407,1.709889657069006,1.702646854797614,1.6954316519322385,1.6882432094348587,1.6810807047228233,1.6739433309237604,1.6668302961592867,1.6597408228557895,1.6526741470806485,1.6456295179023603,1.6386061967731111,1.631603456932422,1.6246205828305684,1.6176568695705342,1.6107116223673337,1.603784156023583,1.5968737944202613,1.5899798700216485,1.5831017233934714,1.5762387027333329,1.5693901634125345,1.5625554675284397,1.555733983466555,1.5489250854715355,1.5421281532263476,1.5353425714388431,1.5285677294350246,1.521803020758293,1.5150478427739924,1.508301596278572,1.5015636851127065,1.4948335157777184,1.4881104970546544,1.4813940396253757,1.4746835556950255,1.467978458615231,1.4612781625074078,1.4545820818855233,1.4478896312776697,1.441200224845798,1.4345132760029464,1.4278281970272904,1.4211443986723231,1.4144612897724647,1.4077782768433715,1.4010947636762026,1.3944101509250713,1.3877238356868846,1.381035211072742,1.3743436657700305,1.367648583594318,1.3609493430301018,1.3542453167594306,1.3475358711773593,1.3408203658931521,1.3340981532160836,1.3273685776246247,1.32063097521773,1.313884673146869,1.3071289890273539,1.3003632303274337,1.2935866937335176,1.2867986644897864,1.2799984157103332,1.2731852076618437,1.2663582870146883,1.2595168860601442,1.2526602218912979,1.245787495544998,1.2388978911020274,1.231990574742445,1.225064693752808,1.2181193754817266,1.2111537262399112,1.2041668301405601,1.197157747875586,1.1901255154228016,1.1830691426787607,1.1759876120114898,1.1688798767268338,1.1617448594415742,1.1545814503558518,1.1473885054167339,1.1401648443639958,1.132909248648337,1.1256204592112944,1.118297174115063,1.1109380460092495,1.1035416794202682,1.0961066278476035,1.0886313906495142,1.0811144096988894,1.0735540657878717,1.0659486747575067,1.0582964833260065,1.0505956645862071,1.0428443131393705,1.0350404398286053,1.0271819660307513,1.0192667174605292,1.0112924174349784,1.0032566795395914,0.9951569996299431,0.9869907470938463,0.9787551552889378,0.9704473110588646,0.9620641432176052,0.9536024098755727,0.9450586844625711,0.9364293402808969,0.9277105333962348,0.918898183643735,0.909987953490769,0.9009752244551745,0.8918550707267924,0.8826222295789101,0.8732710680824946,0.8637955455468269,0.8541891710015606,0.8444449549024237,0.8345553540795188,0.8245122087452886,0.8143066701280643,0.8039291169826649,0.7933690588331528,0.7826150232995888,0.7716544242167394,0.7604734064220832,0.7490566620095817,0.7373872114258386,0.7254461409013035,0.7132122851820227,0.7006618410975844,0.6877678927862577,0.6744998228274365,0.660822574234206,0.6466957148843889,0.6320722363750246,0.6168969899962355,0.6011046177439404,0.5846167660937223,0.567338257040473,0.5491517023130268,0.5299097206464951,0.5094233295859334,0.48744396612175434,0.46363433677176324,0.43751840218666266,0.40838913458800075,0.3751213328504657,0.33573751918045946,0.2861745917472605,0.2152418959132738,0],
    normf: [0.000477467764586655,0.001260285930498598,0.002609072746106363,0.004037972593371872,0.005522403299264754,0.00705087547139211,0.008616582769422917,0.0102149714397311,0.011842757857943104,0.013497450601780807,0.015177088307982072,0.01688008315259584,0.01860512127578335,0.020351096230109354,0.022117062707379922,0.023902203305873237,0.025705804008632656,0.027527235669693315,0.02936593975823011,0.03122141719202369,0.0330932194586887,0.03498094146183307,0.03688421568869115,0.03880270740465692,0.04073611065607875,0.04268414491661938,0.044646552251446536,0.046623094902089664,0.048613553216035145,0.05061772386112179,0.05263541827697365,0.054666461325077916,0.05671069010639947,0.058767952921137984,0.060838108349751806,0.06292102443797785,0.06501657797147044,0.06712465382802399,0.06924514439725027,0.07137794905914197,0.07352297371424099,0.07568013035919496,0.07784933670237221,0.08003051581494751,0.08222359581349568,0.08442850957065466,0.08664519445086778,0.08887359206859423,0.09111364806670073,0.09336531191302662,0.09562853671335333,0.09790327903921563,0.10018949876917202,0.10248715894230627,0.10479622562286706,0.10711666777507288,0.10944845714721002,0.11179156816424558,0.11414597782825521,0.11651166562603701,0.1188886134433457,0.12127680548523544,0.1236762282020514,0.12608687022065035,0.12850872228047364,0.13094177717412817,0.13338602969216284,0.13584147657175735,0.13830811644906432,0.1407859498149683,0.14327497897404712,0.14577520800653793,0.14828664273312872,0.15080929068241017,0.15334316106083767,0.15588826472506456,0.15844461415652022,0.16101222343811766,0.16359110823298295,0.16618128576511007,0.16878277480185033,0.17139559563815562,0.17401977008249936,0.17665532144440665,0.1793022745235304,0.1819606556002165,0.18463049242750454,0.18731181422451693,0.19000465167119307,0.1927090369043288,0.1954250035148856,0.1981525865465381,0.20089182249543133,0.2036427493111215,0.2064054063986793,0.20917983462193565,0.21196607630785294,0.2147641752520085,0.21757417672517837,0.2203961274810116,0.2232300757647896,0.22607607132326488,0.22893416541557748,0.23180441082524852,0.2346868618732527,0.23758157443217368,0.2404886059414491,0.243408015423712,0.24633986350223877,0.2492842124195167,0.25224112605694377,0.25521066995567715,0.258192911338648,0.2611879191337637,0.26419576399831757,0.26721651834463184,0.27025025636696,0.2732970540696758,0.27635698929678126,0.2794301417627653,0.2825165930848494,0.2856164268166581,0.28872972848335393,0.291856585618281,0.29499708780116257,0.29815132669790134,0.3013193961020341,0.3045013919778963,0.30769741250555377,0.3109075581275637,0.31413193159763014,0.3173706380312224,0.32062378495823013,0.323891482377732,0.3271738428149586,0.3304709813805371,0.3337830158321085,0.3371100666384128,0.34045225704594545,0.34380971314829134,0.3471825639582515,0.3505709414828812,0.35397498080156925,0.3573948201472905,0.36083060099117575,0.3642824681305496,0.3677505697805962,0.37123505766982134,0.3747360871394914,0.3782538172472381,0.38178841087503135,0.38534003484173396,0.3889088600204646,0.39249506146101076,0.3960988185175471,0.39972031498193167,0.4033597392228689,0.40701728433124795,0.4106931482719832,0.4143875340427068,0.4181006498396846,0.4218327092313533,0.4255839313399006,0.4293545410313415,0.43314476911457406,0.4369548525499293,0.4407850346677699,0.44463556539772775,0.44850670150921407,0.4523987068638825,0.45631185268077357,0.4602464178149235,0.46420268905027884,0.46818096140782217,0.47218153846988326,0.4762047327216838,0.4802508659112497,0.4843202694289116,0.48841328470771206,0.49253026364614866,0.4966715690547963,0.5008375751284821,0.5050286679458288,0.5092452459981361,0.513487720749743,0.5177565172322006,0.5220520746747949,0.5263748471741867,0.5307253044061939,0.5351039323830196,0.5395112342595446,0.5439477311926499,0.5484139632579211,0.5529104904285199,0.5574378936214863,0.5619967758172779,0.5665877632589518,0.571211506738075,0.5758686829752105,0.5805599961036835,0.5852861792663003,0.590047996335792,0.5948462437709913,0.5996817526221677,0.6045553907005495,0.6094680649288954,0.6144207238920768,0.6194143606090392,0.6244500155502742,0.6295287799281283,0.63465179929096,0.639820277456439,0.6450354808242519,0.6502987431142946,0.6556114705832247,0.6609751477802414,0.6663913439123806,0.6718617199007664,0.6773880362225131,0.6829721616487914,0.6886160830085271,0.6943219161300326,0.7000919181404901,0.7059285013367974,0.7118342488823585,0.7178119326349014,0.7238645334728816,0.7299952645658024,0.7362075981312667,0.7425052963446362,0.7488924472237267,0.7553735065117545,0.7619533468415465,0.7686373158033348,0.7754313049861383,0.7823418326598619,0.7893761435711986,0.7965423304282546,0.8038494831763895,0.8113078743182199,0.8189291916094148,0.8267268339520942,0.8347162929929304,0.8429156531184411,0.8513462584651237,0.8600336212030086,0.8690086880437932,0.8783096558161468,0.8879846607633999,0.898095921906304,0.9087264400605629,0.9199915050483602,0.9320600759689902,0.945198953453078,0.9598790918124159,0.9771017012827313,1],
    expx: [8.697117470131053,7.69711747013105,6.941033629377213,6.47837849383257,6.144164665772473,5.8821443157954,5.666410167454034,5.4828906275260625,5.323090505754398,5.1814872813015,5.054288489981304,4.9387770859012505,4.832939741025112,4.735242996601741,4.644491885420085,4.559737061707351,4.480211746528422,4.405287693473573,4.334443680317273,4.267242480277366,4.203313713735184,4.1423408656640515,4.084051310408298,4.028208544647937,3.974606066673789,3.9230625001354897,3.873417670399509,3.8255294185223367,3.779270992411668,3.7345288940397974,3.691201090237419,3.6491955157608538,3.6084288131289095,3.568825265648337,3.5303158891293434,3.4928376547740596,3.45633282113276,3.42074835725112,3.386035442460301,3.3521490309001094,3.319047470970748,3.2866921715990687,3.25504730857045,3.224079565286264,3.1937579032122403,3.164053358025973,3.1349388580844404,3.1063890623398245,3.0783802152540902,3.050890016615455,3.0238975044556766,2.9973829495161306,2.9713277599210897,2.9457143948950457,2.920526286512741,2.895747768600142,2.8713640120155364,2.847360965635189,2.8237253024500353,2.800444370250738,2.7775061464397566,2.7548991965623446,2.7326126361947,2.7106360958679288,2.6889596887418037,2.6675739807732666,2.646469963151809,2.6256390267977885,2.6050729387408356,2.5847638202141408,2.5647041263169053,2.54488662711187,2.525304390037828,2.505950763528594,2.4868193617402095,2.467904050297365,2.4491989329782498,2.4306983392644197,2.4123968126888706,2.394289099921458,2.3763701405361406,2.3586350574093373,2.3410791477030344,2.3236978743901964,2.30648685828358,2.2894418705322694,2.272558825553155,2.255833774367219,2.239262898312909,2.222842503111037,2.206569013257664,2.19043896672322,2.1744490099377747,2.158595893043886,2.142876465399842,2.1272876713173683,2.111826546019042,2.096490211801715,2.081275874393225,2.0661808194905755,2.051202409468585,2.0363380802487696,2.021585338318926,2.0069417578945186,1.9924049782135766,1.9779727009573604,1.9636426877895483,1.949412758007185,1.9352807862970514,1.921244700591528,1.9073024800183875,1.8934521529393082,1.8796917950722112,1.866019527692828,1.8524335159111756,1.83893196701888,1.8255131289035198,1.8121752885263906,1.7989167704602909,1.785735935484126,1.7726311792313056,1.7596009308890748,1.7466436519460744,1.7337578349855716,1.7209420025219353,1.7081947058780578,1.695514524101538,1.682900062917554,1.6703499537164521,1.6578628525741728,1.6454374393037237,1.6330724165359913,1.620766508828258,1.6085184617988584,1.5963270412864834,1.584191032532689,1.5721092393862297,1.560080483527888,1.5481036037145135,1.536177455041032,1.5243009082192263,1.512472848872117,1.5006921768428167,1.488957805516746,1.4772686611561339,1.4656236822457454,1.4540218188487934,1.4424620319720125,1.4309432929388797,1.4194645827699832,1.4080248915695357,1.3966232179170421,1.385258568263122,1.3739299563284906,1.3626364025050868,1.3513769332583352,1.3401505805295046,1.3289563811371166,1.3177933761763247,1.3066606104151741,1.295557131686601,1.2844819902750126,1.2734342382962411,1.2624129290696153,1.2514171164808525,1.2404458543344066,1.229498195693849,1.2185731922087901,1.2076698934267611,1.196787346088403,1.1859245934042022,1.1750806743109117,1.164254622705679,1.1534454666557747,1.1426522275816728,1.1318739194110785,1.1211095477013302,1.110358108727411,1.0996185885325973,1.0888899619385468,1.0781711915113723,1.0674612264799677,1.0567590016025514,1.0460634359770442,1.0353734317905285,1.0246878730026172,1.0140056239570965,1.0033255279156967,0.9926464055072759,0.9819670530850626,0.9712862409839033,0.9606027116686665,0.949915177764076,0.9392223199552623,0.9285227847472104,0.9178151820700443,0.9070980827156903,0.8963700155898899,0.8856294647617515,0.8748748662910251,0.8641046048110045,0.8533170098423734,0.8425103518103685,0.8316828377342732,0.8208326065544118,0.8099577240574183,0.7990561773554872,0.7881258688694924,0.7771646097591297,0.7661701127354347,0.7551399841819822,0.7440717155005081,0.7329626735843654,0.7218100903087562,0.710611050909655,0.699362481103232,0.6880611327737478,0.6767035680295226,0.6652861413926779,0.653804979847665,0.6422559604245364,0.6306346849334903,0.6189364513948761,0.6071562216203,0.5952885842915029,0.5833277127487695,0.5712673165325883,0.5591005855115406,0.5468201251633106,0.5344178812371656,0.521885051592135,0.5092119824436544,0.49638804551867116,0.48340149165346186,0.470239275082169,0.45688684093142024,0.4433278660735524,0.4295439402254107,0.41551416960035636,0.40121467889627777,0.3866179779411196,0.37169214532991723,0.3563997602583938,0.3406964810648491,0.32452911701690945,0.30783295467493216,0.2905279554912304,0.2725131854784647,0.253658363385912,0.23379048305967473,0.21267151063096662,0.18995868962243184,0.16512762256418728,0.1373049809400126,0.10483850756581878,0.06385216381500157,0],
    expf: [0.000167066692307963,0.000454134353841497,0.000967269282327174,0.001536299780301573,0.002145967743718907,0.002788798793574076,0.003460264777836904,0.004157295120833797,0.004877655983542396,0.005619642207205489,0.006381905937319183,0.007163353183634991,0.007963077438017043,0.008780314985808977,0.009614413642502212,0.01046481018102998,0.0113310135978346,0.012212592426255378,0.013109164931254991,0.014020391403181943,0.014945968011691148,0.015885621839973156,0.01683910682603994,0.017806200410911355,0.018786700744696024,0.01978042433800974,0.020787204072578114,0.02180688750428358,0.02283933540638524,0.023884420511558174,0.024942026419731787,0.02601204664513422,0.027094383780955803,0.028188948763978646,0.02929566022463741,0.03041444391046662,0.03154523217289362,0.032687963508959555,0.03384258215087436,0.03500903769739743,0.03618728478193144,0.03737728277295938,0.03857899550307487,0.03979239102337414,0.04101744138041484,0.042254122413316254,0.0435024135688882,0.04476229773294329,0.046033761076175184,0.04731679291318156,0.048611385573379504,0.04991753428270638,0.05123523705512628,0.052564494593071685,0.05390531019604608,0.05525768967669703,0.05662164128374287,0.05799717563120066,0.05938430563342028,0.06078304644547966,0.062193415408541036,0.06361543199980738,0.0650491177867538,0.06649449638533982,0.06795159342193664,0.06942043649872878,0.07090105516237184,0.07239348087570875,0.07389774699236475,0.07541388873405841,0.07694194317048052,0.07848194920160644,0.0800339475423199,0.08159798070923742,0.0831740930096324,0.08476233053236815,0.08636274114075693,0.08797537446727023,0.08960028191003289,0.0912375166310402,0.09288713355604357,0.09454918937605587,0.09622374255043283,0.09791085331149221,0.09961058367063713,0.10132299742595363,0.1030481601712577,0.10478613930657014,0.10653700405000163,0.10830082545103376,0.11007767640518536,0.11186763167005628,0.11367076788274429,0.1154871635786335,0.11731689921155553,0.11916005717532764,0.12101672182667479,0.12288697950954511,0.12477091858083093,0.12666862943751067,0.1285802045452282,0.13050573846833077,0.1324453279013875,0.1343990717022136,0.13636707092642883,0.13834942886358018,0.1403462510748624,0.14235764543247215,0.14438372216063472,0.1464245938783449,0.14848037564386674,0.15055118500103984,0.1526371420274428,0.15473836938446803,0.15685499236936515,0.15898713896931413,0.16113493991759195,0.16329852875190173,0.16547804187493592,0.16767361861725008,0.16988540130252755,0.17211353531531998,0.1743581691713534,0.17661945459049483,0.17889754657247828,0.18119260347549626,0.18350478709776744,0.18583426276219708,0.18818119940425426,0.19054576966319536,0.1929281499767713,0.1953285206795632,0.19774706610509882,0.2001839746919112,0.20263943909370896,0.20511365629383765,0.20760682772422198,0.21011915938898823,0.21265086199297822,0.21520215107537863,0.21777324714870047,0.22036437584335944,0.2229757680581201,0.22560766011668396,0.22826029393071662,0.23093391716962736,0.2336287834374333,0.23634515245705956,0.2390832902624491,0.24184346939887713,0.24462596913189202,0.24743107566532754,0.25025908236886224,0.2531102900156294,0.2559850070304153,0.2588835497490162,0.2618062426893629,0.26475341883506215,0.26772541993204474,0.27072259679905997,0.2737453096528029,0.2767939284485173,0.27986883323697287,0.28297041453878075,0.2860990737370768,0.2892552234896777,0.29243928816189263,0.29565170428126125,0.29889292101558185,0.3021634006756935,0.30546361924459026,0.3087940669345602,0.3121552487741796,0.31554768522712895,0.31897191284495724,0.3224284849560892,0.32591797239355635,0.32944096426413644,0.3329980687618091,0.3365899140286777,0.3402171490667802,0.3438804447045026,0.34758049462163715,0.35131801643748345,0.3550937528667876,0.35890847294875,0.362762973354818,0.3666580797815144,0.3705946484351462,0.3745735676159024,0.37859575940958107,0.38266218149601006,0.38677382908413793,0.3909317369847974,0.39513698183329043,0.39939068447523135,0.40369401253053055,0.4080481831520327,0.41245446599716146,0.4169141864330032,0.4214287289976169,0.4259995411430347,0.43062813728845917,0.4353161032156369,0.4400651008423542,0.44487687341454885,0.44975325116275533,0.45469615747461584,0.459707615642138,0.4647897562504265,0.4699448252839603,0.4751751930373777,0.48048336393045454,0.48587198734188525,0.49134386959403287,0.4969019872415499,0.5025495018413481,0.5082897764106432,0.5141263938147489,0.5200631773682339,0.5261042139836201,0.5322538802630437,0.5385168720028622,0.5448982376724401,0.5514034165406417,0.5580382822625879,0.5648091929124006,0.5717230486648262,0.5787873586028454,0.5860103184772684,0.5934009016917338,0.6009689663652326,0.6087253820796223,0.6166821809152079,0.6248527387036662,0.6332519942143664,0.6418967164272664,0.6508058334145714,0.6600008410790001,0.6695063167319252,0.6793505722647658,0.6895664961170784,0.7001926550827886,0.7112747608050765,0.7228676595935725,0.735038092431424,0.7478686219851957,0.7614633888498968,0.7759568520401162,0.7915276369724963,0.808421651523009,0.8269932966430511,0.8477855006239905,0.8717043323812047,0.9004699299257477,0.9381436808621765,1],
  };
  // A `chars()` source for `chooseHint`: its chars, with the bytes left counted.
  class CharsHintIt extends AdapterIt {
    constructor(src) {
      super();
      this.a = Array.from(iterable(src));
      this.i = 0;
      this.bytes = this.a.reduce((s, c) => s + utf8Len(c), 0);
    }
    next() {
      if (this.i >= this.a.length) return DONE;
      const x = this.a[this.i++];
      this.bytes -= utf8Len(x);
      return { value: x, done: false };
    }
  }
  // Rust's `size_hint()` of the runtime iterator `x` (`set` puts a replacement in its place), as
  // a function giving `[lower, upper]` (upper null for `None`) as it's used up; null for an
  // adapter or source not followed here. A string's chars are swapped for a `CharsHintIt`.
  const chooseHint = (x, set) => {
    if (x instanceof ArrayIt) {
      return () => {
        const n = Math.max(0, x.end - x.i);
        return [n, n];
      };
    }
    if (x instanceof RangeIt) {
      return () => {
        const n = Math.max(0, Number(x.end) - Number(x.i));
        return [n, n];
      };
    }
    if (Object.prototype.toString.call(x) === "[object String Iterator]") {
      const c = new CharsHintIt(x);
      set(c);
      return () => [Math.floor((c.bytes + 3) / 4), c.bytes];
    }
    const inner = () => chooseHint(x.src, (s) => (x.src = s));
    if (x instanceof MapIt || x instanceof EnumerateIt) return inner();
    if (x instanceof FilterIt || x instanceof FilterMapIt) {
      const h = inner();
      return h && (() => [0, h()[1]]);
    }
    if (x instanceof TakeIt) {
      const h = inner();
      return (
        h &&
        (() => {
          if (x.n <= 0) return [0, 0];
          const [lo, hi] = h();
          return [Math.min(lo, x.n), hi !== null && hi < x.n ? hi : x.n];
        })
      );
    }
    if (x instanceof SkipIt) {
      const h = inner();
      return (
        h &&
        (() => {
          const [lo, hi] = h();
          return [Math.max(0, lo - x.n), hi === null ? null : Math.max(0, hi - x.n)];
        })
      );
    }
    if (x instanceof ChainIt) {
      const ha = chooseHint(x.a, (s) => (x.a = s));
      // (`other` is iterated once `a` runs out: `items(other)`, which for an `Iter` is its
      // iterator, so the swapped one.)
      if (Array.isArray(x.other) && x.other[VIEW] === undefined) x.other = new Iter(new ArrayIt(x.other, 0, x.other.length));
      const o = x.other;
      const hb = ha && o instanceof Iter ? chooseHint(o.it, (s) => (o.it = s)) : null;
      if (hb === null) return null;
      return () => {
        if (x.second !== null) return hb();
        const [la, ua] = ha();
        const [lb, ub] = hb();
        return [la + lb, ua === null || ub === null ? null : ua + ub];
      };
    }
    if (x instanceof StepByIt) {
      // (`first`: the source's next item comes next; after it, every `n`th.)
      const h = inner();
      const f = (k) => (x.first ? (k === 0 ? 0 : 1 + Math.floor((k - 1) / x.n)) : Math.floor(k / x.n));
      return (
        h &&
        (() => {
          const [lo, hi] = h();
          return [f(lo), hi === null ? null : f(hi)];
        })
      );
    }
    if (x instanceof ZipIt) {
      const ha = chooseHint(x.a, (s) => (x.a = s));
      const hb = ha && chooseHint(x.b, (s) => (x.b = s));
      return (
        hb &&
        (() => {
          const [la, ua] = ha();
          const [lb, ub] = hb();
          return [Math.min(la, lb), ua === null ? ub : ub === null ? ua : Math.min(ua, ub)];
        })
      );
    }
    // (Rust's `Cycle` reads its hint off a clone of the source as it was: empty, or endless.)
    if (x instanceof CycleIt) {
      if (x.i >= 0 || x.seen.length > 0) return null;
      const h = inner();
      if (h === null) return null;
      const [lo, hi] = h();
      const c = lo === 0 ? [0, hi === 0 ? 0 : null] : [Infinity, null];
      return () => c;
    }
    // `flat_map` / `flatten`: the current inner iterator's hint, with an upper bound only once
    // the source is used up. (Each inner one is made through `hint`, so its hint is followed;
    // one not followed here counts as `(0, None)`.) Inner arrays of one length (`size`, from
    // their type) count the source's items still to come by it, as Rust's do.
    if (x instanceof FlatMapIt) {
      if (x.inner !== null) return null;
      const ho = inner();
      if (ho === null) return null;
      let hi = null;
      x.hint = (y) => {
        const v = items(y);
        const box = { it: Array.isArray(v) && v[VIEW] === undefined ? new ArrayIt(v, 0, v.length) : v[Symbol.iterator]() };
        hi = chooseHint(box.it, (s) => (box.it = s));
        return box.it;
      };
      return () => {
        const [flo, fhi] = x.inner === null ? [0, 0] : hi === null ? [0, null] : hi();
        const [olo, ohi] = ho();
        if (x.size !== null) {
          const n = x.size;
          return [olo * n + flo, fhi === null || ohi === null ? null : fhi + ohi * n];
        }
        return [flo, olo === 0 && ohi === 0 ? fhi : null];
      };
    }
    return null;
  };
  // `Open01` as rand 0.8 builds it: 52 (f32: 23) bits as the mantissa of a number in [1, 2),
  // less 1 - EPSILON / 2.
  const open01 = (rng, T) => {
    if (T?.kind === "f32") return 1 + (rng.u32() >>> 9) / 8388608 - (1 - 5.960464477539063e-8);
    const [lo, hi] = rng.u64();
    return 1 + (hi * 1048576 + (lo >>> 12)) / 4503599627370496 - (1 - 1.1102230246251565e-16);
  };
  // rand_distr 0.4's ziggurat, word for word: the low 8 bits of one `next_u64()` pick the layer,
  // its top 52 the position in it.
  const ziggurat = (rng, symmetric, xTab, fTab, pdf, zeroCase) => {
    for (;;) {
      const [lo, hi] = rng.u64();
      const i = lo & 0xff;
      const m = hi * 1048576 + (lo >>> 12);
      const u = symmetric ? 2 + m / 2251799813685248 - 3 : 1 + m / 4503599627370496 - (1 - 1.1102230246251565e-16);
      const x = u * xTab[i];
      if ((symmetric ? Math.abs(x) : x) < xTab[i + 1]) return x;
      if (i === 0) return zeroCase(rng, u);
      if (fTab[i + 1] + (fTab[i] - fTab[i + 1]) * rng.f64() < pdf(x)) return x;
    }
  };
  const unitDists = {
    standard: (rng, d, T) => (typeof T === "function" && typeof d?.sample === "function" ? d.sample(rng) : rand.gen(rng, T)),
    // (Both sample an f64; an f32 is that rounded, as in rand_distr.)
    standardNormal: (rng) =>
      ziggurat(
        rng,
        true,
        zigTables.normx,
        zigTables.normf,
        (x) => Math.exp((-x * x) / 2),
        (rng, u) => {
          const r = 3.654152885361009;
          let x = 1;
          let y = 0;
          while (-2 * y < x * x) {
            x = Math.log(open01(rng)) / r;
            y = Math.log(open01(rng));
          }
          return u < 0 ? x - r : r - x;
        },
      ),
    exp1: (rng) =>
      ziggurat(
        rng,
        false,
        zigTables.expx,
        zigTables.expf,
        (x) => Math.exp(-x),
        (rng) => 7.69711747013105 - Math.log(rng.f64()),
      ),
    open01: (rng, d, T) => open01(rng, T),
    openClosed01: (rng, d, T) => {
      if (T?.kind === "f32") return ((rng.u32() >>> 8) + 1) / 16777216;
      const [lo, hi] = rng.u64();
      return (hi * 2097152 + (lo >>> 11) + 1) / 9007199254740992;
    },
  };
  for (const [name, f] of Object.entries(unitDists)) {
    const one = (a, b, T) => {
      const [rng, d] = a instanceof RandRng ? [a, b] : [b, a];
      const v = f(rng, d, T);
      return T?.kind === "f32" ? Math.fround(v) : v;
    };
    rand[name] = one;
    rand[name + "Iter"] = (a, b, T) =>
      Iter.of(function* () {
        for (;;) yield one(a, b, T);
      });
  }
  rt.$rand = rand;
  // The bundled `itertools` crate's `Itertools` methods, on the runtime's iterators: lazy where
  // itertools is lazy, by Rust's equality (`key`) and order (`cmp`).
  const lazy = (g) => new Iter(g());
  const itertools = {
    join(it, sep) {
      let out = "";
      let first = true;
      for (const x of it) {
        if (!first) out += sep;
        out += rt.$disp(x);
        first = false;
      }
      return out;
    },
    collectVec(it) {
      return Array.from(it);
    },
    sorted(it) {
      return rt.$iter(Array.from(it).sort(cmp));
    },
    sortedBy(it, f) {
      return rt.$iter(Array.from(it).sort((a, b) => f(a, b)));
    },
    sortedByKey(it, f) {
      return rt.$iter(Array.from(it).sort((a, b) => cmp(f(a), f(b))));
    },
    sortedByCachedKey(it, f) {
      const ks = Array.from(it, (x) => [f(x), x]);
      return rt.$iter(ks.sort((a, b) => cmp(a[0], b[0])).map((p) => p[1]));
    },
    unique(it) {
      return itertools.uniqueBy(it, (x) => x);
    },
    uniqueBy(it, f) {
      return lazy(function* () {
        const seen = new Set();
        for (const x of it) {
          const k = key(f(x));
          if (!seen.has(k)) {
            seen.add(k);
            yield x;
          }
        }
      });
    },
    dedup(it) {
      return lazy(function* () {
        let first = true;
        let last;
        for (const x of it) {
          if (first || !eq(last, x)) yield x;
          last = x;
          first = false;
        }
      });
    },
    // Each value seen a second time, once.
    duplicates(it) {
      return lazy(function* () {
        const seen = new Map();
        for (const x of it) {
          const k = key(x);
          const n = seen.get(k) ?? 0;
          if (n === 1) yield x;
          seen.set(k, n + 1);
        }
      });
    },
    // `tuple_windows::<(_, _)>()`: overlapping `n`-tuples (arrays).
    tupleWindows(it, n) {
      return lazy(function* () {
        const w = [];
        for (const x of it) {
          w.push(x);
          if (w.length > n) w.shift();
          if (w.length === n) yield w.map(clone);
        }
      });
    },
    circularTupleWindows(it, n) {
      return lazy(function* () {
        const xs = Array.from(it);
        if (xs.length === 0) return;
        for (let i = 0; i < xs.length; i++) {
          const t = [];
          for (let j = 0; j < n; j++) t.push(clone(xs[(i + j) % xs.length]));
          yield t;
        }
      });
    },
    tuples(it, n) {
      return lazy(function* () {
        let t = [];
        for (const x of it) {
          t.push(x);
          if (t.length === n) {
            yield t;
            t = [];
          }
        }
      });
    },
    // Index lists of `combinations(k)`, in itertools' (lexicographic) order.
    combinations(it, k) {
      const pool = Array.from(it);
      return lazy(function* () {
        const n = pool.length;
        if (k > n) return;
        const idx = Array.from({ length: k }, (_, i) => i);
        for (;;) {
          yield idx.map((i) => clone(pool[i]));
          let i = k - 1;
          while (i >= 0 && idx[i] === i + n - k) i--;
          if (i < 0) return;
          idx[i]++;
          for (let j = i + 1; j < k; j++) idx[j] = idx[j - 1] + 1;
        }
      });
    },
    combinationsWithReplacement(it, k) {
      const pool = Array.from(it);
      return lazy(function* () {
        const n = pool.length;
        if (n === 0 && k > 0) return;
        const idx = new Array(k).fill(0);
        for (;;) {
          yield idx.map((i) => clone(pool[i]));
          let i = k - 1;
          while (i >= 0 && idx[i] === n - 1) i--;
          if (i < 0) return;
          const v = idx[i] + 1;
          for (let j = i; j < k; j++) idx[j] = v;
        }
      });
    },
    permutations(it, k) {
      const pool = Array.from(it);
      return lazy(function* () {
        const n = pool.length;
        if (k > n) return;
        const used = new Array(n).fill(false);
        const cur = [];
        function* go() {
          if (cur.length === k) {
            yield cur.map((i) => clone(pool[i]));
            return;
          }
          for (let i = 0; i < n; i++) {
            if (used[i]) continue;
            used[i] = true;
            cur.push(i);
            yield* go();
            cur.pop();
            used[i] = false;
          }
        }
        yield* go();
      });
    },
    // By size, then in combinations' order.
    powerset(it) {
      const pool = Array.from(it);
      return lazy(function* () {
        for (let k = 0; k <= pool.length; k++) yield* itertools.combinations(pool, k);
      });
    },
    cartesianProduct(it, other) {
      const ys = Array.from(items(other));
      return lazy(function* () {
        for (const x of it) for (const y of ys) yield [clone(x), clone(y)];
      });
    },
    multiCartesianProduct(it) {
      const pools = Array.from(it, (p) => Array.from(items(p)));
      return lazy(function* () {
        if (pools.length === 0 || pools.some((p) => p.length === 0)) return;
        const idx = new Array(pools.length).fill(0);
        for (;;) {
          yield idx.map((i, j) => clone(pools[j][i]));
          let j = pools.length - 1;
          while (j >= 0 && ++idx[j] === pools[j].length) idx[j--] = 0;
          if (j < 0) return;
        }
      });
    },
    interleave(it, other) {
      const b = items(other)[Symbol.iterator]();
      const a = it[Symbol.iterator]();
      return lazy(function* () {
        let aDone = false;
        let bDone = false;
        while (!aDone || !bDone) {
          if (!aDone) {
            const r = a.next();
            if (r.done) aDone = true;
            else yield r.value;
          }
          if (!bDone) {
            const r = b.next();
            if (r.done) bDone = true;
            else yield r.value;
          }
        }
      });
    },
    intersperse(it, sep) {
      return lazy(function* () {
        let first = true;
        for (const x of it) {
          if (!first) yield clone(sep);
          yield x;
          first = false;
        }
      });
    },
    // `it.set_from(src)` over `iter_mut()`: slots (numbers, strings, bools) are set, objects
    // replaced in place; the number assigned.
    setFromSlots(it, src) {
      const s = items(src)[Symbol.iterator]();
      let n = 0;
      for (const slot of it) {
        const r = s.next();
        if (r.done) break;
        slot[1] = r.value;
        n++;
      }
      return n;
    },
    setFrom(it, src) {
      const s = items(src)[Symbol.iterator]();
      let n = 0;
      for (const x of it) {
        const r = s.next();
        if (r.done) break;
        rt.$replace(x, r.value);
        n++;
      }
      return n;
    },
    merge(it, other) {
      const xs = Array.from(it);
      const ys = Array.from(items(other));
      const out = [];
      let i = 0;
      let j = 0;
      while (i < xs.length && j < ys.length) out.push(cmp(ys[j], xs[i]) < 0 ? ys[j++] : xs[i++]);
      return rt.$iter(out.concat(xs.slice(i), ys.slice(j)));
    },
    zipEq(it, other, loc) {
      const a = it[Symbol.iterator]();
      const b = items(other)[Symbol.iterator]();
      return lazy(function* () {
        for (;;) {
          const x = a.next();
          const y = b.next();
          if (x.done && y.done) return;
          if (x.done || y.done) throw new CarciniPanic("itertools: .zip_eq() reached end of one iterator before the other", loc);
          yield [x.value, y.value];
        }
      });
    },
    takeWhileInclusive(it, p) {
      return lazy(function* () {
        for (const x of it) {
          yield x;
          if (!p(x)) return;
        }
      });
    },
    positions(it, p) {
      return lazy(function* () {
        let i = 0;
        for (const x of it) {
          if (p(x)) yield i;
          i++;
        }
      });
    },
    dropping(it, n) {
      const i = it[Symbol.iterator]();
      for (let k = 0; k < n && !i.next().done; k++);
      return new Iter(i);
    },
    counts(it) {
      return itertools.countsBy(it, (x) => x);
    },
    countsBy(it, f) {
      const m = new HashMap();
      for (const x of it) {
        const k = f(x);
        m.$insert(k, (m.$get(k) ?? 0) + 1);
      }
      return m;
    },
    allEqual(it) {
      let first = true;
      let v;
      for (const x of it) {
        if (first) v = x;
        else if (!eq(v, x)) return false;
        first = false;
      }
      return true;
    },
    allUnique(it) {
      const seen = new Set();
      for (const x of it) {
        const k = key(x);
        if (seen.has(k)) return false;
        seen.add(k);
      }
      return true;
    },
    contains(it, v) {
      for (const x of it) if (eq(x, v)) return true;
      return false;
    },
    findPosition(it, p) {
      let i = 0;
      for (const x of it) {
        if (p(x)) return [i, x];
        i++;
      }
      return null;
    },
    // `minmax()` and friends, as itertools' `minmax_impl` (two items at a time; the first
    // minimum and the last maximum), into the prelude's `MinMaxResult` class `M`.
    minmaxImpl(it, key, lt, M) {
      const i = it[Symbol.iterator]();
      const a = i.next();
      if (a.done) return M.NoElements;
      const b = i.next();
      if (b.done) return M.OneElement(a.value);
      const [x, y] = [a.value, b.value];
      const [xk, yk] = [key(x), key(y)];
      let [min, max, mink, maxk] = !lt(y, x, yk, xk) ? [x, y, xk, yk] : [y, x, yk, xk];
      for (;;) {
        const f = i.next();
        if (f.done) break;
        const first = f.value;
        const fk = key(first);
        const s = i.next();
        if (s.done) {
          if (lt(first, min, fk, mink)) min = first;
          else if (!lt(first, max, fk, maxk)) max = first;
          break;
        }
        const second = s.value;
        const sk = key(second);
        const [lo, lok, hi, hik] = !lt(second, first, sk, fk)
          ? [first, fk, second, sk]
          : [second, sk, first, fk];
        if (lt(lo, min, lok, mink)) [min, mink] = [lo, lok];
        if (!lt(hi, max, hik, maxk)) [max, maxk] = [hi, hik];
      }
      return M.MinMax(min, max);
    },
    minmax(it, M) {
      return itertools.minmaxImpl(it, () => undefined, (x, y) => cmp(x, y) < 0, M);
    },
    minmaxBy(it, f, M) {
      return itertools.minmaxImpl(it, () => undefined, (x, y) => f(x, y) < 0, M);
    },
    minmaxByKey(it, f, M) {
      return itertools.minmaxImpl(it, f, (x, y, xk, yk) => cmp(xk, yk) < 0, M);
    },
    // `exactly_one()`: `Ok` of the one item, else `Err` of the prelude's `ExactlyOneError`
    // (`E`) holding what was taken (everything, past two).
    exactlyOne(it, E) {
      const i = it[Symbol.iterator]();
      const a = i.next();
      if (a.done) return rt.Err(new E([], false));
      const b = i.next();
      if (b.done) return rt.Ok(a.value);
      const rest = [a.value, b.value];
      for (let n = i.next(); !n.done; n = i.next()) rest.push(n.value);
      return rt.Err(new E(rest, true));
    },
    // `fold_while(init, f)`: stops at the first `Done` (the prelude's `FoldWhile`, `W`), leaving
    // the rest of the items in the iterator.
    foldWhile(it, init, f, W) {
      const i = it[Symbol.iterator]();
      let acc = init;
      for (let n = i.next(); !n.done; n = i.next()) {
        const r = f(acc, n.value);
        if (r.$tag === 1) return r;
        acc = r[0];
      }
      return W.Continue(acc);
    },
    // `kmerge()` / `kmerge_by(less)`: itertools' heap of (head, rest) pairs, so equal items come
    // out in the same order.
    kmerge(it) {
      return itertools.kmergeBy(it, (a, b) => cmp(a, b) < 0);
    },
    kmergeBy(it, less) {
      const heap = [];
      for (const src of it) {
        const tail = items(src)[Symbol.iterator]();
        const h = tail.next();
        if (!h.done) heap.push({ head: h.value, tail });
      }
      const lt = (a, b) => less(heap[a].head, heap[b].head);
      const swap = (a, b) => ([heap[a], heap[b]] = [heap[b], heap[a]]);
      const sift = (index) => {
        let pos = index;
        let child = 2 * pos + 1;
        while (child + 1 < heap.length) {
          if (lt(child + 1, child)) child++;
          if (!lt(child, pos)) return;
          swap(pos, child);
          pos = child;
          child = 2 * pos + 1;
        }
        if (child + 1 === heap.length && lt(child, pos)) swap(pos, child);
      };
      for (let i = (heap.length >> 1) - 1; i >= 0; i--) sift(i);
      return lazy(function* () {
        while (heap.length) {
          const top = heap[0];
          const result = top.head;
          const n = top.tail.next();
          if (!n.done) top.head = n.value;
          else {
            const last = heap.pop();
            if (heap.length) heap[0] = last;
          }
          sift(0);
          yield result;
        }
      });
    },
    kSmallest(it, k) {
      return rt.$iter(Array.from(it).sort(cmp).slice(0, k));
    },
    kLargest(it, k) {
      return rt.$iter(Array.from(it).sort((a, b) => cmp(b, a)).slice(0, k));
    },
    // `chunk_by(key)`: runs of equal keys, as (key, the run's iterator).
    chunkBy(it, f) {
      return lazy(function* () {
        let run = null;
        let k;
        for (const x of it) {
          const kx = f(x);
          if (run !== null && eq(k, kx)) run.push(x);
          else {
            if (run !== null) yield [k, rt.$iter(run)];
            run = [x];
            k = kx;
          }
        }
        if (run !== null) yield [k, rt.$iter(run)];
      });
    },
    intoGroupMap(it) {
      const m = new HashMap();
      for (const [k, v] of it) {
        const vs = m.$get(k);
        if (vs === null) m.$insert(k, [v]);
        else vs.push(v);
      }
      return m;
    },
    intoGroupMapBy(it, f) {
      const m = new HashMap();
      for (const x of it) {
        const k = f(x);
        const vs = m.$get(k);
        if (vs === null) m.$insert(k, [x]);
        else vs.push(x);
      }
      return m;
    },
    // `collect_tuple()`: `Some` only when there are exactly `n`.
    collectTuple(it, n) {
      const xs = [];
      for (const x of it) {
        xs.push(x);
        if (xs.length > n) return null;
      }
      return xs.length === n ? xs : null;
    },
    nextTuple(it, n) {
      const i = it[Symbol.iterator]();
      const xs = [];
      while (xs.length < n) {
        const r = i.next();
        if (r.done) return null;
        xs.push(r.value);
      }
      return xs;
    },
    repeatN(x, n) {
      return lazy(function* () {
        for (let i = 0; i < n; i++) yield clone(x);
      });
    },
  };
  rt.$itertools = itertools;
  // The bundled `anyhow` crate: an `anyhow::Error` is a message and the error it was caused by
  // (another one, a std error, or your `impl Error` type, whose `source()` continues the chain).
  // `{}` shows the message; `{:?}` (what `main` prints) adds the chain as anyhow does.
  class AnyhowError {
    constructor(msg, cause, inner) {
      this.msg = msg;
      this.cause = cause ?? null;
      // The error it wraps as is (`?` on a `ParseIntError`), for `root_cause()`.
      this.inner = inner;
    }
    toString() {
      return this.msg;
    }
    // Every error in the chain, as values that display themselves.
    $chain() {
      const out = [this];
      let cur = this.cause;
      while (cur != null) {
        out.push(cur);
        cur = cur instanceof AnyhowError ? cur.cause : typeof cur.source === "function" ? cur.source() : null;
      }
      return out;
    }
    $dbg() {
      const causes = this.$chain()
        .slice(1)
        .map((c) => rt.$disp(c));
      if (causes.length === 0) return this.msg;
      const lines = causes.length === 1 ? [`    ${causes[0]}`] : causes.map((c, i) => `    ${i}: ${c}`);
      return `${this.msg}\n\nCaused by:\n${lines.join("\n")}`;
    }
    $eq(o) {
      return this === o;
    }
  }
  const anyhow = {
    // `anyhow!("..")` / `Error::msg(..)`.
    msg(m) {
      return new AnyhowError(typeof m === "string" ? m : rt.$disp(m));
    },
    // `anyhow!(e)`: a string becomes the message, an error is wrapped.
    wrap(x) {
      return typeof x === "string" ? new AnyhowError(x) : anyhow.from(x);
    },
    // `?` (and `Error::new` / `Error::from`): a std error or your error type, wrapped.
    from(e) {
      if (e instanceof AnyhowError) return e;
      const cause = e != null && typeof e.source === "function" ? e.source() : null;
      return new AnyhowError(rt.$disp(e), cause, e);
    },
    // `result.context(c)` on a `Result<T, E>`, or on a `Result<T, anyhow::Error>`.
    context(r, c) {
      return r.$tag === 0 ? r : new Res(1, new AnyhowError(rt.$disp(c), anyhow.from(r[0])));
    },
    withContext(r, f) {
      return r.$tag === 0 ? r : new Res(1, new AnyhowError(rt.$disp(f()), anyhow.from(r[0])));
    },
    // `option.context(c)`: `None` becomes an error with the message.
    optContext(o, c) {
      return o == null ? new Res(1, new AnyhowError(rt.$disp(c))) : new Res(0, o);
    },
    optWithContext(o, f) {
      return o == null ? new Res(1, new AnyhowError(rt.$disp(f()))) : new Res(0, o);
    },
    // `err.context(c)` on an `anyhow::Error`.
    errContext(e, c) {
      return new AnyhowError(rt.$disp(c), e);
    },
    chain(e) {
      return rt.$iter(e.$chain());
    },
    rootCause(e) {
      const c = e.$chain();
      const last = c[c.length - 1];
      return last instanceof AnyhowError && last.inner !== undefined ? last.inner : last;
    },
  };
  rt.$anyhow = anyhow;
  // A `dyn Error`'s methods: any error value (a std error, yours, an `anyhow::Error`).
  rt.$err = {
    toString: (e) => rt.$disp(e),
    source: (e) => (e instanceof AnyhowError ? e.cause : typeof e?.source === "function" ? e.source() : null),
  };
  rt.$randomBytes = (n) => Array.from(globalThis.crypto.getRandomValues(new Uint8Array(n)));
  rt.$sleep = (ms) => new Promise((resolve) => globalThis.setTimeout(resolve, ms));
  // `js::crypto::digest`: `crypto.subtle.digest` over a byte slice, as a `Vec<u8>`.
  rt.$digest = async (algorithm, data) =>
    Array.from(new Uint8Array(await globalThis.crypto.subtle.digest(algorithm, Uint8Array.from(data))));
  // `js::request_idle_callback(handler, timeout?)`: the timeout goes in the options object.
  rt.$requestIdle = (handler, timeout) =>
    globalThis.requestIdleCallback(handler, timeout === undefined ? undefined : { timeout });
  // `js::structured_clone`: a deep copy. Rust values copy by their `Clone` (keeping their
  // classes), JS values (NS objects, parsed JSON) by the browser's `structuredClone`.
  rt.$structuredClone = (v) => {
    if (v === null || typeof v !== "object") return v;
    if (Array.isArray(v)) return v.map(rt.$structuredClone);
    if (typeof v.$clone === "function") return v.$clone();
    if (v instanceof RefCell) return new RefCell(rt.$structuredClone(v.v), v.kind);
    return globalThis.structuredClone(v);
  };
  // `<[T; N]>::try_from(v)`: `v` when it has `n` elements (a copy of a slice); else `Err` of the
  // `Vec`, or a `TryFromSliceError` for a slice.
  rt.$arrayTryFrom = (v, n, slice) =>
    v.length === n ? rt.Ok(slice ? rt.$clone(v) : v) : rt.Err(slice ? new ParseError("TryFromSliceError", "") : v);
  rt.$global = (name) => globalThis[name];
  rt.$setGlobal = (name, value) => {
    globalThis[name] = value;
  };
  // An NS interface built in Rust (`RunOptions { threads: Some(t), ..base }`): a plain object,
  // `base`'s properties overridden by `fields`; a `None` field is left out.
  rt.$iface = (fields, base) => {
    const o = base == null ? {} : { ...base };
    for (const k of Object.keys(fields)) {
      if (fields[k] == null) delete o[k];
      else o[k] = fields[k];
    }
    return o;
  };
  // A `HashMap` the NS API hands out as a JS `Map` or a plain object (`Record`).
  rt.$mapOfJs = (x) => {
    if (x == null || x instanceof HashMap) return x;
    return HashMap.from(x instanceof Map ? x : Object.entries(x));
  };
  // A bindings enum (a TS union, `ScriptArg`, `PlayerRequirement`): the value is the JS value
  // itself. `variants` is `[[test, name, fmt], ..]`: `test` is the value's JS kind for an
  // untagged enum (`"string"`, `"number"`, `"array"`, `"object"`, ..), or the tag field's value
  // when `tag` names that field.
  const jsKind = (v) => (Array.isArray(v) ? "array" : v === null ? "null" : typeof v);
  const jsEnumVariant = (v, variants, tag) =>
    variants.find(([test]) => (tag === undefined ? jsKind(v) === test : v != null && v[tag] === test));
  // `{:?}` of one: `Str("n00dles")`, `Money(MoneyRequirement { .. })`.
  rt.$dbgJsEnum = (v, variants, tag) => {
    const hit = jsEnumVariant(v, variants, tag);
    return hit ? `${hit[1]}(${(hit[2] ?? rt.$dbg)(v)})` : rt.$dbg(v);
  };
  // `{:?}` of an NS interface value: `Server { hostname: "home", max_ram: 8.0 }` over its
  // declared fields (`[[jsName, rustName, fmt], ..]`); a field the object lacks is left out
  // (an `Option` one prints `None`).
  // With `keys` (`#[debug_keys]`), the object's other own keys come first, their values as JS
  // has them (`Flags { target: "n00dles", threads: 8.0, rest: [] }`).
  rt.$dbgIface = (name, o, fields, keys) => {
    if (o === null || typeof o !== "object") return rt.$dbg(o);
    const shown = fields.filter(([js, , fmt]) => js in o || /\$dbgOpt/.test(String(fmt)));
    const declared = new Set(fields.map(([js]) => js));
    const extra = keys ? Object.keys(o).filter((k) => !declared.has(k)) : [];
    const plain = (v) => (Array.isArray(v) ? `[${v.map(plain).join(", ")}]` : rt.$dbg(v));
    return rt.$dbgStruct(
      name,
      [...extra, ...shown.map(([, rust]) => rust)],
      [...extra.map((k) => plain(o[k])), ...shown.map(([js, , fmt]) => fmt(o[js] ?? null))],
    );
  };
  // `ScriptArg::try_from(v)`: `Ok(v)` when the value fits a variant, else `Err(v)`.
  rt.$jsEnumTry = (v, variants, tag) => (jsEnumVariant(v, variants, tag) ? rt.Ok(v) : rt.Err(v));
  // `JsValue`'s methods (wasm-bindgen's): `v.as_string()` is `κσ.$jsv.$asString(v)`. `None` is
  // `null`.
  rt.$jsv = {
    // (A primitive union's `to_string()`: JS's text for it.)
    $asText: (v) => String(v),
    // (`NsResult::into_result()`: the game's `{ success, message }` as a `Result`.)
    $nsResult: (v) => (v != null && v.success ? rt.Ok(v) : rt.Err(v == null ? "" : String(v.message ?? ""))),
    // (`Flags`' readers: `ns.flags(..)`'s plain object, by flag name.)
    $flag: (o, k) => (o != null && Object.hasOwn(o, k) && k !== "_" ? o[k] : null),
    $flagStr: (o, k) => (typeof o?.[k] === "string" ? o[k] : null),
    $flagF64: (o, k) => (typeof o?.[k] === "number" ? o[k] : null),
    $flagBool: (o, k) => (typeof o?.[k] === "boolean" ? o[k] : null),
    $flagList: (o, k) => (k !== "_" && Array.isArray(o?.[k]) ? o[k] : null),
    $asString: (v) => (typeof v === "string" ? v : null),
    $asF64: (v) => (typeof v === "number" ? v : null),
    $asBool: (v) => (typeof v === "boolean" ? v : null),
    $isString: (v) => typeof v === "string",
    $isUndefined: (v) => v === undefined,
    $isNull: (v) => v === null,
    $isNullOrUndefined: (v) => v == null,
    $isObject: (v) => typeof v === "object" && v !== null,
    $isArray: (v) => Array.isArray(v),
    $isFunction: (v) => typeof v === "function",
    $isBigint: (v) => typeof v === "bigint",
    $isSymbol: (v) => typeof v === "symbol",
    $isTruthy: (v) => !!v,
    $isFalsy: (v) => !v,
    $looseEq: (a, b) => a == b,
    $asDebugString: (v) => {
      if (typeof v === "string") return JSON.stringify(v);
      if (typeof v === "bigint") return `${v}n`;
      if (typeof v === "object" && v !== null) {
        try {
          return JSON.stringify(v);
        } catch {
          return String(v);
        }
      }
      return String(v);
    },
    $from: (v) => v,
    $forget: () => undefined,
    // (js_sys's wrappers: `Array`, `Object`, `Reflect`, `Function`, `JsString`. What throws in
    // JS is the `Err` of a fallible one.)
    $arrNew: () => [],
    $arrNewLen: (n) => new Array(n),
    $arrFrom: (v) => (v == null ? [] : Array.from(v)),
    $arrGet: (a, i) => a[i],
    $arrSet: (a, i, v) => {
      a[i] = v;
    },
    $arrDelete: (a, i) => {
      delete a[i];
    },
    $arrIter: (a) => rt.$iter(Array.from(a)),
    $arrToVec: (a) => Array.from(a),
    $objNew: () => ({}),
    $objHasOwn: (o, k) => o != null && Object.hasOwn(o, k),
    $objFromEntries: (v) => jsTry(() => Object.fromEntries(v)),
    $reflectGet: (t, k) => jsTry(() => Reflect.get(t, k)),
    $reflectSet: (t, k, v) => jsTry(() => Reflect.set(t, k, v)),
    $reflectHas: (t, k) => jsTry(() => Reflect.has(t, k)),
    $reflectDelete: (t, k) => jsTry(() => Reflect.deleteProperty(t, k)),
    $reflectOwnKeys: (t) => jsTry(() => Reflect.ownKeys(t)),
    $reflectProto: (t) => jsTry(() => Reflect.getPrototypeOf(t)),
    $reflectApply: (f, self, args) => jsTry(() => Reflect.apply(f, self, args)),
    $reflectConstruct: (f, args) => jsTry(() => Reflect.construct(f, args)),
    $fnCall: (f, self, ...args) => jsTry(() => f.apply(self, args)),
    $fnApply: (f, self, args) => jsTry(() => f.apply(self, args)),
    $strIsEmpty: (s) => s.length === 0,
    $strText: (s) => String(s),
    // (`v.dyn_into::<Array>()`, `is_instance_of::<Element>()`: whether a JS value is of a
    // js_sys / `js` crate type, by its JS name.)
    $is: (v, t) => {
      switch (t) {
        case "JsValue":
          return true;
        case "Array":
          return Array.isArray(v);
        case "Object":
          return (typeof v === "object" && v !== null) || typeof v === "function";
        case "Function":
        case "Closure":
          return typeof v === "function";
        case "JsString":
          return typeof v === "string" || v instanceof String;
        default: {
          const c = globalThis[t];
          return typeof c === "function" ? v instanceof c : typeof v === "object" && v !== null;
        }
      }
    },
    $dynInto: (v, t) => (rt.$jsv.$is(v, t) ? rt.Ok(v) : rt.Err(v)),
    $dynRef: (v, t) => (rt.$jsv.$is(v, t) ? v : null),
  };
  // (A JS exception as the `Err` of a js_sys `Result`.)
  const jsTry = (f) => {
    try {
      return rt.Ok(f());
    } catch (e) {
      return rt.Err(e);
    }
  };

  // ---- parsing: JSON text to tagged values (`{k:"num", raw, int}` keeps `1` and `1.0` apart,
  // as serde_json does), with serde_json's syntax errors.
  function jsonLex(text) {
    let i = 0;
    // (`at`: how far serde_json has read when it fails: past the offending character, or the
    // end. Values carry their end, `e`, for the errors found while converting them.)
    const fail = (msg, at = i) => {
      const e = new JsonError(msg);
      e.at = at < text.length ? at + 1 : text.length;
      e.kind = msg.startsWith("EOF") ? "eof" : "syntax";
      throw e;
    };
    const ws = () => {
      while (i < text.length && " \t\n\r".includes(text[i])) i++;
    };
    // (`b`: where a value begins, for "trailing characters" after a tuple's last element.)
    const value = (what) => {
      ws();
      const b = i;
      const node = value0(what);
      node.b = b;
      return node;
    };
    const value0 = (what) => {
      ws();
      if (i >= text.length) fail(`EOF while parsing ${what}`);
      const c = text[i];
      if (c === "{") {
        i++;
        const pairs = [];
        ws();
        if (text[i] === "}") {
          i++;
          return { k: "obj", v: pairs, e: i };
        }
        for (;;) {
          ws();
          if (i >= text.length) fail("EOF while parsing an object");
          if (text[i] !== '"') fail(text[i] === "}" ? "trailing comma" : "key must be a string");
          const key = string();
          ws();
          // (Past the whitespace after it: where serde_json reports an error about the key.)
          const keyEnd = i;
          if (i >= text.length) fail("EOF while parsing an object");
          if (text[i] !== ":") fail("expected `:`");
          i++;
          pairs.push([key, value("a value"), keyEnd]);
          ws();
          if (i >= text.length) fail("EOF while parsing an object");
          if (text[i] === ",") {
            i++;
            continue;
          }
          if (text[i] === "}") {
            i++;
            return { k: "obj", v: pairs, e: i };
          }
          fail("expected `,` or `}`");
        }
      }
      if (c === "[") {
        i++;
        const items = [];
        ws();
        if (text[i] === "]") {
          i++;
          return { k: "arr", v: items, e: i };
        }
        for (;;) {
          ws();
          if (text[i] === "]") fail("trailing comma");
          items.push(value("a list"));
          ws();
          if (i >= text.length) fail("EOF while parsing a list");
          if (text[i] === ",") {
            i++;
            continue;
          }
          if (text[i] === "]") {
            i++;
            return { k: "arr", v: items, e: i };
          }
          fail("expected `,` or `]`");
        }
      }
      if (c === '"') {
        const v = string();
        return { k: "str", v, e: i };
      }
      for (const [word, node] of [
        ["true", { k: "bool", v: true }],
        ["false", { k: "bool", v: false }],
        ["null", { k: "null" }],
      ]) {
        if (c === word[0]) {
          for (let j = 0; j < word.length; j++) {
            if (i + j >= text.length) fail(`EOF while parsing ${what}`, i + j);
            if (text[i + j] !== word[j]) fail("expected ident", i + j);
          }
          i += word.length;
          return { ...node, e: i };
        }
      }
      const m = /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?/.exec(text.slice(i));
      if (!m || m[0] === "-") fail(c === "-" ? "invalid number" : "expected value");
      i += m[0].length;
      return { k: "num", raw: m[0], int: !m[2] && !m[3], e: i };
    };
    const string = () => {
      i++;
      let out = "";
      for (;;) {
        if (i >= text.length) fail("EOF while parsing a string");
        const c = text[i];
        if (c === '"') {
          i++;
          return out;
        }
        if (c < " ") fail("control character (\\u0000-\\u001F) found while parsing a string");
        if (c === "\\") {
          const e = text[i + 1];
          if (e === undefined) fail("EOF while parsing a string");
          const simple = { '"': '"', "\\": "\\", "/": "/", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" }[e];
          if (simple !== undefined) {
            out += simple;
            i += 2;
            continue;
          }
          if (e === "u") {
            const hex = text.slice(i + 2, i + 6);
            if (!/^[0-9a-fA-F]{4}$/.test(hex)) fail(hex.length < 4 ? "EOF while parsing a string" : "invalid escape");
            out += String.fromCharCode(parseInt(hex, 16));
            i += 6;
            continue;
          }
          fail("invalid escape");
        }
        out += c;
        i++;
      }
    };
    const v = value("a value");
    ws();
    if (i < text.length) fail("trailing characters");
    return v;
  }

  // What a JSON value is, as serde words an unexpected one.
  function jsonUnexpected(n) {
    switch (n.k) {
      case "null":
        return "null";
      case "bool":
        return `boolean \`${n.v}\``;
      case "num": {
        if (n.int) return `integer \`${n.raw}\``;
        let f = fmtF(Number(n.raw));
        if (!/[.eEi]|NaN/.test(f)) f += ".0";
        return `floating point \`${f}\``;
      }
      case "str":
        return `string ${rt.$dbgStr(n.v)}`;
      case "arr":
        return "sequence";
      default:
        return "map";
    }
  }

  // What a schema expects, as serde's visitors word it.
  function jsonExpecting(s) {
    s = jsonSchema(s);
    switch (s.t) {
      case "int":
      case "big":
        return s.name;
      case "float":
        return s.f32 ? "f32" : "f64";
      case "bool":
        return "a boolean";
      case "char":
        return "a character";
      case "str":
        return "a string";
      case "unit":
        return "unit";
      case "opt":
        return jsonExpecting(s.s);
      case "vec":
      case "set":
        return "a sequence";
      case "tuple":
        return `a tuple of size ${s.s.length}`;
      case "map":
        return "a map";
      case "conv":
        return jsonExpecting(s.in ? s.si : s.base);
      case "cell":
        return jsonExpecting(s.s);
      case "result":
        return "enum Result";
      case "struct":
        if (s.shape === "unit") return `unit struct ${s.name}`;
        if (s.shape === "tuple") return s.fields.length === 1 ? `tuple struct ${s.name}` : `tuple struct ${s.name}`;
        return `struct ${s.name}`;
      case "enum":
        return s.tag === undefined ? `enum ${s.name}` : s.content === undefined ? `internally tagged enum ${s.name}` : `adjacently tagged enum ${s.name}`;
      case "jsonvalue":
        return "any valid JSON value";
      default:
        return "any value";
    }
  }

  function jsonInvalid(n, s) {
    return new JsonError(`invalid type: ${jsonUnexpected(n)}, expected ${typeof s === "string" ? s : jsonExpecting(s)}`);
  }

  function oneOf(names) {
    const q = names.map((n) => `\`${n}\``);
    if (q.length === 0) return "there are no variants";
    if (q.length === 1) return `expected ${q[0]}`;
    if (q.length === 2) return `expected ${q[0]} or ${q[1]}`;
    return `expected one of ${q.join(", ")}`;
  }

  // A plain JS value of an untyped (`JsValue`) part.
  function jsonPlain(n) {
    switch (n.k) {
      case "null":
        return null;
      case "num":
        return Number(n.raw);
      case "arr":
        return n.v.map(jsonPlain);
      case "obj":
        return Object.fromEntries(n.v.map(([k, x]) => [k, jsonPlain(x)]));
      default:
        return n.v;
    }
  }

  // serde_json reads an integer past both `u64` and `i64` as a float.
  function jsonPast64(n, big, s) {
    if (big > 18446744073709551615n || big < -9223372036854775808n) {
      throw new JsonError(`invalid type: floating point \`${ryu(Number(n.raw), false)}\`, expected ${s.name}`);
    }
  }

  function jsonConvIn(n, s) {
    const v = jsonIn(n, s.si);
    try {
      return s.in(v);
    } catch (e) {
      if (e instanceof JsonError) {
        e.custom = n;
        e.noPos = true;
        e.at = n.e;
      }
      throw e;
    }
  }

  function jsonIn(n, s) {
    try {
      return jsonIn0(n, s);
    } catch (e) {
      // (A `try_from` error is serde's custom error: serde_json places it at the end of the
      // sequence or map it was read in, and not at all at the top.)
      if (e instanceof JsonError && e.custom !== undefined && e.custom !== n && (n.k === "arr" || n.k === "obj")) {
        // (Past the closing bracket when it was the last item; else, in a sequence, past the
        // comma after it, and in a map, just past the value.)
        const items = n.k === "arr" ? n.v : n.v.map(([, x]) => x);
        const i = items.indexOf(e.custom);
        const at = i < 0 || i === items.length - 1 ? n.e : n.k === "arr" ? items[i + 1].b : items[i].e;
        e.custom = undefined;
        e.noPos = false;
        e.at = at;
        e.kind = "data";
      }
      if (e instanceof JsonError && e.at === undefined) {
        e.at = n.e;
        e.kind = "data";
      }
      throw e;
    }
  }

  // A JSON value as a `serde_json::Value`, made by the prelude's functions (`s.mk`).
  function jsonValue(n, s) {
    switch (n.k) {
      case "null":
        return s.mk.nul();
      case "bool":
        return s.mk.bool(n.v);
      case "num":
        return s.mk.num(n.raw, n.int);
      case "str":
        return s.mk.str(n.v);
      case "arr":
        return s.mk.arr(n.v.map((x) => jsonValue(x, s)));
      default:
        return s.mk.obj(
          n.v.map((p) => p[0]),
          n.v.map((p) => jsonValue(p[1], s)),
        );
    }
  }

  function jsonIn0(n, s) {
    s = jsonSchema(s);
    switch (s.t) {
      case "jsonvalue":
        return jsonValue(n, s);
      case "int": {
        if (n.k !== "num") throw jsonInvalid(n, s);
        if (!n.int) throw jsonInvalid(n, s);
        const big = BigInt(n.raw);
        jsonPast64(n, big, s);
        if (big < BigInt(s.min) || big > BigInt(s.max)) {
          throw new JsonError(`invalid value: integer \`${n.raw}\`, expected ${s.name}`);
        }
        return Number(n.raw);
      }
      case "big": {
        if (n.k !== "num" || !n.int) throw jsonInvalid(n, s);
        const big = BigInt(n.raw);
        if (s.min != null) jsonPast64(n, big, s);
        if (s.min != null && (big < BigInt(s.min) || big > BigInt(s.max))) {
          throw new JsonError(`invalid value: integer \`${n.raw}\`, expected ${s.name}`);
        }
        return big;
      }
      case "float": {
        if (n.k !== "num") throw jsonInvalid(n, s);
        const x = Number(n.raw);
        return s.f32 ? Math.fround(x) : x;
      }
      case "bool":
        if (n.k !== "bool") throw jsonInvalid(n, s);
        return n.v;
      case "str":
        if (n.k !== "str") throw jsonInvalid(n, s);
        return n.v;
      case "char":
        if (n.k !== "str") throw jsonInvalid(n, s);
        if ([...n.v].length !== 1) {
          throw new JsonError(`invalid value: string ${rt.$dbgStr(n.v)}, expected a character`);
        }
        return n.v;
      case "unit":
        if (n.k !== "null") throw jsonInvalid(n, s);
        return undefined;
      case "opt":
        return n.k === "null" ? null : some(jsonIn(n, s.s));
      case "vec": {
        if (n.k !== "arr") throw jsonInvalid(n, s);
        const items = n.v.map((x) => jsonIn(x, s.s));
        return s.cls === "Deque" ? Deque.from(items) : items;
      }
      case "set": {
        if (n.k !== "arr") throw jsonInvalid(n, s);
        const items = n.v.map((x) => jsonIn(x, s.s));
        if (s.cls === "BTreeSet") return rt.BTreeSet.from(items);
        const out = new rt[s.cls]();
        for (const x of items) out.$insert(x);
        return out;
      }
      case "tuple": {
        if (n.k !== "arr") throw jsonInvalid(n, s);
        if (n.v.length < s.s.length) {
          throw new JsonError(`invalid length ${n.v.length}, expected a tuple of size ${s.s.length}`);
        }
        if (n.v.length > s.s.length) throw new JsonError("trailing characters");
        return s.s.map((e, i) => jsonIn(n.v[i], e));
      }
      case "map": {
        if (n.k !== "obj") throw jsonInvalid(n, s);
        const pairs = [];
        const ks = jsonSchema(s.k);
        for (const [k, x] of n.v) {
          let key = k;
          if (ks.t === "int" || ks.t === "big") {
            if (!/^-?\d+$/.test(k)) throw jsonInvalid({ k: "str", v: k }, ks);
            key = jsonIn({ k: "num", raw: k, int: true }, ks);
          } else if (ks.t === "char") {
            key = jsonIn({ k: "str", v: k }, ks);
          }
          pairs.push([key, jsonIn(x, s.v)]);
        }
        if (s.cls === "BTreeMap") return rt.BTreeMap.from(pairs);
        const out = new rt.HashMap();
        for (const [k, x] of pairs) out.$insert(k, x);
        return out;
      }
      // (`#[serde(transparent)]`, `from = "T"` / `try_from`: read as a `T`, then converted.)
      case "conv":
        return s.in ? jsonConvIn(n, s) : jsonIn(n, s.base);
      case "cell":
        return new rt.RefCell(jsonIn(n, s.s), "RefCell");
      case "result": {
        if (n.k !== "obj" || n.v.length !== 1) throw jsonInvalid(n, s);
        const [k, x] = n.v[0];
        if (k === "Ok") return rt.Ok(jsonIn(x, s.ok));
        if (k === "Err") return rt.Err(jsonIn(x, s.err));
        throw new JsonError(`unknown variant \`${k}\`, ${oneOf(["Ok", "Err"])}`);
      }
      case "struct":
        return jsonBuild(n, s.shape, s.fields, s, s.deny, (args) => new s.cls(...args));
      case "enum": {
        // `#[serde(untagged)]`: the first variant whose content matches.
        if (s.untagged) {
          for (const variant of s.variants) {
            if (variant.shape === "unit") {
              if (n.k === "null") return s.cls[variant.js];
              continue;
            }
            try {
              return jsonBuild(n, variant.shape, variant.fields, `${s.name}::${variant.js}`, s.deny, (args) => s.cls[variant.js](...args));
            } catch (e) {
              if (!(e instanceof JsonError)) throw e;
            }
          }
          const e = new JsonError(`data did not match any variant of untagged enum ${s.name}`);
          // (serde_json reports it without a position.)
          e.noPos = true;
          throw e;
        }
        const unknown = (key) => new JsonError(`unknown variant \`${key}\`, ${oneOf(s.variants.map((v) => v.key))}`);
        // (An error in the content is placed at its end, as serde_json places it.)
        const err = (node, e) => {
          if (e instanceof JsonError && e.at === undefined) {
            e.at = node.e;
            e.kind = "data";
          }
          return e;
        };
        const build = (variant, content) => {
          const expecting = variant.shape === "named" ? `struct variant ${s.name}::${variant.js}` : `tuple variant ${s.name}::${variant.js}`;
          try {
            return jsonBuild(content, variant.shape, variant.fields, expecting, s.deny, (args) => s.cls[variant.js](...args));
          } catch (e) {
            throw err(content, e);
          }
        };
        // `#[serde(tag = "..")]`: an object whose tag field names the variant; the content is
        // the other fields (internally tagged) or the `content` field (adjacently tagged).
        if (s.tag !== undefined) {
          let entry;
          let rest;
          if (n.k === "obj") {
            entry = n.v.find(([k]) => k === s.tag);
            if (!entry) throw new JsonError(`missing field \`${s.tag}\``);
            entry = entry[1];
            rest = { k: "obj", v: n.v.filter(([k]) => k !== s.tag), e: n.e };
          } else if (n.k === "arr" && s.content === undefined && n.v.length > 0) {
            // (Internally tagged, from a sequence: the tag first, then the content.)
            entry = n.v[0];
            rest = n.v[1] ?? { k: "obj", v: [], e: n.e };
          } else throw jsonInvalid(n, s);
          if (entry.k !== "str") throw err(entry, jsonInvalid(entry, "variant identifier"));
          const variant = s.variants.find((v) => v.key === entry.v);
          if (!variant) throw err(entry, unknown(entry.v));
          if (s.content === undefined) {
            // serde reads the content from a buffer once the text is read: its errors have no
            // position.
            try {
              if (variant.shape === "unit") return s.cls[variant.js];
              if (variant.shape === "tuple" && variant.fields.length === 1) return s.cls[variant.js](jsonIn(rest, variant.fields[0].s));
              return build(variant, rest);
            } catch (e) {
              if (e instanceof JsonError) e.noPos = true;
              throw e;
            }
          }
          const content = n.v.find(([k]) => k === s.content);
          if (variant.shape === "unit") {
            if (content && content[1].k !== "null") throw err(content[1], jsonInvalid(content[1], `unit variant ${s.name}::${variant.js}`));
            return s.cls[variant.js];
          }
          if (!content) throw new JsonError(`missing field \`${s.content}\``);
          return build(variant, content[1]);
        }
        let key;
        let content = null;
        if (n.k === "str") key = n.v;
        else if (n.k === "obj" && n.v.length === 1) [key, content] = n.v[0];
        else throw jsonInvalid(n, s);
        const variant = s.variants.find((v) => v.key === key);
        if (!variant) throw unknown(key);
        if (variant.shape === "unit") {
          if (content !== null && content.k !== "null") throw err(content, jsonInvalid(content, "unit"));
          return s.cls[variant.js];
        }
        if (content === null) {
          const what = variant.shape === "named" ? "struct variant" : variant.fields.length === 1 ? "newtype variant" : "tuple variant";
          throw new JsonError(`invalid type: unit variant, expected ${what}`);
        }
        return build(variant, content);
      }
      default:
        return jsonPlain(n);
    }
  }

  // A struct's (or variant's) value from an object, an array, its one field's value, or null.
  function jsonBuild(n, shape, fields, expecting, deny, make) {
    const expect = typeof expecting === "string" ? expecting : jsonExpecting(expecting);
    if (shape === "unit") {
      if (n.k !== "null") throw jsonInvalid(n, expect);
      return make([]);
    }
    if (shape === "tuple" && fields.length === 1) return make([jsonIn(n, fields[0].s)]);
    if (n.k === "arr") {
      const live = fields.filter((f) => !f.skipIn);
      if (n.v.length < live.length) {
        throw new JsonError(`invalid length ${n.v.length}, expected ${expect} with ${live.length} element${live.length === 1 ? "" : "s"}`);
      }
      if (n.v.length > live.length) {
        // (A syntax error to serde_json, where it finds the extra element.)
        const e = new JsonError("trailing characters");
        e.at = n.v[live.length].b + 1;
        e.kind = "syntax";
        throw e;
      }
      let k = 0;
      return make(fields.map((f) => (f.skipIn ? f.def() : jsonIn(n.v[k++], f.s))));
    }
    if (shape === "tuple" || n.k !== "obj") throw jsonInvalid(n, expect);
    const seen = new Set();
    const got = new Map();
    // (The entries no named field takes: a `#[serde(flatten)]` field's.)
    const rest = [];
    // (An error about a key is placed just past it, as serde_json places it.)
    const atKey = (e, end) => {
      if (end !== undefined) e.at = end;
      return e;
    };
    // `#[serde(deny_unknown_fields)]` (with no flattened field, which takes the rest).
    const strict = deny && !fields.some((f) => f.flatten && !f.skipIn);
    for (const [k, x, end] of n.v) {
      const f = fields.find((f) => (f.key === k || f.alias?.includes(k)) && !f.skipIn && !f.flatten);
      if (!f) {
        if (strict) {
          const names = fields.filter((f) => !f.skipIn).flatMap((f) => [f.key, ...(f.alias ?? [])]);
          const expected = names.length === 0 ? "there are no fields" : oneOf(names);
          throw atKey(new JsonError(`unknown field \`${k}\`, ${expected}`), end);
        }
        rest.push([k, x, end]);
        continue;
      }
      if (seen.has(f)) throw atKey(new JsonError(`duplicate field \`${f.key}\``), end);
      seen.add(f);
      got.set(f, x);
    }
    return make(
      fields.map((f) => {
        if (f.flatten && !f.skipIn) return jsonFlat(rest, f.s, n.e);
        if (got.has(f)) return jsonIn(got.get(f), f.s);
        if (f.def) return f.def();
        if (jsonSchema(f.s).t === "opt") return null;
        throw new JsonError(`missing field \`${f.key}\``);
      }),
    );
  }

  // A `#[serde(flatten)]` field from the entries no named field took (`rest`, which it takes its
  // own from, in field order: a struct its fields', a map all that are left). An `Option` is
  // `None` when they don't fit.
  function jsonFlat(rest, s, end) {
    s = jsonSchema(s);
    const node = { k: "obj", v: rest.slice(), e: end };
    let out;
    try {
      out = jsonIn(node, s.t === "opt" ? s.s : s);
    } catch (e) {
      if (!(e instanceof JsonError)) throw e;
      if (s.t === "opt") return null;
      // (serde reads it from a buffer of the entries once the object is read: the error is at
      // the object's end.)
      e.at = end;
      e.noPos = false;
      throw e;
    }
    if (s.t === "opt") out = some(out);
    const taken = jsonTakes(s);
    if (taken === null) rest.length = 0;
    else for (let i = rest.length - 1; i >= 0; i--) if (taken.has(rest[i][0])) rest.splice(i, 1);
    return out;
  }

  // The keys a flattened value takes from the object: a struct's fields' (and its own flattened
  // fields'), or `null` for all of them (a map).
  function jsonTakes(s) {
    s = jsonSchema(s);
    switch (s.t) {
      case "map":
        return null;
      case "opt":
      case "cell":
        return jsonTakes(s.s);
      case "conv":
        return jsonTakes(s.in ? s.si : s.base);
      case "struct": {
        const out = new Set();
        if (s.shape !== "named") return out;
        if (s.tag !== undefined) out.add(s.tag);
        for (const f of s.fields) {
          if (!f.flatten) {
            out.add(f.key);
            continue;
          }
          const inner = jsonTakes(f.s);
          if (inner === null) return null;
          for (const k of inner) out.add(k);
        }
        return out;
      }
      default:
        return new Set();
    }
  }

  // `mode`: undefined for `js::JSON` (its `JsonError`), "pos" for `serde_json::from_str` (a
  // `serde_json::Error` at a line and column), "nopos" for `serde_json::from_value`.
  rt.$jsonParse = (text, schema, mode) => {
    try {
      return rt.Ok(jsonIn(jsonLex(text), schema));
    } catch (e) {
      if (!(e instanceof JsonError)) throw e;
      if (mode === undefined) return rt.Err(e);
      let line = 0;
      let col = 0;
      if (mode === "pos" && !e.noPos) {
        const before = text.slice(0, e.at ?? text.length);
        const nl = before.lastIndexOf("\n");
        line = before.split("\n").length;
        col = utf8Len(before.slice(nl + 1));
      }
      return rt.Err(new SerdeJsonError(e.msg, line, col, e.kind ?? "data"));
    }
  };

  /// `serde_json::Error`: the message, and where in the text (`{}` adds "at line L column C").
  class SerdeJsonError extends JsonError {
    constructor(msg, line, col, kind) {
      super(msg);
      this.ln = line;
      this.col = col;
      this.kind = kind;
    }
    toString() {
      return this.ln === 0 ? this.msg : `${this.msg} at line ${this.ln} column ${this.col}`;
    }
    $dbg() {
      return `Error(${rt.$dbgStr(this.msg)}, line: ${this.ln}, column: ${this.col})`;
    }
  }
  rt.SerdeJsonError = SerdeJsonError;
  rt.$serde_json = {
    line: (e) => e.ln,
    column: (e) => e.col,
    isEof: (e) => e.kind === "eof",
    isSyntax: (e) => e.kind === "syntax",
    isData: (e) => e.kind === "data",
    isIo: (e) => e.kind === "io",
    toString: (e) => e.toString(),
  };
  // `serde_json::to_writer`: the writer's `io::Result<()>`, its error as a `serde_json::Error`.
  const sjIoError = (e) =>
    new SerdeJsonError(typeof e?.fmt === "function" ? rt.$display(e) : String(e), 0, 0, "io");
  rt.$sjIo = (r) => (r.$tag === 0 ? r : rt.Err(sjIoError(r[0])));
  // `from_slice(&bytes)`: the bytes as UTF-8 text.
  rt.$sjFromBytes = (bytes, schema) => {
    let text;
    try {
      text = new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(bytes));
    } catch {
      return rt.Err(new SerdeJsonError("invalid unicode code point", 0, 0, "syntax"));
    }
    return rt.$jsonParse(text, schema, "pos");
  };
  // `from_reader(r)`: everything `read(b)` (its `read_to_end`) appends to `b`.
  rt.$sjFromReader = (read, schema) => {
    const b = [];
    const r = read(b);
    return r.$tag === 0 ? rt.$sjFromBytes(b, schema) : rt.Err(sjIoError(r[0]));
  };

  // ---- the bundled `regex`: Rust's syntax as a JS `RegExp` (the `u` flag; `\d` and `\w` as
  // Unicode, as Rust has them), with byte offsets in the haystack, as Rust has them.
  const regexCache = new Map();
  const POSIX = {
    alnum: "0-9A-Za-z",
    alpha: "A-Za-z",
    ascii: "\\x00-\\x7F",
    blank: "\\t ",
    cntrl: "\\x00-\\x1F\\x7F",
    digit: "0-9",
    graph: "!-~",
    lower: "a-z",
    print: " -~",
    punct: "!-\\/:-@\\[-`{-~",
    space: "\\t\\n\\v\\f\\r ",
    upper: "A-Z",
    word: "0-9A-Za-z_",
    xdigit: "0-9A-Fa-f",
  };
  const WORD = "\\p{Alphabetic}\\p{M}\\p{Nd}\\p{Pc}\\p{Join_Control}";
  const regexFail = (pat, msg) => {
    throw `regex parse error:\n    ${pat}\nerror: ${msg}`;
  };
  // `\p{Greek}` is a script in Rust (`Script=Greek` in JS); categories stay.
  const uniProp = (name) =>
    /^(L[ultmo]?|M[nce]?|N[dlo]?|P[cdseifo]?|S[mcko]?|Z[slp]?|C[cfson]?|Letter|Number|Alphabetic|White_Space|Uppercase|Lowercase|Emoji|Any|ASCII|Script=.*|sc=.*|gc=.*)$/.test(name)
      ? name
      : `Script=${name}`;
  function regexCompile(pat) {
    let hit = regexCache.get(pat);
    if (hit) return hit;
    let i = 0;
    let flags = "";
    // Leading flags: `(?i)`, `(?ms)`.
    const lead = /^\(\?([imsxU]+)\)/.exec(pat);
    if (lead) {
      for (const f of lead[1]) {
        if (f === "x" || f === "U") regexFail(pat, `the flag \`${f}\` is not supported here`);
        flags += f;
      }
      i = lead[0].length;
    }
    let out = "";
    let inClass = 0;
    const names = [""];
    while (i < pat.length) {
      const c = pat[i];
      if (c === "\\") {
        const e = pat[i + 1];
        if (e === undefined) regexFail(pat, "incomplete escape sequence, reached end of pattern prematurely");
        if (e === "d") out += "\\p{Nd}";
        else if (e === "D") out += "\\P{Nd}";
        else if (e === "w") out += inClass ? WORD : `[${WORD}]`;
        else if (e === "W") out += inClass ? "\\W" : `[^${WORD}]`;
        else if (e === "A") out += "^";
        else if (e === "z") out += "$";
        else if (e === "p" || e === "P") {
          if (pat[i + 2] === "{") {
            const end = pat.indexOf("}", i + 3);
            if (end < 0) regexFail(pat, "unclosed Unicode class");
            out += `\\${e}{${uniProp(pat.slice(i + 3, end))}}`;
            i = end + 1;
            continue;
          }
          out += `\\${e}{${uniProp(pat[i + 2])}}`;
          i += 3;
          continue;
        } else if (e === "x" && pat[i + 2] === "{") {
          const end = pat.indexOf("}", i + 3);
          out += `\\u{${pat.slice(i + 3, end)}}`;
          i = end + 1;
          continue;
        } else if (/[1-9]/.test(e)) regexFail(pat, "backreferences are not supported");
        else if ("tnrfvbBsSx0".includes(e)) out += c + e;
        else if (/[a-zA-Z0-9]/.test(e)) regexFail(pat, "unrecognized escape sequence");
        else if ("\\^$.|?*+()[]{}/-".includes(e)) out += c + e;
        // (Other punctuation Rust lets you escape is itself; JS's `u` mode rejects the escape.)
        else out += e;
        i += 2;
        continue;
      }
      if (inClass) {
        const posix = /^\[:(\^?)([a-z]+):\]/.exec(pat.slice(i));
        if (posix) {
          const set = POSIX[posix[2]];
          if (!set) regexFail(pat, "invalid ASCII class");
          if (posix[1]) regexFail(pat, "negated ASCII classes are not supported here");
          out += set;
          i += posix[0].length;
          continue;
        }
        if (c === "[") {
          // (A nested class, `[a[bc]]`: its members.)
          inClass++;
          i++;
          continue;
        }
        if (c === "]") {
          inClass--;
          if (inClass === 0) out += "]";
          i++;
          continue;
        }
        if (c === "&" && pat[i + 1] === "&") regexFail(pat, "class intersections are not supported here");
        out += c === "/" ? "\\/" : c;
        i++;
        continue;
      }
      if (c === "[") {
        inClass = 1;
        out += "[";
        i++;
        if (pat[i] === "^") {
          out += "^";
          i++;
        }
        // (A `]` first is a member.)
        if (pat[i] === "]") {
          out += "\\]";
          i++;
        }
        continue;
      }
      if (c === "(") {
        if (pat[i + 1] === "?") {
          const rest = pat.slice(i + 2);
          if (/^(=|!|<=|<!)/.test(rest)) regexFail(pat, "look-around, including look-ahead and look-behind, is not supported");
          const named = /^P?<([A-Za-z_][A-Za-z0-9_.\[\]]*)>/.exec(rest);
          if (named) {
            names.push(named[1]);
            out += `(?<${named[1]}>`;
            i += 2 + named[0].length;
            continue;
          }
          if (rest[0] === ":") {
            out += "(?:";
            i += 3;
            continue;
          }
          regexFail(pat, "inline flags are only supported at the start of the pattern here");
        }
        names.push("");
        out += "(";
        i++;
        continue;
      }
      out += c === "/" ? "\\/" : c;
      i++;
    }
    if (inClass) regexFail(pat, "unclosed character class");
    let re;
    try {
      re = new RegExp(out, `gdu${flags}`);
    } catch (e) {
      regexFail(pat, String(e?.message ?? e).replace(/^Invalid regular expression: /, ""));
    }
    hit = { re, names };
    if (regexCache.size > 256) regexCache.clear();
    regexCache.set(pat, hit);
    return hit;
  }
  // UTF-16 index <-> UTF-8 byte offset in `s`.
  const isAscii = (s) => /^[\x00-\x7F]*$/.test(s);
  function u16ToByte(s, k) {
    return isAscii(s) ? k : utf8Len(s.slice(0, k));
  }
  function byteToU16(s, b) {
    if (isAscii(s)) return b;
    let n = 0;
    let k = 0;
    while (k < s.length && n < b) {
      const c = s.codePointAt(k);
      n += c < 0x80 ? 1 : c < 0x800 ? 2 : c < 0x10000 ? 3 : 4;
      k += c >= 0x10000 ? 2 : 1;
    }
    return k;
  }
  // The bundled `react` crate and `jsx!`, over the page's React (`globalThis.React`, which
  // Bitburner provides).
  const reactOf = () => {
    const R = globalThis.React;
    if (!R) {
      throw new CarciniPanic(
        "`jsx!` needs React as `globalThis.React`: Bitburner provides it; elsewhere load React 17 (a <script> of its UMD build) before running the script",
        "<react>",
      );
    }
    return R;
  };
  // A child as React takes it: Rust's numbers as text (`i128`s are BigInts), `None` as nothing,
  // `Vec`s as arrays.
  const reactChild = (v) => {
    if (v == null || typeof v === "string") return v ?? null;
    if (typeof v === "number" || typeof v === "bigint") return String(v);
    if (Array.isArray(v)) return v.map(reactChild);
    if (typeof v === "object" && v.$$typeof) return v;
    throw new CarciniPanic(
      `a \`jsx!\` child must be a node, text, a number, or an Option / Vec of them, not ${typeof v === "object" ? (v.constructor?.name ?? "an object") : typeof v}`,
      "<react>",
    );
  };
  // `"color: red; font-size: 12px"` as `{color: "red", fontSize: "12px"}`.
  const reactStyle = (css) => {
    const out = {};
    for (const decl of String(css).split(";")) {
      const at = decl.indexOf(":");
      if (at < 0) continue;
      const name = decl.slice(0, at).trim();
      if (!name) continue;
      const key = name.startsWith("--") ? name : name.replace(/-([a-z])/g, (_, c) => c.toUpperCase());
      out[key] = decl.slice(at + 1).trim();
    }
    return out;
  };
  // A `{..spread}` or a `style`'s entries: a `Vec` of pairs, a `HashMap`, or an object.
  const reactPairs = (v) => {
    if (v == null) return [];
    if (Array.isArray(v) || (typeof v === "object" && typeof v[Symbol.iterator] === "function")) {
      return [...v];
    }
    return Object.entries(v);
  };
  const reactStyleOf = (v) => {
    if (typeof v === "string") return reactStyle(v);
    const out = {};
    for (const [k, x] of reactPairs(v)) {
      if (x == null) continue;
      const key = k.startsWith("--") || !k.includes("-") ? k : k.replace(/-([a-z])/g, (_, c) => c.toUpperCase());
      out[key] = typeof x === "bigint" ? String(x) : x;
    }
    return out;
  };
  const reactDeps = (deps) => (deps === undefined || deps === null ? [] : Array.isArray(deps) ? deps : [deps]);
  const reactComponents = new WeakMap();
  rt.$react = {
    // `React.createElement(tag, props, ...children)`; `props` is a list of `[name, value]`
    // (a `None` value leaves the prop out).
    h(tag, props, children) {
      const p = {};
      const put = (k, v) => {
        if (v == null) return;
        p[k] = k === "style" ? reactStyleOf(v) : typeof v === "bigint" ? String(v) : v;
      };
      for (const [k, v] of props ?? []) {
        // `{..spread}`: a list of pairs, a map, or an object.
        if (k === "...") for (const [k2, v2] of reactPairs(v)) put(k2, v2);
        else put(k, v);
      }
      const R = reactOf();
      return R.createElement(tag === "" ? R.Fragment : tag, p, ...(children ?? []).map(reactChild));
    },
    node: reactChild,
    // (Like the children of a JSX element: written out, not a list, so they need no keys.)
    static(nodes) {
      for (const n of nodes) if (n && typeof n === "object" && n._store) n._store.validated = true;
      return nodes;
    },
    any: (v) => v,
    style: reactStyle,
    // A Rust fn or closure as a component: called with its props' values in `names` order. One
    // wrapper per function, so React keeps the component's identity (and state) across renders.
    component(f, names) {
      let w = reactComponents.get(f);
      if (!w) {
        w = (props) => {
          const r = f(...names.map((n) => props[n]));
          return reactChild(r);
        };
        w.displayName = f.name || "component";
        reactComponents.set(f, w);
      }
      return w;
    },
    useState: (init) => reactOf().useState(init),
    // `()` deps: once, after the first render. A cleanup closure is returned as is.
    useEffect(f, deps) {
      reactOf().useEffect(() => {
        const r = f();
        return typeof r === "function" ? r : undefined;
      }, reactDeps(deps));
    },
    useRef: (init) => reactOf().useRef(init),
    useMemo: (f, deps) => reactOf().useMemo(f, reactDeps(deps)),
    useCallback: (f, deps) => reactOf().useCallback(f, reactDeps(deps)),
    // The reducer gets a copy of the state: a Rust reducer may change it in place and return it,
    // and React only renders again for a new object.
    useReducer: (reducer, init) => reactOf().useReducer((s, a) => reducer(rt.$clone(s), a), init),
    createContext: (dflt) => reactOf().createContext(dflt),
    useContext: (ctx) => reactOf().useContext(ctx),
    provide(ctx, key, value, children) {
      const p = { value };
      if (key != null) p.key = typeof key === "bigint" ? String(key) : key;
      return reactOf().createElement(ctx.Provider, p, ...(children ?? []).map(reactChild));
    },
    call: (f, a) => f(a),
    // `set(v)`: a closure `v` is the new state, not an updater.
    setState: (f, v) => f(typeof v === "function" ? () => v : v),
    // `update(|old| new)`: the updater gets a copy, which it may change in place and return.
    updateState: (f, g) => f((old) => g(rt.$clone(old))),
    get: (r) => r.current,
    set(r, v) {
      r.current = v;
    },
  };
  rt.$regex = {
    // "" for a pattern that compiles, else the error.
    check(pat) {
      try {
        regexCompile(pat);
        return "";
      } catch (e) {
        if (typeof e === "string") return e;
        throw e;
      }
    },
    // The group names ("" unnamed), the whole match's first.
    names: (pat) => regexCompile(pat).names.slice(),
    // The first match at or after byte `start`: start and end bytes of each group (-1 if it
    // didn't take part), or nothing.
    find(pat, hay, start) {
      const { re } = regexCompile(pat);
      re.lastIndex = byteToU16(hay, start);
      const m = re.exec(hay);
      if (!m) return [];
      const out = [];
      for (const span of m.indices) {
        if (span === undefined) out.push(-1, -1);
        else out.push(u16ToByte(hay, span[0]), u16ToByte(hay, span[1]));
      }
      return out;
    },
    // The bytes of the character at byte `at` (to step past an empty match).
    charLen(hay, at) {
      const c = hay.codePointAt(byteToU16(hay, at));
      return c === undefined ? 1 : c < 0x80 ? 1 : c < 0x800 ? 2 : c < 0x10000 ? 3 : 4;
    },
  };

  globalThis.κσ = rt;

  // Proc macros: the compiler calls this with a proc-macro crate compiled to JS, a function of
  // it, and the input (and an attribute macro's arguments); the result is the output's source.
  // Failures are thrown as strings, which the compiler reports at the invocation.
  const macroCrates = new Map();
  // Loop steps of the macro running now (`κσ.$tick()` at the top of each loop).
  let macroSteps = 0;
  rt.$tick = () => {
    if (++macroSteps > 10_000_000) throw "the proc macro ran too long (more than 10,000,000 loop steps)";
  };
  globalThis.__carciniRunMacro = (code, name, input, attr) => {
    macroSteps = 0;
    let crate = macroCrates.get(code);
    if (!crate) {
      // (`export { Error__file as Error };`: a renamed type's other name, for importers only.)
      const body = code.replace(/^export (?=(async )?function |class |const |let )/gm, "").replace(/^export \{[^}]*\};$/gm, "");
      const names = [...code.matchAll(/^export (?:async )?function ([\w$]+)/gm)].map((m) => m[1]);
      try {
        crate = new Function(`${body}\nreturn { ${names.join(", ")} };`)();
      } catch (e) {
        throw `the proc macro crate didn't load: ${e?.message ?? e}`;
      }
      if (macroCrates.size > 16) macroCrates.clear();
      macroCrates.set(code, crate);
    }
    const f = crate[name];
    if (typeof f !== "function") throw `the proc macro crate has no function \`${name}\``;
    let out;
    try {
      out = attr === undefined || attr === null ? f(input) : f(attr, input);
    } catch (e) {
      throw e instanceof CarciniPanic ? e.panicMessage : String(e?.message ?? e);
    }
    return String(out);
  };
})();
