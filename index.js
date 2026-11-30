import init, {
  initSync,
  compileJson,
  compileTestsJson,
  hoverJson,
  completionsJson,
  signatureHelpJson,
  definitionJson,
  referencesJson,
  renameJson,
  formatDiagnosticsJson,
  setNsBindings as setNsBindingsJson,
  setOverflowChecks as setOverflowChecksWasm,
  setStrictBorrows as setStrictBorrowsWasm,
  setIterationGuards as setIterationGuardsWasm,
  setTestCodeChecks as setTestCodeChecksWasm,
  version,
} from "./pkg/carciniscript.js";

let ready = false;

/** Load the compiler. Call once at startup; `compile` is synchronous afterwards. */
export async function initCarciniScript(moduleOrPath) {
  if (ready) return;
  await init(moduleOrPath === undefined ? undefined : { module_or_path: moduleOrPath });
  ready = true;
}

/** Synchronous init from wasm bytes or a compiled WebAssembly.Module (used in Node and tests). */
export function initCarciniScriptSync(module) {
  if (ready) return;
  initSync({ module });
  ready = true;
}

/**
 * Compile Rust to an ES module. `resolve(path)` returns the source of another file, for `mod name;`
 * (which reads `name.rs` next to `filename`, or the file a `#[path]` names, from the directory of
 * `filename` or from the root as `lib/util.rs`), or undefined when there is no such file.
 */
export function compile(source, filename = "main.rs", resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(compileJson(source, filename, resolve));
}

/**
 * Compile Rust's tests, like `rustc --test`: `cfg(test)` is on, and the module's `main(ns)` runs the
 * `#[test]` functions and prints libtest's report (to the terminal with `ns.tprintf`, or to stdout
 * without an `ns`) instead of running the program's `main`. `ns.args` are libtest's: name filters,
 * `--exact`, `--ignored`, `--include-ignored`.
 */
export function compileTests(source, filename = "main.rs", resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(compileTestsJson(source, filename, resolve));
}

/** Hover at a 1-based line and UTF-16 column: `{ contents (markdown), line, column, endLine, endColumn }` or null. */
export function hover(source, filename, line, column, resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(hoverJson(source, filename, line, column, resolve));
}

/** Completions after a `.` at a 1-based line and UTF-16 column: `[{ label, kind, detail, documentation }]`. */
export function completions(source, filename, line, column, resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(completionsJson(source, filename, line, column, resolve));
}

/** Parameter hints for the call around a 1-based line and UTF-16 column: `{ label, params, active, documentation }` or null. */
export function signatureHelp(source, filename, line, column, resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(signatureHelpJson(source, filename, line, column, resolve));
}

/**
 * Where the name at a 1-based line and UTF-16 column is defined: `{ file, line, column, endLine,
 * endColumn }` (`file` is `filename`, or another file's path as passed to `resolve`) or null.
 */
export function definition(source, filename, line, column, resolve) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(definitionJson(source, filename, line, column, resolve));
}

/**
 * Every use of the name at a 1-based line and UTF-16 column, its declaration included, in this file
 * and in `others` (paths `resolve` reads, like the project's other `.rs` files).
 */
export function references(source, filename, line, column, resolve, others = []) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(referencesJson(source, filename, line, column, resolve, others.join("\n")));
}

/** The ranges to replace with `newName` to rename the name there, also in `others` (empty: can't). */
export function rename(source, filename, line, column, newName, resolve, others = []) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(renameJson(source, filename, line, column, newName, resolve, others.join("\n")));
}

/**
 * Install typed `NS` bindings: Rust declarations generated from NetscriptDefinitions.d.ts by
 * `tools/dts2rs.mjs`. Returns a list of problems (empty when the bindings parsed cleanly).
 */
export function setNsBindings(text) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return JSON.parse(setNsBindingsJson(text));
}

/**
 * Diagnostics in rustc's human format (`error[E0308]: mismatched types`, the `-->` line, the source
 * with `^^^` under each span and its label, `help:` and `note:` lines), then rustc's summary
 * (`error: aborting due to 2 previous errors`). `compile()`'s `rendered` is this for its diagnostics.
 */
export function formatDiagnostics(source, filename, diagnostics) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  return formatDiagnosticsJson(source, filename, JSON.stringify(diagnostics));
}

export { version };

/**
 * Debug-build overflow checks for the compiles that follow: integer arithmetic that overflows
 * panics (`attempt to add with overflow`) instead of wrapping, as `rustc` without `-O` does.
 */
export function setOverflowChecks(on) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  setOverflowChecksWasm(on);
}

/**
 * Iteration guards for the compiles that follow: a `for` loop over a Vec, set or map panics when the
 * collection changes length while the loop runs (a borrow conflict rustc rejects, which can run when
 * `setStrictBorrows(false)` makes conflicts warnings), instead of carrying on. Off by default.
 */
export function setIterationGuards(on) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  setIterationGuardsWasm(on);
}

/**
 * Borrow conflicts rustc rejects (a `push` while a reference into the Vec is still used, ..) are
 * errors by default, as in rustc; `false` makes them warnings for the compiles that follow (the
 * program still runs).
 */
export function setStrictBorrows(on) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  setStrictBorrowsWasm(on);
}

/**
 * Errors in test code (`#[test]` functions, `#[cfg(test)]` modules) come from a second, test build
 * of the file and are reported as warnings; `false` skips that build for the compiles that follow.
 */
export function setTestCodeChecks(on) {
  if (!ready) throw new Error("CarciniScript is not initialized; call initCarciniScript() first");
  setTestCodeChecksWasm(on);
}
