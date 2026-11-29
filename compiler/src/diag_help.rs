//! Help lines for players new to Rust.
//!
//! A diagnostic's `message` stays rustc's one-liner (a web search for it finds the same answer
//! a Rust developer would); `help` carries the rule behind it in one or two sentences, and what
//! to try. The constants are the catalog, one per concept; `for_message` attaches one to a
//! message by its shape when the site that produced it didn't choose one itself.

pub const MISSING_RET: &str = "A function without `-> Type` returns nothing, and its last expression without `;` is its return value. Declare the return type, or end that line with `;` to discard the value.";

pub const STRAY_SEMI: &str = "A function's value is its last expression written without `;` (`return x;` also works). A line ending in `;` is a statement and produces nothing.";

pub const MOVES: &str = "Passing or assigning a `String`, `Vec` or struct hands it over; the old name can't be used again, since every value has exactly one owner. Pass `&s` to lend it, or `s.clone()` to copy it.";

pub const PARTIAL_MOVES: &str = "Taking a field out (`let n = p.name;`) hands that field over, so `p` as a whole can't be used again. Borrow the field instead (`&p.name`), or `.clone()` it.";

pub const UNINIT: &str = "A variable can't be read until it has a value. Give it one in the `let`, or assign it on every path (every `if` branch) before this use.";

pub const BORROWS: &str = "`&v` lends read access and `&mut v` write access; while a `&mut` is alive nothing else may touch `v`, and while any `&` is alive nothing may change it. (This is what stops, say, pushing to a `Vec` while looping over it.) Finish using the reference before the next change, or copy the value out first.";

/// Appended to `BORROWS` when borrow conflicts are warnings.
pub const LAX_BORROWS: &str = "This runs anyway here (rustc would refuse); turn on 'Rust: borrow conflicts are errors' to match rustc.";

pub const RETURNED_REF: &str = "A function's local variables are deleted when it returns, so a reference to one would point at nothing. Return the value itself (`String`, not `&String`), or `.clone()` it.";

pub const DANGLING: &str = "A value is deleted at the end of the block that owns it, and a reference to it can't be used after that. Keep the value in a variable that lives long enough, or store the value itself (`.clone()`, `.to_string()`) instead of a reference.";

pub const MUTABILITY: &str = "Variables are read-only unless declared `let mut`.";

pub const BEHIND_REF: &str = "A `&T` parameter lends the value read-only. Declare it `&mut T` to change it through, and pass `&mut x` at the call.";

pub const REFS: &str = "`&` in a parameter type means the function borrows the value instead of taking it; add `&` in front of the argument.";

pub const NUMBERS: &str = "Rust never converts between number types for you; NS numbers are `f64` (whole ones, like threads and pids, `i32`). Write `1.0`, or cast with `as f64` / `as usize`.";

pub const OPTION_RESULT: &str = "`Option<T>` is a value that may be missing; `Result<T, E>` is a value or an error. Get the inside with `.unwrap()` (panics if missing), `if let Some(x) = ..`, or `?` inside a function returning the same wrapper; wrap a plain value as `Some(x)` or `Ok(x)`.";

pub const FUTURES: &str = "An NS call returns a future, not its value, until it is awaited. Write `.await` after the call, inside an `async fn`.";

pub const CHAR_STR: &str = "`'a'` in single quotes is a `char` (one character); `\"a\"` in double quotes is a string. Use the quotes the type calls for, or convert with `c.to_string()`.";

pub const UNIT_VALUE: &str = "`()` means \"no value\": it's what a block ending in `;`, an `if` without `else`, or a call that returns nothing produces. Make every path end in a value.";

pub const INDEX: &str = "Positions and lengths are `usize` (an unsigned whole number). Convert with `v[i as usize]`, or declare the index as `usize`.";

pub const STR_INDEX: &str = "Strings are stored as UTF-8, where a character takes 1 to 4 bytes, so there's no `s[i]`. Use `s.chars().nth(i)` for a character, `&s[a..b]` for a byte range, or `s.as_bytes()[i]` for a byte.";

pub const QUESTION: &str = "`?` returns the error (or `None`) early from the current function, so that function must return a `Result` (or `Option`) too. Change its return type, or handle the value here with `match` or `.unwrap()`.";

pub const ANNOTATE: &str = "The type here can't be worked out from how the value is used. Write it on the variable (`let v: Vec<i32> = ..`) or on the call (`.parse::<i32>()`, `.collect::<Vec<_>>()`).";

pub const BRANCH_TYPES: &str = "An `if` or `match` used as a value has a single type, so every branch must produce that same type.";

pub const DISPLAY: &str = "`{}` prints with the type's `Display` impl, which only numbers, strings and a few other std types have built in. Print with `{:?}` after adding `#[derive(Debug)]`, or write `impl std::fmt::Display` for the type; for a generic `T`, add the bound `T: std::fmt::Display`.";

pub const DEBUG: &str = "`{:?}` prints with the type's `Debug` impl. Add `#[derive(Debug)]` above the struct or enum; for a generic `T`, add the bound `T: std::fmt::Debug`.";

pub const DERIVES: &str = "Structs and enums get no built-in abilities: comparing, cloning, hashing and printing each have to be opted into, usually with `#[derive(PartialEq, Clone, Debug)]` above the definition.";

pub const GENERIC_BOUNDS: &str = "Inside a generic function, `T` can only do what its bounds promise; list them in the generics (`fn f<T: PartialOrd + Clone>(..)`).";

pub const NON_EXHAUSTIVE: &str = "A `match` must cover every possible value. Add arms for the missing patterns, or a `_ => ..` arm for everything else.";

pub const AWAIT_ASYNC: &str = "`.await` pauses until a future finishes, which only an `async fn` can do. Declare the function `async fn`, and `.await` it where it's called.";

pub const SELF_PARAM: &str = "A function in an `impl` only gets `self` if it lists it as the first parameter (`&self`, `&mut self` or `self`). Without one, it's called on the type (`P::f()`), not on a value.";

pub const COLLECT_WRAPPED: &str = "The items are `Result`s (or `Option`s). Collect into `Result<Vec<_>, _>` (or `Option<Vec<_>>`) to get every value or the first failure, or unwrap each item first.";

pub const UNSIGNED_NEG: &str = "Unsigned types (`usize`, `u32`, ...) can't hold negative numbers. Use a signed type like `i32` or `i64` for values that can go below zero.";

pub const STR_ITER: &str = "Say what to loop over: `s.chars()` for characters, `s.bytes()` for bytes, `s.lines()` or `s.split(..)` for pieces.";

pub const AMBIGUOUS_NUM: &str = "The literal's number type (`i32`, `u8`, `f64`, ...) isn't decided yet, so its methods can't be looked up. Give it a type: `let x: i32 = 5;` or `5i32`.";

pub const STD_NAMES: &str = "Methods and fields go by their Rust standard library names; docs/FEATURES.md lists what is supported.";

pub const SEMI: &str = "Every statement ends with `;` (an `if`, `match` or loop used as a statement is the exception), and a block's last expression without `;` is its value.";

pub const BRACES: &str = "Blocks, struct bodies and `match` arms are delimited by `{ }`, and every opening bracket needs its closing one.";

pub const UNSUPPORTED: &str = "CarciniScript compiles a subset of Rust; see docs/FEATURES.md for what's in.";

/// A help line for a message no site chose one for, by the message's shape. `severity` tells a
/// borrow conflict that is a warning (strict borrows off) from one that stops the compile.
pub fn for_message(message: &str, severity: &str) -> Option<String> {
    let m = message;
    let has = |s: &str| m.starts_with(s);
    let lax = |help: &str| {
        if severity == "warning" { format!("{help} {LAX_BORROWS}") } else { help.to_string() }
    };
    let help: &str = if has("use of moved value") || has("borrow of moved value") {
        MOVES
    } else if has("use of partially moved value") || has("borrow of partially moved value") {
        PARTIAL_MOVES
    } else if has("used binding `") && (m.contains("isn't initialized") || m.contains("possibly-uninitialized")) {
        UNINIT
    } else if has("cannot return reference to") || has("cannot return value referencing") {
        return Some(lax(RETURNED_REF));
    } else if m.contains("does not live long enough")
        || has("temporary value dropped while borrowed")
        || has("lifetime may not live long enough")
    {
        return Some(lax(DANGLING));
    } else if has("cannot assign twice to immutable variable") {
        MUTABILITY
    } else if (has("cannot borrow `") || has("cannot assign to `"))
        && m.contains("as it is not declared as mutable")
    {
        MUTABILITY
    } else if has("cannot borrow `") && m.contains("as it is behind a `&` reference") {
        BEHIND_REF
    } else if has("cannot borrow `")
        || (has("cannot assign to `") && m.contains("because it is borrowed"))
        || has("cannot move out of `")
        || (has("cannot use `") && m.contains("because it was mutably borrowed"))
    {
        return Some(lax(BORROWS));
    } else if m.contains("did you forget `.await`?") {
        FUTURES
    } else if let Some((e, f)) = mismatch(m) {
        let wrapped = |t: &str| t.starts_with("Option<") || t.starts_with("Result<");
        if wrapped(e) != wrapped(f) {
            OPTION_RESULT
        } else if f == "()" {
            UNIT_VALUE
        } else if (e == "char") != (f == "char") && [e, f].iter().any(|t| matches!(*t, "&str" | "String")) {
            CHAR_STR
        } else {
            return None;
        }
    } else if has("strings cannot be indexed by integers") {
        STR_INDEX
    } else if m.contains("cannot be indexed by `") && m.contains("indices must be `usize`") {
        INDEX
    } else if has("the `?` operator can only be used ") {
        QUESTION
    } else if has("type annotations needed") {
        ANNOTATE
    } else if m.contains(" have incompatible types") {
        BRANCH_TYPES
    } else if m.contains("doesn't implement `std::fmt::Display`") {
        DISPLAY
    } else if m.contains("doesn't implement `std::fmt::Debug`") || m.contains("doesn't implement `Debug`") {
        DEBUG
    } else if m.contains("is not satisfied (add `#[derive(") {
        DERIVES
    } else if m.contains("on type parameter `") && m.contains("needs a bound") {
        GENERIC_BOUNDS
    } else if has("non-exhaustive patterns: ") {
        NON_EXHAUSTIVE
    } else if has("`await` is only allowed inside `async`") {
        AWAIT_ASYNC
    } else if m == "cannot find value `self` in this scope" {
        SELF_PARAM
    } else if m.contains("cannot be built from an iterator over `Result<")
        || m.contains("cannot be built from an iterator over `Option<")
    {
        COLLECT_WRAPPED
    } else if has("cannot apply unary operator `-` to type `u") {
        UNSIGNED_NEG
    } else if matches!(m, "`String` is not an iterator" | "`&str` is not an iterator" | "`&String` is not an iterator" | "`&&str` is not an iterator") {
        STR_ITER
    } else if m.contains("on ambiguous numeric type") {
        AMBIGUOUS_NUM
    } else if m.contains("is not supported yet") || m.contains("isn't supported") {
        UNSUPPORTED
    } else if m == "expected `;`" {
        SEMI
    } else if matches!(m, "expected `}`" | "expected `{`" | "expected `)`" | "expected `]`") {
        BRACES
    } else {
        return None;
    };
    Some(help.to_string())
}

/// The expected and found types of a `mismatched types: expected `E`, found `F`` message.
fn mismatch(m: &str) -> Option<(&str, &str)> {
    let rest = m.strip_prefix("mismatched types: expected `")?;
    let (e, rest) = rest.split_once("`, found `")?;
    let f = rest.split('`').next()?;
    Some((e, f))
}

/// The Rust name for a JavaScript or Python method or property a player might write on a
/// `Vec`, `String`, `HashMap` or number, with how to write it.
pub fn js_alias(name: &str, is_field: bool) -> Option<&'static str> {
    Some(match name {
        "length" | "size" | "count" => "`.len()`",
        "push_back" | "append" | "add" => "`.push(x)`",
        "pop_back" => "`.pop()`",
        "indexOf" | "index_of" | "index" | "find_index" | "findIndex" => "`.iter().position(|x| ..)`",
        "includes" | "has" | "__contains__" => "`.contains(&x)`",
        "substring" | "substr" | "slice" => "`&s[a..b]`",
        "toUpperCase" | "upper" => "`.to_uppercase()`",
        "toLowerCase" | "lower" => "`.to_lowercase()`",
        "charAt" | "char_at" => "`.chars().nth(i)`",
        "concat" if !is_field => "`+` or `.push_str(..)` on a `String`, `.extend(..)` on a `Vec`",
        "forEach" | "for_each" | "map" | "filter" | "reduce" | "some" | "every" | "find" | "sort_by_key"
            if !is_field =>
        {
            "`.iter().map(..)` / `.iter().filter(..)` / `.iter().any(..)` and so on, then `.collect()`"
        }
        "toString" | "str" | "to_str" => "`.to_string()`",
        "parseInt" | "parseFloat" | "int" | "float" => "`.parse::<i32>()` / `.parse::<f64>()`",
        "floor" | "ceil" | "round" | "trunc" | "sqrt" | "abs" if is_field => "a method: `.floor()`",
        "splice" => "`.drain(a..b)` or `.remove(i)` / `.insert(i, x)`",
        "shift" => "`.remove(0)` (or a `VecDeque`'s `.pop_front()`)",
        "unshift" => "`.insert(0, x)`",
        "reverse" if is_field => "a method: `.reverse()`",
        "join" if is_field => "a method: `.join(\", \")`",
        "keys" | "values" | "entries" if is_field => "a method: `.keys()` / `.values()` / `.iter()`",
        "trim" | "split" | "replace" | "startsWith" | "endsWith" if is_field => "a method: `.trim()`",
        "startsWith" | "starts_with_str" => "`.starts_with(..)`",
        "endsWith" => "`.ends_with(..)`",
        "isEmpty" | "is_empty_" | "empty" => "`.is_empty()`",
        "get_or_default" | "getOrDefault" => "`.get(&k).copied().unwrap_or(d)`",
        "set" if !is_field => "`.insert(k, v)`",
        "delete" => "`.remove(&k)`",
        _ => return None,
    })
}

/// A parser error with ra_ap_syntax's token names (`expected SEMICOLON`) written as the token
/// (`expected `;``).
pub fn parser_message(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    for (i, word) in message.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let (core, trail) = match word.strip_suffix(',') {
            Some(c) => (c, ","),
            None => (word, ""),
        };
        match token_text(core) {
            Some(t) => {
                out.push('`');
                out.push_str(t);
                out.push('`');
            }
            None => out.push_str(core),
        }
        out.push_str(trail);
    }
    out
}

/// The text of a punctuation or keyword token by its `SyntaxKind` name.
fn token_text(kind: &str) -> Option<&'static str> {
    if let Some(kw) = kind.strip_suffix("_KW")
        && kw.chars().all(|c| c.is_ascii_uppercase() || c == '_')
    {
        return Some(match kw {
            "FN" => "fn",
            "LET" => "let",
            "MUT" => "mut",
            "IF" => "if",
            "ELSE" => "else",
            "MATCH" => "match",
            "FOR" => "for",
            "IN" => "in",
            "WHILE" => "while",
            "LOOP" => "loop",
            "RETURN" => "return",
            "STRUCT" => "struct",
            "ENUM" => "enum",
            "IMPL" => "impl",
            "TRAIT" => "trait",
            "PUB" => "pub",
            "USE" => "use",
            "MOD" => "mod",
            "AS" => "as",
            "ASYNC" => "async",
            "AWAIT" => "await",
            "TYPE" => "type",
            "CONST" => "const",
            "STATIC" => "static",
            "WHERE" => "where",
            "SELF" => "self",
            "SELF_TYPE" => "Self",
            "TRUE" => "true",
            "FALSE" => "false",
            "DYN" => "dyn",
            "MOVE" => "move",
            "REF" => "ref",
            "BREAK" => "break",
            "CONTINUE" => "continue",
            "UNSAFE" => "unsafe",
            "CRATE" => "crate",
            "SUPER" => "super",
            "EXTERN" => "extern",
            "MACRO_RULES" => "macro_rules",
            _ => return None,
        });
    }
    Some(match kind {
        "SEMICOLON" => ";",
        "COMMA" => ",",
        "COLON" => ":",
        "COLON2" => "::",
        "DOT" => ".",
        "DOT2" => "..",
        "DOT2EQ" => "..=",
        "DOT3" => "...",
        "EQ" => "=",
        "EQ2" => "==",
        "FAT_ARROW" => "=>",
        "THIN_ARROW" => "->",
        "L_PAREN" => "(",
        "R_PAREN" => ")",
        "L_CURLY" => "{",
        "R_CURLY" => "}",
        "L_BRACK" => "[",
        "R_BRACK" => "]",
        "L_ANGLE" => "<",
        "R_ANGLE" => ">",
        "PIPE" => "|",
        "PIPE2" => "||",
        "AMP" => "&",
        "AMP2" => "&&",
        "BANG" => "!",
        "QUESTION" => "?",
        "AT" => "@",
        "POUND" => "#",
        "DOLLAR" => "$",
        "TILDE" => "~",
        "PLUS" => "+",
        "MINUS" => "-",
        "STAR" => "*",
        "SLASH" => "/",
        "PERCENT" => "%",
        "CARET" => "^",
        "UNDERSCORE" => "_",
        "IDENT" => "an identifier",
        "INT_NUMBER" => "a number",
        "STRING" => "a string",
        "LIFETIME_IDENT" => "a lifetime",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_tokens_become_text() {
        assert_eq!(parser_message("expected SEMICOLON"), "expected `;`");
        assert_eq!(parser_message("expected R_CURLY"), "expected `}`");
        assert_eq!(parser_message("expected COMMA, got R_PAREN"), "expected `,`, got `)`");
        assert_eq!(parser_message("expected FN_KW"), "expected `fn`");
        assert_eq!(parser_message("expected expression"), "expected expression");
        assert_eq!(parser_message("expected an item"), "expected an item");
    }

    #[test]
    fn help_by_shape() {
        assert_eq!(for_message("use of moved value: `s` (moved on line 1:2 by `let`)", "error").as_deref(), Some(MOVES));
        assert_eq!(for_message("borrow of moved value: `s` (moved on line 1:2 by `let`)", "error").as_deref(), Some(MOVES));
        assert_eq!(
            for_message("borrow of partially moved value: `p` (a field moved on line 1:2 by `let`)", "error").as_deref(),
            Some(PARTIAL_MOVES)
        );
        assert_eq!(
            for_message("used binding `x` isn't initialized (declared without a value on line 2; assign it before this use)", "error")
                .as_deref(),
            Some(UNINIT)
        );
        assert_eq!(for_message("`s` does not live long enough", "error").as_deref(), Some(DANGLING));
        assert_eq!(for_message("mismatched types: expected `char`, found `&str`", "error").as_deref(), Some(CHAR_STR));
        assert_eq!(for_message("mismatched types: expected `i32`, found `()`", "error").as_deref(), Some(UNIT_VALUE));
        assert_eq!(
            for_message("mismatched types: expected `Option<{integer}>`, found `{integer}`", "error").as_deref(),
            Some(OPTION_RESULT)
        );
        assert_eq!(for_message("mismatched types: expected `String`, found `Vec<u8>`", "error"), None);
        assert_eq!(
            for_message("the type `[i32]` cannot be indexed by `i32` (indices must be `usize`)", "error").as_deref(),
            Some(INDEX)
        );
        assert_eq!(for_message("type annotations needed for `Vec<_>`", "error").as_deref(), Some(ANNOTATE));
        assert_eq!(for_message("non-exhaustive patterns: `_` not covered", "error").as_deref(), Some(NON_EXHAUSTIVE));
        assert_eq!(
            for_message("cannot borrow `v` as mutable because it is also borrowed as immutable", "error").as_deref(),
            Some(BORROWS)
        );
        assert!(
            for_message("cannot borrow `v` as mutable because it is also borrowed as immutable", "warning")
                .is_some_and(|h| h.ends_with(LAX_BORROWS))
        );
        assert_eq!(for_message("cannot borrow `v` as mutable, as it is not declared as mutable", "error").as_deref(), Some(MUTABILITY));
        assert_eq!(for_message("cannot return reference to local variable `s`", "error").as_deref(), Some(RETURNED_REF));
        assert_eq!(for_message("expected `;`", "error").as_deref(), Some(SEMI));
        assert_eq!(for_message("this function takes 1 argument but 2 were supplied", "error"), None);
    }

    #[test]
    fn js_aliases() {
        assert_eq!(js_alias("length", true), Some("`.len()`"));
        assert_eq!(js_alias("length", false), Some("`.len()`"));
        assert_eq!(js_alias("push_back", false), Some("`.push(x)`"));
        assert_eq!(js_alias("len", false), None);
    }
}
