//! Codegen for the std surface in `typeck_std`: string searching and editing, integer
//! arithmetic variants, `Vec` searching and rearranging, `char::from_digit` and friends, and
//! `std::mem::{swap, replace, take}`. A child module of `codegen`.

use std::collections::HashMap;

use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};

use super::{Codegen, Frag, default_value, is_pure, js_string, strip_refs};
use crate::ty::{IntKind, Ty};
use crate::layout::{self, Layout};
use crate::typeck;

impl Codegen<'_> {
    /// Whether the one argument of `x.wrapping_add(y)` on a BigInt kind is surely a BigInt:
    /// typed as the kind, or an integer literal (`big_arg` emits it with the `n` suffix).
    fn big_arg_ok(&self, m: &ast::MethodCallExpr, k: IntKind) -> bool {
        let Some(list) = m.arg_list() else {
            return false;
        };
        let mut args = list.args();
        let Some(x) = args.next() else { return false };
        if args.next().is_some() {
            return false;
        }
        matches!(&x, ast::Expr::Literal(l)
            if matches!(l.kind(), ast::LiteralKind::IntNumber(n) if n.value().is_ok()))
            || matches!(self.ty_of(x.syntax()), Some(Ty::Int(k2)) if k2 == k)
    }

    fn big_arg(&mut self, m: &ast::MethodCallExpr) -> Option<Frag> {
        let x = m.arg_list()?.args().next()?;
        if let ast::Expr::Literal(l) = &x
            && let ast::LiteralKind::IntNumber(n) = l.kind()
            && let Ok(v) = n.value()
        {
            return Some(Frag::text(format!("{v}n")));
        }
        let (f, t) = self.emit_expr(&x, None);
        Some(self.by_value(&x, f, &t))
    }

    fn arg_frags(&mut self, m: &ast::MethodCallExpr) -> Vec<Frag> {
        let args: Vec<ast::Expr> = m.arg_list().map(|a| a.args().collect()).unwrap_or_default();
        let on_str = m
            .receiver()
            .is_some_and(|r| self.ty_of(r.syntax()) == Some(Ty::Str));
        args.iter()
            .map(|a| {
                let (f, t) = self.emit_expr(a, None);
                let f = self.by_value(a, f, &t);
                if on_str { self.char_set_pattern(a, f) } else { f }
            })
            .collect()
    }

    /// A `[char]` string pattern (`s.trim_matches(&[' ', ','])`) as the predicate the runtime's
    /// pattern helpers take.
    pub(super) fn char_set_pattern(&self, a: &ast::Expr, f: Frag) -> Frag {
        match self.ty_of(a.syntax()) {
            Some(Ty::Vec(e)) if *e == Ty::Char => f.wrap("κσ.$charPat(", ")"),
            _ => f,
        }
    }

    /// `recv = <value>`, for `String` methods that change the string (JS strings are immutable).
    fn reassign(&mut self, m: &ast::MethodCallExpr, rf: &Frag, value: Frag) -> Frag {
        if !m.receiver().is_some_and(|r| self.place_receiver(&r)) {
            let what = m
                .name_ref()
                .map(|n| n.text().to_string())
                .unwrap_or_default();
            self.unsupported(
                m.syntax(),
                &format!("`String::{what}` on this expression"),
            );
        }
        let mut f = Frag::text("(");
        f.append(rf.clone())
            .push(" = ")
            .append(value)
            .push(", undefined)");
        f
    }

    /// Methods from `typeck_std`; `None` when `method` isn't one of them.
    /// `s.capacity()` / `s.reserve(n)` / `s.shrink_to(n)` / .. on a `String` local with a
    /// capacity variable (see `uses_capacity`). `None` otherwise: other strings' capacity is
    /// their length.
    pub(super) fn str_capacity(
        &mut self,
        m: &ast::MethodCallExpr,
        rf: &Frag,
        method: &str,
    ) -> Option<Frag> {
        let ast::Expr::PathExpr(p) = crate::typeck::strip_parens(&m.receiver()?) else {
            return None;
        };
        let name = p.path()?.as_single_name_ref()?.text().to_string();
        let local = self.lookup(&name)?;
        let cap = self.str_caps.get(&local.js)?.clone();
        let mut len = Frag::text("κσ.$utf8len(");
        len.append(rf.clone()).push(")");
        let arg = |cg: &mut Self| cg.arg_frags(m).into_iter().next().unwrap_or_else(|| Frag::text("0"));
        let set = |how: &str, rest: Frag| {
            let mut f = Frag::text(format!("({cap} = κσ.${how}("));
            f.append(len.clone()).push(format!(", {cap}, ")).append(rest).push("))");
            f
        };
        Some(match method {
            "capacity" => {
                let mut f = Frag::text(format!("({cap} = κσ.$capGrow("));
                f.append(len.clone()).push(format!(", {cap}))"));
                f
            }
            "reserve" | "reserve_exact" | "try_reserve" | "try_reserve_exact" => {
                let mut rest = arg(self);
                rest.push(format!(", {}, 8", method.ends_with("_exact")));
                let f = set("capReserve", rest);
                if method.starts_with("try_") {
                    let mut t = Frag::text("(");
                    t.append(f).push(", κσ.$okOf(undefined))");
                    t
                } else {
                    f.wrap("void ", "")
                }
            }
            "shrink_to" => set("capShrink", arg(self)).wrap("void ", ""),
            "shrink_to_fit" => set("capShrink", Frag::text("0")).wrap("void ", ""),
            _ => return None,
        })
    }

    pub(super) fn emit_std_method(
        &mut self,
        m: &ast::MethodCallExpr,
        rf: &Frag,
        rt: &Ty,
        method: &str,
    ) -> Option<(Frag, Ty)> {
        let name_off = m.name_ref().map(|n| self.off(n.syntax())).unwrap_or(0);
        let loc = js_string(&self.location_at(name_off));
        let ty = self.ty_of(m.syntax()).unwrap_or(Ty::Unknown);
        let helper = |name: &str, rest: Vec<Frag>| {
            let mut all = vec![rf.clone()];
            all.extend(rest);
            let mut f = Frag::mapped(name_off, format!("κσ.${name}("));
            f.append(Frag::join(all, ", ")).push(")");
            f
        };
        let f = match (rt, method) {
            // ---- strings
            (Ty::Str, "find" | "rfind") => {
                let a = self.arg_frags(m);
                helper(
                    "strFind",
                    [a, vec![Frag::text((method == "rfind").to_string())]].concat(),
                )
            }
            (Ty::Str, "split_once" | "rsplit_once") => {
                let a = self.arg_frags(m);
                helper(
                    "splitOnce",
                    [a, vec![Frag::text((method == "rsplit_once").to_string())]].concat(),
                )
            }
            (Ty::Str, "strip_prefix") => helper("stripPrefix", self.arg_frags(m)),
            (Ty::Str, "strip_suffix") => helper("stripSuffix", self.arg_frags(m)),
            (Ty::Str, "trim_matches" | "trim_start_matches" | "trim_end_matches") => {
                let a = self.arg_frags(m);
                let (start, end) = match method {
                    "trim_matches" => (true, true),
                    "trim_start_matches" => (true, false),
                    _ => (false, true),
                };
                helper(
                    "trimMatches",
                    [a, vec![Frag::text(format!("{start}, {end}"))]].concat(),
                )
            }
            (Ty::Str, "contains") => helper("strContains", self.arg_frags(m)),
            (Ty::Str, "starts_with") => helper("strStartsWith", self.arg_frags(m)),
            (Ty::Str, "ends_with") => helper("strEndsWith", self.arg_frags(m)),
            (Ty::Str, "replace") => helper(
                "strReplace",
                [self.arg_frags(m), vec![Frag::text("Infinity")]].concat(),
            ),
            (Ty::Str, "replacen") => helper("strReplace", self.arg_frags(m)),
            (Ty::Str, "char_indices") => helper("charIndices", vec![]),
            (Ty::Str, "bytes") => helper("bytes", vec![]),
            (Ty::Str, "rsplit") => helper("rsplit", self.arg_frags(m)),
            (Ty::Str, "matches") => helper("strMatches", self.arg_frags(m)),
            (Ty::Str, "split_terminator") => helper("splitTerminator", self.arg_frags(m)),
            (Ty::Str, "splitn") => helper(
                "splitn",
                [self.arg_frags(m), vec![Frag::text("false")]].concat(),
            ),
            (Ty::Str, "rsplitn") => helper(
                "splitn",
                [self.arg_frags(m), vec![Frag::text("true")]].concat(),
            ),
            (Ty::Str, "to_ascii_uppercase") => helper("asciiUpper", vec![]),
            (Ty::Str, "to_ascii_lowercase") => helper("asciiLower", vec![]),
            (Ty::Str, "to_owned") => rf.clone(),
            (Ty::Str, "eq_ignore_ascii_case") => helper("eqIgnoreAsciiCase", self.arg_frags(m)),
            (Ty::Str, "is_ascii") => helper("isAscii", vec![]),
            (Ty::Str, "is_char_boundary") => helper("isCharBoundary", self.arg_frags(m)),
            (Ty::Str, "insert" | "insert_str") => {
                let a = self.arg_frags(m);
                let v = helper("strInsert", [a, vec![Frag::text(loc.clone())]].concat());
                self.reassign(m, rf, v)
            }
            (Ty::Str, "truncate") => {
                let a = self.arg_frags(m);
                let v = helper("strTruncate", [a, vec![Frag::text(loc.clone())]].concat());
                self.reassign(m, rf, v)
            }
            (Ty::Str, "clear") => self.reassign(m, rf, Frag::text("\"\"")),
            (Ty::Str, "pop" | "remove") => {
                // `[removed, rest]`, then the receiver takes the rest.
                let a = self.arg_frags(m);
                let call = if method == "pop" {
                    helper("strPop", vec![])
                } else {
                    helper("strRemove", [a, vec![Frag::text(loc.clone())]].concat())
                };
                if !m.receiver().is_some_and(|r| self.place_receiver(&r)) {
                    self.unsupported(
                        m.syntax(),
                        &format!("`String::{method}` on this expression"),
                    );
                }
                let mut f = Frag::text("(($r) => (");
                f.append(rf.clone())
                    .push(" = $r[1], $r[0]))(")
                    .append(call)
                    .push(")");
                f
            }

            // `String`'s other editing methods (see `reassign`).
            (Ty::Str, "reserve" | "reserve_exact" | "shrink_to") => {
                let a = self.arg_frags(m);
                let mut f = Frag::text("void (");
                f.append(Frag::join(a, ", ")).push(")");
                f
            }
            (Ty::Str, "shrink_to_fit") => Frag::text("undefined"),
            (Ty::Str, "make_ascii_lowercase") => {
                let v = helper("asciiLower", vec![]);
                self.reassign(m, rf, v)
            }
            (Ty::Str, "make_ascii_uppercase") => {
                let v = helper("asciiUpper", vec![]);
                self.reassign(m, rf, v)
            }
            (Ty::Str, "retain") => {
                let v = helper("strRetain", self.arg_frags(m));
                self.reassign(m, rf, v)
            }
            (Ty::Str, "replace_range") => {
                let a0 = m.arg_list().and_then(|a| a.args().next());
                let r = self.gap_range(a0.as_ref())?;
                let x = self.arg_frags(m).into_iter().nth(1)?;
                let v = helper("strReplaceRange", vec![r, x, Frag::text(loc.clone())]);
                self.reassign(m, rf, v)
            }
            (Ty::Str, "split_off" | "drain") => {
                // `[taken, rest]`, then the receiver takes the rest.
                let call = if method == "drain" {
                    let a0 = m.arg_list().and_then(|a| a.args().next());
                    let r = self.gap_range(a0.as_ref())?;
                    helper("strDrain", vec![r, Frag::text(loc.clone())])
                } else {
                    let a = self.arg_frags(m);
                    helper("strSplitOff", [a, vec![Frag::text(loc.clone())]].concat())
                };
                if !m.receiver().is_some_and(|r| self.place_receiver(&r)) {
                    self.unsupported(
                        m.syntax(),
                        &format!("`String::{method}` on this expression"),
                    );
                }
                let mut f = Frag::text("(($r) => (");
                f.append(rf.clone())
                    .push(" = $r[1], $r[0]))(")
                    .append(call)
                    .push(")");
                f
            }
            (Ty::Str, "match_indices" | "rmatch_indices") => {
                let a = self.arg_frags(m);
                helper(
                    "matchIndices",
                    [a, vec![Frag::text((method == "rmatch_indices").to_string())]].concat(),
                )
            }
            (Ty::Str, "split_inclusive") => helper("splitInclusive", self.arg_frags(m)),
            (Ty::Str, "split_ascii_whitespace") => helper("splitAsciiWhitespace", vec![]),
            (Ty::Str, "encode_utf16") => helper("encodeUtf16", vec![]),
            (Ty::Str, "escape_debug" | "escape_default" | "escape_unicode") => {
                let how = method.trim_start_matches("escape_");
                helper("strEscape", vec![Frag::text(format!("\"{how}\""))])
            }
            (Ty::Str, "into_boxed_bytes") => helper("utf8", vec![]),


            (Ty::Str | Ty::Vec(_) | Ty::Dyn(_, _), "as_ref" | "borrow")
            | (Ty::Vec(_), "as_mut" | "borrow_mut") => rf.clone(),
            (Ty::Int(_), "is_multiple_of") => helper("isMultipleOf", self.arg_frags(m)),
            // ---- integers
            (Ty::Int(_), "midpoint") => helper("midpoint", self.arg_frags(m)),
            (Ty::Int(_), "checked_ilog2") => helper("checkedIlog", vec![Frag::text("2")]),
            (Ty::Int(_), "checked_ilog10") => helper("checkedIlog", vec![Frag::text("10")]),
            (Ty::Int(_), "checked_ilog") => helper("checkedIlog", self.arg_frags(m)),
            (Ty::Int(_), "ilog") => {
                let mut a = self.arg_frags(m);
                a.push(Frag::text(loc.clone()));
                helper("ilogBase", a)
            }
            (Ty::Float { f32 }, "midpoint") => {
                let mut a = self.arg_frags(m);
                a.push(Frag::text(f32.to_string()));
                helper("fmidpoint", a)
            }
            (Ty::Float { .. }, "round_ties_even") => helper("roundTiesEven", vec![]),
            // `h.wrapping_mul(k)` on a BigInt kind with a BigInt argument: inline, wrapped to
            // the width (hash loops; `κσ.$big` parses the method name per call).
            (Ty::Int(k), m2 @ ("wrapping_add" | "wrapping_sub" | "wrapping_mul"))
                if k.is_big() && self.big_arg_ok(m, *k) =>
            {
                let b = self.big_arg(m)?;
                let op = match m2 {
                    "wrapping_add" => " + ",
                    "wrapping_sub" => " - ",
                    _ => " * ",
                };
                let mut f = rf.clone();
                f.push(op).append(b.wrap("(", ")"));
                super::wrap_big(f, *k)
            }
            // BigInt kinds: one runtime dispatcher, exact at the type's width.
            (Ty::Int(k), m2)
                if k.is_big()
                    && (m2.starts_with("checked_")
                        || m2.starts_with("saturating_")
                        || m2.starts_with("wrapping_")
                        || m2.starts_with("overflowing_")
                        || matches!(
                            m2,
                            "unchecked_add"
                                | "unchecked_sub"
                                | "unchecked_mul"
                                | "abs_diff"
                                | "count_ones"
                                | "count_zeros"
                                | "leading_zeros"
                                | "trailing_zeros"
                                | "is_power_of_two"
                                | "div_euclid"
                                | "isqrt"
                                | "ilog2"
                                | "ilog10"
                                | "is_positive"
                                | "is_negative"
                                | "rotate_left"
                                | "rotate_right"
                                | "reverse_bits"
                                | "swap_bytes"
                                | "to_le"
                                | "to_be"
                                | "from_le"
                                | "from_be"
                                | "div_ceil"
                                | "next_multiple_of"
                                | "cast_signed"
                                | "cast_unsigned"
                        )) =>
            {
                let mut all = vec![
                    Frag::text(js_string(&m2.replacen("unchecked_", "wrapping_", 1))),
                    rf.clone(),
                    Frag::text(format!("{}, {}", k.bits(), k.is_signed())),
                ];
                all.extend(self.arg_frags(m));
                let mut f = Frag::mapped(name_off, "κσ.$big(");
                f.append(Frag::join(all, ", ")).push(")");
                f
            }
            // Shifts by a `u32` amount, at the type's width.
            (
                Ty::Int(k),
                m2 @ ("wrapping_shl"
                | "wrapping_shr"
                | "checked_shl"
                | "checked_shr"
                | "overflowing_shl"
                | "overflowing_shr"),
            ) => {
                let mut rest = vec![Frag::text(format!(
                    "{}, {}, {}",
                    js_string(m2),
                    k.bits(),
                    k.is_signed()
                ))];
                rest.extend(self.arg_frags(m));
                helper("intShift", rest)
            }
            (Ty::Int(_), "checked_div_euclid" | "checked_rem_euclid") => {
                let which = if method == "checked_div_euclid" { "div" } else { "rem" };
                let mut rest = vec![Frag::text(js_string(which))];
                rest.extend(self.arg_frags(m));
                helper("checkedEuclid", rest)
            }
            (Ty::Int(_), "next_multiple_of" | "checked_next_multiple_of") => {
                let mut rest = vec![Frag::text(method.starts_with("checked").to_string())];
                rest.extend(self.arg_frags(m));
                helper("nextMultipleOf", rest)
            }
            // `x.overflowing_add(y)`: `[wrapped, overflowed]`.
            (Ty::Int(k), m2) if m2.starts_with("overflowing_") => {
                let op = &m2["overflowing_".len()..];
                let mut rest = vec![Frag::text(format!(
                    "{}, {}, {}",
                    js_string(op),
                    k.bits(),
                    k.is_signed()
                ))];
                rest.extend(self.arg_frags(m));
                helper("overflowing", rest)
            }
            (Ty::Int(k), "rotate_left" | "rotate_right") => {
                let mut rest = vec![Frag::text(format!(
                    "{}, {}, {}",
                    method == "rotate_left",
                    k.bits(),
                    k.is_signed()
                ))];
                rest.extend(self.arg_frags(m));
                helper("rotateBits", rest)
            }
            // (JS numbers have no byte order; `to_le` is the value.)
            (Ty::Int(_), "to_le" | "from_le") => rf.clone(),
            (Ty::Int(k), "to_be" | "from_be" | "swap_bytes") => helper(
                "swapBytes",
                vec![Frag::text(format!("{}, {}", k.bits(), k.is_signed()))],
            ),
            (Ty::Int(k), "reverse_bits") => helper(
                "reverseBits",
                vec![Frag::text(format!("{}, {}", k.bits(), k.is_signed()))],
            ),
            (Ty::Int(_), "div_ceil") => helper("divCeil", self.arg_frags(m)),
            // `x.cast_signed()`: the same bits as the other kind of the width (`as`).
            (Ty::Int(k), "cast_signed" | "cast_unsigned") => {
                let target = flip_sign(*k);
                match target.wrap_parts() {
                    Some((pre, post)) => rf.clone().wrap(pre, post),
                    None => rf.clone(),
                }
            }
            (Ty::Int(IntKind::U8), "eq_ignore_ascii_case") => {
                helper("u8EqIgnoreCase", self.arg_frags(m))
            }
            // (`unchecked_*` wraps, as `wrapping_*`.)
            (Ty::Int(k), m2)
                if m2.starts_with("checked_")
                    || m2.starts_with("saturating_")
                    || m2.starts_with("wrapping_")
                    || matches!(m2, "unchecked_add" | "unchecked_sub" | "unchecked_mul") =>
            {
                let (kind, op) = m2.split_once('_')?;
                let (min, max) = k.min_max();
                let a = self.arg_frags(m);
                // (Parenthesized: `x.wrapping_sub(y + 1)` is `x - (y + 1)`.)
                let b = a
                    .into_iter()
                    .next()
                    .map_or_else(|| Frag::text("0"), |b| b.wrap("(", ")"));
                let raw = match op {
                    "add" | "add_signed" => Frag::text("(")
                        .append(rf.clone())
                        .push(" + ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "sub" | "sub_signed" => Frag::text("(")
                        .append(rf.clone())
                        .push(" - ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "mul" => Frag::text("(")
                        .append(rf.clone())
                        .push(" * ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "div" => Frag::text("κσ.$checkedDiv(")
                        .append(rf.clone())
                        .push(", ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "rem" => Frag::text("κσ.$checkedRem(")
                        .append(rf.clone())
                        .push(", ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "pow" => Frag::text("(")
                        .append(rf.clone())
                        .push(" ** ")
                        .append(b)
                        .push(")")
                        .clone(),
                    "neg" => Frag::text("(-(").append(rf.clone()).push("))").clone(),
                    "abs" => Frag::text("Math.abs(").append(rf.clone()).push(")").clone(),
                    _ => return None,
                };
                match kind {
                    "checked" => Frag::text("κσ.$checked(")
                        .append(raw)
                        .push(format!(", {min}, {max})"))
                        .clone(),
                    "saturating" => Frag::text("κσ.$saturate(")
                        .append(raw)
                        .push(format!(", {min}, {max})"))
                        .clone(),
                    _ => match k.wrap_parts() {
                        // Products of 32-bit values can lose low bits in a double; `Math.imul` doesn't.
                        Some((pre, post)) if op == "mul" && k.is_narrow() => {
                            let args: Vec<ast::Expr> =
                                m.arg_list().map(|a| a.args().collect()).unwrap_or_default();
                            let bf = args
                                .first()
                                .map(|x| self.emit_expr(x, None).0)
                                .unwrap_or_else(|| Frag::text("0"));
                            let mut f = Frag::text(format!("{pre}Math.imul("));
                            f.append(rf.clone())
                                .push(", ")
                                .append(bf)
                                .push(format!("){post}"));
                            f
                        }
                        Some((pre, post)) => raw.wrap(pre, post),
                        // An unsigned 64-bit kind wraps below zero to near 2^64 (inexact, but
                        // past every length, so `r.wrapping_sub(1) < h` is false as in rustc).
                        None if kind == "wrapping"
                            && matches!(k, IntKind::U64 | IntKind::Usize)
                            && matches!(op, "add" | "sub" | "add_signed" | "sub_signed" | "neg") =>
                        {
                            raw.wrap("κσ.$wrapU64(", ")")
                        }
                        None => raw,
                    },
                }
            }
            (Ty::Int(_), "abs_diff") => {
                let b = self
                    .arg_frags(m)
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| Frag::text("0"));
                let mut f = Frag::text("Math.abs(");
                f.append(rf.clone()).push(" - ").append(b).push(")");
                f
            }
            (Ty::Int(k), "count_ones" | "count_zeros" | "leading_zeros" | "trailing_zeros" | "leading_ones" | "trailing_ones") => {
                let bits = int_bits(*k);
                helper(
                    match method {
                        "count_ones" => "countOnes",
                        "count_zeros" => "countZeros",
                        "leading_zeros" => "leadingZeros",
                        "leading_ones" => "leadingOnes",
                        "trailing_ones" => "trailingOnes",
                        _ => "trailingZeros",
                    },
                    vec![Frag::text(bits.to_string())],
                )
            }
            (Ty::Int(_), "is_power_of_two") => helper("isPowerOfTwo", vec![]),
            (Ty::Float { .. }, "total_cmp") => helper("totalCmp", self.arg_frags(m)),
            (Ty::Int(_), "div_euclid") => helper("divEuclid", self.arg_frags(m)),
            (Ty::Int(_), "isqrt") => helper("isqrt", vec![]),
            (Ty::Int(_), "ilog2") => helper("ilog", vec![Frag::text("2")]),
            (Ty::Int(_), "ilog10") => helper("ilog", vec![Frag::text("10")]),
            (Ty::Int(_), "is_positive") => rf.clone().wrap("(", " > 0)"),
            (Ty::Int(_), "is_negative") => rf.clone().wrap("(", " < 0)"),
            (Ty::Float { f32 }, m2 @ ("next_up" | "next_down")) => helper(
                "floatStep",
                vec![
                    Frag::text(if m2 == "next_up" { "1" } else { "-1" }),
                    Frag::text(if *f32 { "true" } else { "false" }),
                ],
            ),
            (Ty::Float { f32 }, "to_bits") => helper(
                "transmute",
                vec![Frag::text(if *f32 {
                    "\"f32\", \"u32\""
                } else {
                    "\"f64\", \"u64\""
                })],
            ),
            (
                Ty::Float { f32 },
                m2 @ ("to_radians" | "to_degrees" | "recip" | "fract" | "exp2"),
            ) => {
                let f = match m2 {
                    // As in std: `x * (PI / 180)`, `x * (180 / PI)`.
                    "to_radians" => rf.clone().wrap("(", " * (Math.PI / 180))"),
                    "to_degrees" if *f32 => rf
                        .clone()
                        .wrap("(", " * 57.2957795130823208767981548141051703)"),
                    "to_degrees" => rf.clone().wrap("(", " * (180 / Math.PI))"),
                    "recip" => rf.clone().wrap("(1 / ", ")"),
                    "fract" => rf.clone().wrap("κσ.$fract(", ")"),
                    _ => rf.clone().wrap("(2 ** ", ")"),
                };
                if *f32 { f.wrap("Math.fround(", ")") } else { f }
            }
            (Ty::Float { .. }, "signum") => helper("fsignum", vec![]),
            (
                Ty::Float { .. },
                m2 @ ("exp_m1" | "ln_1p" | "sinh" | "cosh" | "tanh" | "asinh" | "acosh" | "atanh"),
            ) => {
                let js = match m2 {
                    "exp_m1" => "expm1",
                    "ln_1p" => "log1p",
                    other => other,
                };
                rf.clone().wrap(&format!("Math.{js}("), ")")
            }
            (Ty::Float { .. }, "hypot") => {
                let mut f = Frag::text("Math.hypot(");
                f.append(rf.clone())
                    .push(", ")
                    .append(Frag::join(self.arg_frags(m), ", "))
                    .push(")");
                f
            }
            (Ty::Float { .. }, "rem_euclid") => helper("fremEuclid", self.arg_frags(m)),
            (Ty::Float { .. }, "div_euclid") => helper("fdivEuclid", self.arg_frags(m)),
            (Ty::Float { .. }, "copysign") => helper("copysign", self.arg_frags(m)),
            (Ty::Float { .. }, "log") => {
                let mut f = Frag::text("(Math.log(");
                f.append(rf.clone())
                    .push(") / Math.log(")
                    .append(Frag::join(self.arg_frags(m), ", "))
                    .push("))");
                f
            }
            (Ty::Float { .. }, "abs_sub") => {
                let mut f = Frag::text("Math.max(");
                f.append(rf.clone())
                    .push(" - ")
                    .append(Frag::join(self.arg_frags(m), ", "))
                    .push(", 0)");
                f
            }
            (Ty::Float { .. }, "mul_add") => {
                let mut all = self.arg_frags(m);
                all.resize(2, Frag::text("0"));
                let mut f = rf.clone().wrap("(", " * ");
                f.append(all[0].clone())
                    .push(" + ")
                    .append(all[1].clone())
                    .push(")");
                f
            }
            (Ty::Float { .. }, "is_sign_negative") => helper("isSignNegative", vec![]),
            (Ty::Float { .. }, "is_sign_positive") => {
                helper("isSignNegative", vec![]).wrap("!", "")
            }
            (Ty::Float { .. }, "is_infinite") => rf.clone().wrap("(Math.abs(", ") === Infinity)"),
            (Ty::Float { .. }, "is_normal") => helper("isNormal", vec![]),
            // `x.classify()`: the variant the runtime names (`FpCategory["Normal"]`).
            (Ty::Float { f32 }, "classify") if self.types.adts.defs.contains_key("FpCategory") => {
                let mut f = Frag::text(format!("{}[", self.class("FpCategory")));
                f.append(helper("fpClass", vec![Frag::text(f32.to_string())])).push("]");
                f
            }

            // ---- Vec
            (Ty::Vec(_), "binary_search") => {
                let a = self.arg_frags(m);
                let mut probe = Frag::text("(x) => κσ.$cmp(x, ");
                probe
                    .append(
                        a.into_iter()
                            .next()
                            .unwrap_or_else(|| Frag::text("undefined")),
                    )
                    .push(")");
                helper("binarySearchBy", vec![probe])
            }
            (Ty::Vec(_), "binary_search_by") => helper("binarySearchBy", self.arg_frags(m)),
            (Ty::Vec(_), "binary_search_by_key") => {
                let mut a = self.arg_frags(m).into_iter();
                let key = a.next().unwrap_or_else(|| Frag::text("undefined"));
                let f = a.next().unwrap_or_else(|| Frag::text("undefined"));
                let mut probe = Frag::text("((k, f) => (x) => κσ.$cmp(f(x), k))(");
                probe.append(key).push(", ").append(f).push(")");
                helper("binarySearchBy", vec![probe])
            }
            (Ty::Vec(_), "as_slice" | "as_mut_slice") => rf.clone(),
            (Ty::Vec(_), "split_first") => helper("splitFirst", vec![]),
            (Ty::Vec(_), "split_last") => helper("splitLast", vec![]),
            (Ty::Vec(_), "split_at") => helper(
                "splitAt",
                [self.arg_frags(m), vec![Frag::text(loc.clone())]].concat(),
            ),
            // Two views of `v`, so writes through either reach it.
            (Ty::Vec(_), "split_at_mut") => helper(
                "splitAtMut",
                [self.arg_frags(m), vec![Frag::text(loc.clone())]].concat(),
            ),
            (Ty::Vec(_), "starts_with") => helper("vecStartsWith", self.arg_frags(m)),
            (Ty::Vec(_), "ends_with") => helper("vecEndsWith", self.arg_frags(m)),
            (Ty::Vec(_), "repeat") => helper("vecRepeatAll", self.arg_frags(m)),
            (Ty::Vec(_), "is_sorted") => helper("isSorted", vec![]),
            (Ty::Vec(_), "drain") => {
                use ra_ap_syntax::ast::{RangeItem, RangeOp};
                let Some(ast::Expr::RangeExpr(r)) = m.arg_list().and_then(|a| a.args().next())
                else {
                    return None;
                };
                let lo = r
                    .start()
                    .map(|e| self.emit_expr(&e, None).0)
                    .unwrap_or_else(|| Frag::text("0"));
                let hi = r
                    .end()
                    .map(|e| self.emit_expr(&e, None).0)
                    .unwrap_or_else(|| Frag::text("null"));
                let incl = r.op_kind() == Some(RangeOp::Inclusive);
                helper("drain", vec![lo, hi, Frag::text(format!("{incl}, {loc}"))])
            }
            (Ty::Vec(_), "split_off") => helper(
                "splitOff",
                [self.arg_frags(m), vec![Frag::text(loc.clone())]].concat(),
            ),
            (Ty::Vec(_), "append") => helper("append", self.arg_frags(m)),
            (Ty::Vec(_), "fill") => helper("fill", self.arg_frags(m)),
            (Ty::Vec(_), "copy_from_slice" | "clone_from_slice") => helper(
                "copyFromSlice",
                [self.arg_frags(m), vec![Frag::text(loc.clone())]].concat(),
            ),
            (Ty::Vec(_), "rotate_left") => helper(
                "rotate",
                [self.arg_frags(m), vec![Frag::text(format!("true, {loc}"))]].concat(),
            ),
            (Ty::Vec(_), "rotate_right") => helper(
                "rotate",
                [self.arg_frags(m), vec![Frag::text(format!("false, {loc}"))]].concat(),
            ),
            (Ty::Vec(_), "swap_remove") => helper(
                "swapRemove",
                [self.arg_frags(m), vec![Frag::text(loc.clone())]].concat(),
            ),
            _ => return None,
        };
        Some((f, ty))
    }

    /// `char::from_digit(..)`, `String::with_capacity(..)`, `u64::from(x)`, `std::mem::*`.
    pub(super) fn emit_std_call(&mut self, c: &ast::CallExpr, segs: &[&str]) -> Option<(Frag, Ty)> {
        let tail = crate::ty::std_tail(segs);
        let tail = match tail {
            ["rc" | "sync", rest @ ..] => rest,
            t => t,
        };
        let start = self.off(c.syntax());
        let ty = self.ty_of(c.syntax()).unwrap_or(Ty::Unknown);
        let args: Vec<ast::Expr> = c.arg_list().map(|a| a.args().collect()).unwrap_or_default();
        let emit = |cg: &mut Self, i: usize| -> Frag {
            match args.get(i) {
                Some(a) => {
                    let (f, t) = cg.emit_expr(a, None);
                    cg.by_value(a, f, &t)
                }
                None => Frag::text("undefined"),
            }
        };
        let call = |name: &str, parts: Vec<Frag>| {
            let mut f = Frag::mapped(start, format!("κσ.${name}("));
            f.append(Frag::join(parts, ", ")).push(")");
            f
        };
        let f = match tail {
            ["env", "args" | "args_os"] => call("envArgs", vec![]),
            ["hint", "unreachable_unchecked"] | ["unreachable_unchecked"] => {
                let loc = js_string(&self.location(c.syntax()));
                call(
                    "panic",
                    vec![Frag::text(format!("\"internal error: entered unreachable code\", {loc}"))],
                )
            }
            ["process", "id"] => call("processId", vec![]),
            ["process", "exit"] => {
                let code = emit(self, 0);
                call("exit", vec![code])
            }
            ["char", "from_digit"] => {
                let (d, r) = (emit(self, 0), emit(self, 1));
                call("fromDigit", vec![d, r])
            }
            ["char", "from_u32"] => {
                let n = emit(self, 0);
                call("fromU32", vec![n])
            }
            ["char", "decode_utf16"] => {
                let u = emit(self, 0);
                call("decodeUtf16", vec![u])
            }
            ["char", "from_u32_unchecked"] => {
                let n = emit(self, 0);
                Frag::mapped(start, "String.fromCodePoint(")
                    .append(n)
                    .push(")")
                    .clone()
            }
            ["char", "from"] => {
                let n = emit(self, 0);
                Frag::mapped(start, "String.fromCharCode(")
                    .append(n)
                    .push(")")
                    .clone()
            }
            ["String", "with_capacity"] => {
                let _ = emit(self, 0);
                Frag::mapped(start, "\"\"")
            }
            [t, "from_str_radix"] if matches!(Ty::from_name(t), Ty::Int(k) if k.is_big()) => {
                let (s, r) = (emit(self, 0), emit(self, 1));
                let k = Ty::from_name(t).int_kind().unwrap_or(IntKind::I128);
                call(
                    "fromStrRadixBig",
                    vec![s, r, Frag::text(format!("{}, {}", k.is_signed(), k.bits()))],
                )
            }
            [t, "from_str_radix"] if matches!(Ty::from_name(t), Ty::Int(_)) => {
                let (s, r) = (emit(self, 0), emit(self, 1));
                let k = Ty::from_name(t).int_kind().unwrap_or(IntKind::I32);
                let (min, max) = k.min_max();
                call(
                    "fromStrRadix",
                    vec![s, r, Frag::text(format!("{min}, {max}"))],
                )
            }
            ["str", "from_utf8"] => {
                let b = emit(self, 0);
                call("fromUtf8", vec![b])
            }
            // (Its error is a `FromUtf8Error`, which holds the bytes.)
            ["String", "from_utf8"] => {
                let b = emit(self, 0);
                call("fromUtf8", vec![b, Frag::text("true")])
            }
            ["String", "from_utf16"] => {
                let b = emit(self, 0);
                call("fromUtf16", vec![b])
            }
            ["String", "from_utf16_lossy"] => {
                let b = emit(self, 0);
                call("fromUtf16Lossy", vec![b])
            }
            ["String", "from_utf8_lossy"] => {
                let b = emit(self, 0);
                if self.types.adts.defs.contains_key("Cow") {
                    // (As the checker types it.) `Cow::Borrowed` when the bytes were valid UTF-8.
                    let w = self.dict_of(&Ty::Str);
                    let mk = Frag::text(format!(
                        "(o, s) => o ? Cow.Owned(s, {w}) : Cow.Borrowed(s, {w})"
                    ));
                    call("fromUtf8LossyCow", vec![b, mk])
                } else {
                    call("fromUtf8Lossy", vec![b])
                }
            }
            ["str" | "String", "from_utf8_unchecked"] => {
                let b = emit(self, 0);
                call("fromUtf8Lossy", vec![b])
            }
            // `u128::from(x)`: a BigInt from a smaller kind.
            [t, "from"] if matches!(Ty::from_name(t), Ty::Int(k) if k.is_big()) => {
                let k = Ty::from_name(t).int_kind().unwrap_or(IntKind::I128);
                let x = emit(self, 0);
                // (`u128::from('a')`: the code point.)
                let x = if args.first().is_some_and(|a| self.ty_of(a.syntax()) == Some(Ty::Char)) {
                    x.wrap("(", ").codePointAt(0)")
                } else {
                    x
                };
                let mut f = Frag::text("κσ.$to128(");
                f.append(x)
                    .push(format!(", {}, {})", k.is_signed(), k.bits()));
                f
            }
            [t, "from"] if matches!(Ty::from_name(t), Ty::Int(_) | Ty::Float { .. }) => {
                let bool_arg = args.first().is_some_and(|a| self.ty_of(a.syntax()) == Some(Ty::Bool));
                let x = emit(self, 0);
                // (Through your `impl From<S> for u8`.)
                if let Some(conv @ crate::adt::Conv::From { .. }) = self.conv_of(c.syntax()) {
                    self.convert(conv, x)
                } else if bool_arg {
                    // `i16::from(true)`: 1.
                    x.wrap("Number(", ")")
                } else if args.first().is_some_and(|a| self.ty_of(a.syntax()) == Some(Ty::Char)) {
                    // `u32::from('a')`: the code point.
                    x.wrap("(", ").codePointAt(0)")
                } else {
                    x
                }
            }
            ["hint", "black_box"] => emit(self, 0),
            ["Rc" | "Arc", "downgrade"] => self.emit_expr(args.first()?, None).0,
            ["Rc" | "Arc" | "Box", "default"] => Frag::mapped(
                start,
                super::default_value(&ty).unwrap_or_else(|| "undefined".into()),
            ),
            ["Weak", "new"] => Frag::mapped(start, "null"),
            // (An error from the type checker.)
            ["Rc" | "Arc", "strong_count" | "weak_count"] => Frag::mapped(start, "0"),
            ["Rc" | "Arc", "ptr_eq"] => {
                let a = self.emit_expr(args.first()?, None).0;
                let b = self.emit_expr(args.get(1)?, None).0;
                let mut f = Frag::mapped(start, "(");
                f.append(a).push(" === ").append(b).push(")");
                f
            }
            ["DefaultHasher", "new" | "default"] => Frag::mapped(start, "new κσ.Hasher()"),
            [.., "Hash", "hash_slice"] => call("hashSlice", vec![emit(self, 0), emit(self, 1)]),
            ["char", "try_from"] => call("tryChar", vec![emit(self, 0)]),
            [t, "try_from"] if matches!(Ty::from_name(t), Ty::Int(_)) => {
                let Ty::Int(k) = Ty::from_name(t) else {
                    return None;
                };
                let from_char = args
                    .first()
                    .is_some_and(|a| matches!(self.ty_of(a.syntax()), Some(Ty::Char)));
                let v = emit(self, 0);
                if from_char {
                    call("tryU8Char", vec![v])
                } else {
                    call(
                        "tryInt",
                        vec![
                            v,
                            Frag::text(format!("{}, {}, {}", k.bits(), k.is_signed(), k.is_big())),
                        ],
                    )
                }
            }
            [t, "default"] if Ty::from_name(t) != Ty::Unknown => Frag::mapped(
                start,
                default_value(&Ty::from_name(t)).unwrap_or_else(|| "undefined".into()),
            ),
            ["iter", "repeat"] => call("iterRepeat", vec![emit(self, 0)]),
            ["iter", "once"] => call("iterOnce", vec![emit(self, 0)]),
            ["iter", "empty"] => call("iterEmpty", vec![]),
            ["iter", "repeat_with"] => call("repeatWith", vec![emit(self, 0)]),
            ["iter", "repeat_n"] => {
                let (x, n) = (emit(self, 0), emit(self, 1));
                call("itertools.repeatN", vec![x, n])
            }
            ["array", "from_fn"] => {
                let r = self.range_of(c.syntax());
                // (A const parameter's length: `N` as the function received it.)
                let n = match self.types.from_fn_params.get(&r) {
                    Some(p) => super::const_js_of(p).unwrap_or_else(|| "0".into()),
                    None => self.types.flat_sizes.get(&r).copied().unwrap_or(0).to_string(),
                };
                let f = emit(self, 0);
                // (`f` once, then called per index: `from_fn(make())` calls `make` once.)
                let mut out = Frag::mapped(start, "((f) => Array.from({ length: ".to_string());
                out.push(&format!("{n} }}, (_, i) => f(i)))("));
                out.append(f).push(")");
                out
            }
            ["iter", "from_fn"] => call("fromFn", vec![emit(self, 0)]),
            ["ascii", "escape_default"] => call("asciiEscape", vec![emit(self, 0)]),
            ["iter", "zip"] => {
                let a = self.iterable_arg(args.first().cloned());
                let b = self.iterable_arg(args.get(1).cloned());
                let mut f = call("iter", vec![a]);
                f.push(".$zip(").append(b).push(")");
                f
            }
            ["iter", "successors"] => call("successors", vec![emit(self, 0), emit(self, 1)]),
            [t @ ("f64" | "f32"), "from_bits"] => {
                let names = if *t == "f32" {
                    "\"u32\", \"f32\""
                } else {
                    "\"u64\", \"f64\""
                };
                call("transmute", vec![emit(self, 0), Frag::text(names)])
            }
            // Raw pointers: `null`, identity, and cells for numbers (`[v]`).
            ["mem", "zeroed"] | ["zeroed"] => self.emit_zeroed(c, &ty),
            ["mem", "__uninit"] => Frag::mapped(start, "undefined"),
            ["ptr", "null" | "null_mut"] => Frag::mapped(start, "null"),
            // `NonNull::new(p)` is `p` (null is `None`); `NonNull::from(&mut x)` points at `x`.
            ["NonNull", "new" | "new_unchecked"] => emit(self, 0),
            ["NonNull", "from"] => {
                let a = args.first()?;
                let pty = match &ty {
                    Ty::Option(t) => (**t).clone(),
                    t => t.clone(),
                };
                self.ptr_of(a, &pty)
            }
            ["NonNull", "dangling"] => Frag::mapped(start, "κσ.$dangling"),
            ["slice", "from_raw_parts" | "from_raw_parts_mut"]
            | ["from_raw_parts" | "from_raw_parts_mut"] => {
                let loc = self.location(c.syntax());
                call("fromRawParts", vec![emit(self, 0), emit(self, 1), Frag::text(format!("{loc:?}")), Frag::text(tail.last().is_some_and(|t| t.ends_with("_mut")).to_string())])
            }
            ["ptr", "slice_from_raw_parts" | "slice_from_raw_parts_mut"] => {
                let loc = self.location(c.syntax());
                call("fromRawParts", vec![emit(self, 0), emit(self, 1), Frag::text(format!("{loc:?}"))])
                    .wrap("new κσ.ObjPtr(", ")")
            }
            ["ptr", "copy" | "copy_nonoverlapping"] => {
                let elem = args
                    .first()
                    .and_then(|a| self.ty_of(a.syntax()))
                    .map(|t| t.pointee().clone())
                    .unwrap_or(Ty::Unknown);
                let clone = !crate::typeck::ptr_cellable(&elem) && self.copied_on_read(&elem);
                let cell = crate::typeck::ptr_cellable(&elem);
                call(
                    "ptrCopy",
                    vec![emit(self, 0), emit(self, 1), emit(self, 2), Frag::text(format!("{clone}, {cell}"))],
                )
            }
            ["ptr", "write_bytes"] => {
                let elem = args
                    .first()
                    .and_then(|a| self.ty_of(a.syntax()))
                    .map(|t| t.pointee().clone())
                    .unwrap_or(Ty::Unknown);
                let zero = self.write_bytes_value(c.syntax(), &elem, args.get(1));
                let cell = crate::typeck::ptr_cellable(&elem);
                call("ptrFill", vec![emit(self, 0), emit(self, 2), zero, Frag::text(format!("{cell}"))])
            }
            ["Vec", "from_raw_parts"] => {
                let loc = self.location(c.syntax());
                call("vecFromRaw", vec![emit(self, 0), emit(self, 1), Frag::text(format!("{loc:?}"))])
            }
            ["ptr", "eq" | "addr_eq"] => {
                let a = self.emit_expr(args.first()?, None).0;
                let b = self.emit_expr(args.get(1)?, None).0;
                let mut f = Frag::mapped(start, "κσ.$ptrEq(");
                f.append(a).push(", ").append(b).push(")");
                f
            }
            ["ptr", "read" | "read_volatile" | "read_unaligned"] => {
                if let Some(inner) = args.first().and_then(crate::typeck::ref_of_value) {
                    return Some((self.emit_expr(&inner, None).0, ty));
                }
                let (a, t) = self.emit_expr(args.first()?, None);
                if crate::typeck::ptr_cellable(&t) {
                    a.wrap("(", ")[0]")
                } else if matches!(t, Ty::Ptr { .. }) && !matches!(t.pointee(), Ty::Param(_) | Ty::Unknown) {
                    a.wrap("κσ.$ptrRead(", ")")
                } else {
                    a
                }
            }
            ["ptr", "write" | "write_volatile" | "write_unaligned"]
                if args.first().and_then(|a| self.ty_of(a.syntax())).is_some_and(|t| {
                    matches!(&t, Ty::Ptr { inner, .. } if !crate::typeck::ptr_cellable(inner) && !matches!(**inner, Ty::Param(_) | Ty::Unknown | Ty::Var(_)))
                }) =>
            {
                let p = self.emit_expr(args.first()?, None).0;
                let a = args.get(1)?;
                let (v, t) = self.emit_expr(a, None);
                let v = self.by_value(a, v, &t);
                let mut f = p.wrap("κσ.$ptrWrite(", ", ");
                f.append(v).push(")");
                f
            }
            ["ptr", f @ ("swap" | "swap_nonoverlapping" | "replace")] => {
                let cell = args
                    .first()
                    .and_then(|a| self.ty_of(a.syntax()))
                    .is_some_and(|t| crate::typeck::ptr_cellable(&t));
                let p = self.emit_expr(args.first()?, None).0;
                let a = args.get(1)?;
                let (v, t) = self.emit_expr(a, None);
                let v = if *f == "replace" { self.by_value(a, v, &t) } else { v };
                let head = match *f {
                    "replace" => "κσ.$ptrReplace(",
                    "swap" => "κσ.$ptrSwap(",
                    _ => "κσ.$ptrSwapN(",
                };
                let mut out = p.wrap(head, ", ");
                out.append(v);
                // (`swap_nonoverlapping(a, b, n)`: `n` places from each.)
                if let Some(n) = args.get(2) {
                    let n = self.emit_expr(n, None).0;
                    out.push(", ").append(n);
                }
                out.push(format!(", {cell})"));
                out
            }
            ["ptr", "write" | "write_volatile" | "write_unaligned"] => {
                let p = self.emit_expr(args.first()?, None).0;
                let a = args.get(1)?;
                let (v, t) = self.emit_expr(a, None);
                let v = self.by_value(a, v, &t);
                let mut f = p.wrap("((", ")[0] = ");
                f.append(v).push(", undefined)");
                f
            }
            ["Box", "into_raw"] if crate::typeck::ptr_cellable(&ty) => emit(self, 0).wrap("[", "]"),
            // (A whole object: a pointer that compares and hashes by identity.)
            ["Box", "into_raw"]
                if matches!(&ty, Ty::Ptr { inner, .. } if !matches!(**inner, Ty::Param(_) | Ty::Unknown | Ty::Var(_))) =>
            {
                emit(self, 0).wrap("new κσ.ObjPtr(", ")")
            }
            ["Box", "from_raw"]
                if args.first().and_then(|a| self.ty_of(a.syntax())).is_some_and(|t| {
                    matches!(&t, Ty::Ptr { inner, .. } if !crate::typeck::ptr_cellable(inner) && !matches!(**inner, Ty::Param(_) | Ty::Unknown | Ty::Var(_)))
                }) =>
            {
                let loc = self.location(c.syntax());
                emit(self, 0).wrap("κσ.$deref(", &format!(", {loc:?})"))
            }
            ["Box", "into_raw" | "from_raw" | "leak"] => emit(self, 0),
            ["mem", "transmute"] => {
                let a = args.first()?;
                let (f, t) = self.emit_expr(a, None);
                let from = self.ty_of(a.syntax()).unwrap_or(t).default_lit();
                let (Some(from), Some(to)) = (
                    crate::typeck::transmute_name(&from),
                    crate::typeck::transmute_name(&ty),
                ) else {
                    return Some((f, ty));
                };
                if from == to {
                    f
                } else {
                    call(
                        "transmute",
                        vec![f, Frag::text(format!("\"{from}\", \"{to}\""))],
                    )
                }
            }
            ["drop"] | ["mem", "drop"] => call("drop", vec![emit(self, 0)]),
            ["mem", "forget"] => call("forget", vec![emit(self, 0)]),
            ["panic", "catch_unwind"] => call("catchUnwind", vec![emit(self, 0)]),
            // `size_of::<u32>()` / `size_of_val(&x)`: the width rustc gives the type (a JS value has
            // none of its own).
            ["mem", "size_of" | "align_of" | "size_of_val" | "align_of_val"]
            | ["size_of" | "align_of" | "size_of_val" | "align_of_val"] => {
                let f = tail.last().copied().unwrap_or("size_of");
                let align = f.starts_with("align");
                let m = if f.ends_with("_val") {
                    args.first().and_then(|a| self.measure_val(a))
                } else {
                    turbofish_type(c).and_then(|t| {
                        let root = self.file_root.clone()?;
                        layout::type_layout(&t, &root)
                            .or_else(|| {
                                let ty = self.lower_type(&t);
                                self.ty_layout(&ty, &root)
                            })
                            .map(Measure::Fixed)
                    })
                };
                match m {
                    Some(Measure::Fixed(l)) => {
                        Frag::mapped(start, (if align { l.align } else { l.size }).to_string())
                    }
                    Some(Measure::Slice(l)) if align => Frag::mapped(start, l.align.to_string()),
                    // A slice: its length's worth of elements.
                    Some(Measure::Slice(l)) => {
                        let (s, _) = self.emit_expr(&strip_refs(args.first()?), None);
                        let mut f = Frag::mapped(start, "(");
                        f.append(s).push(format!(".length * {})", l.size));
                        f
                    }
                    None => {
                        let t = if f.ends_with("_val") {
                            args.first().and_then(|a| self.ty_of(strip_refs(a).syntax()))
                        } else {
                            turbofish_type(c).map(|t| self.lower_type(&t))
                        };
                        let what = format!(
                            "`{f}` of `{}`",
                            t.map(|t| t.describe()).unwrap_or_else(|| "this type".into())
                        );
                        self.unsupported(c.syntax(), &what);
                        Frag::text("0")
                    }
                }
            }
            ["mem", "needs_drop"] | ["needs_drop"] => {
                let root = self.file_root.clone();
                match turbofish_type(c).zip(root).and_then(|(t, root)| layout::needs_drop(&t, &root)) {
                    Some(b) => Frag::mapped(start, b.to_string()),
                    // A type parameter or a type with no layout here: `true`, which rustc
                    // documents as allowed for any type (the answer is a hint).
                    None if turbofish_type(c).is_some() => Frag::mapped(start, "true"),
                    None => {
                        let what = match turbofish_type(c) {
                            Some(t) => format!("`needs_drop` of `{}`", t.syntax().text()),
                            None => "`needs_drop` without a type (write `needs_drop::<T>()`)".into(),
                        };
                        self.unsupported(c.syntax(), &what);
                        Frag::text("false")
                    }
                }
            }
            ["mem", "swap"] => {
                let (a, b) = (args.first()?.clone(), args.get(1)?.clone());
                let (af, at) = self.emit_expr(&strip_refs(&a), None);
                let (bf, _) = self.emit_expr(&strip_refs(&b), None);
                // (`&mut` bindings to numbers, strings or `Option`s read their cells: `a[0]`, a
                // place too.)
                if is_place_ref(&a) && is_place_ref(&b) || cell_valued(&at) {
                    // `[a, b] = [b, a]`
                    let mut f = Frag::mapped(start, "([");
                    f.append(af.clone())
                        .push(", ")
                        .append(bf.clone())
                        .push("] = [")
                        .append(bf)
                        .push(", ")
                        .append(af)
                        .push("], undefined)");
                    f
                } else {
                    // `&mut` parameters: swap the objects' contents.
                    call("swapContents", vec![af, bf])
                }
            }
            ["mem", "replace" | "take"] => {
                let a = args.first()?.clone();
                let (af, at) = self.emit_expr(&strip_refs(&a), None);
                let new = if tail[1] == "take" {
                    Frag::text(default_value(self.types.range_defaults.get(&self.range_of(c.syntax())).unwrap_or(&ty)).unwrap_or_else(|| "undefined".into()))
                } else {
                    emit(self, 1)
                };
                if is_place_ref(&a) || cell_valued(&at) {
                    // `(($old, $new) => (a = $new, $old))(a, value)`
                    let mut f = Frag::mapped(start, "(($o, $n) => (");
                    f.append(af.clone())
                        .push(" = $n, $o))(")
                        .append(af)
                        .push(", ")
                        .append(new)
                        .push(")");
                    f
                } else {
                    call("replaceContents", vec![af, new])
                }
            }
            _ => return None,
        };
        Some((f, ty))
    }

    /// Whether indexing `base` is the built-in indexing of an array or slice, as far as the file
    /// says (an array local, field or result, a row of one, a `&[T]` local or parameter), not
    /// `Vec`'s `Index` impl: rustc reports its panic at the start of the indexing expression.
    pub(super) fn builtin_index_base(&self, base: &ast::Expr) -> bool {
        use typeck::Decl;
        let Some(root) = self.file_root.clone() else {
            return false;
        };
        // (`aa[0][i]`: the rows of `aa` must be arrays too.)
        let mut place = super::strip_parens_expr(base);
        let mut depth = 1;
        while let ast::Expr::IndexExpr(ix) = &place {
            let Some(b) = ix.base() else { return false };
            place = super::strip_parens_expr(&b);
            depth += 1;
        }
        let at = ra_ap_syntax::TextSize::from(self.off(place.syntax()) as u32);
        let dims = match typeck::decl_at(&root, &place, at) {
            Some(Decl::Let(Some(t), _) | Decl::Param(Some(t))) => match &t {
                ast::Type::RefType(r) if matches!(r.ty(), Some(ast::Type::SliceType(_))) => 1,
                t => typeck::array_type_dims(t).len(),
            },
            Some(Decl::Let(None, Some(init))) => typeck::array_dims_in_file(&init, 0).len(),
            _ => typeck::array_dims_in_file(&place, 0).len(),
        };
        dims >= depth
    }

    /// What `size_of_val(arg)` measures: what `arg` points to. The checker erases boxes,
    /// references and array lengths, so a local's declared type (or a `Box::new` / `vec!`
    /// initializer, or the array's length as the file gives it) says first.
    fn measure_val(&self, arg: &ast::Expr) -> Option<Measure> {
        use typeck::Decl;
        let root = self.file_root.clone()?;
        let decl = |e: &ast::Expr| {
            let at = ra_ap_syntax::TextSize::from(self.off(e.syntax()) as u32);
            typeck::decl_at(&root, e, at)
        };
        let elem_of = |e: &ast::Expr| match self.ty_of(e.syntax()) {
            Some(Ty::Vec(t)) => self.ty_layout(&t, &root),
            _ => None,
        };
        let place = match super::strip_parens_expr(arg) {
            ast::Expr::RefExpr(r) => r.expr()?,
            // A reference value: `s: &[T]` or `&T`.
            other => {
                if let Some(Decl::Let(Some(t), _) | Decl::Param(Some(t))) = decl(&other)
                    && let ast::Type::RefType(r) = &t
                {
                    return match r.ty()? {
                        ast::Type::SliceType(s) => {
                            layout::type_layout(&s.ty()?, &root).map(Measure::Slice)
                        }
                        t => layout::type_layout(&t, &root).map(Measure::Fixed),
                    };
                }
                return match self.ty_of(other.syntax())? {
                    Ty::Vec(_) => elem_of(&other).map(Measure::Slice),
                    t => self.ty_layout(&t, &root).map(Measure::Fixed),
                };
            }
        };
        let mut dims = Vec::new();
        match decl(&place) {
            Some(Decl::Let(Some(t), _) | Decl::Param(Some(t))) => {
                return layout::type_layout(&t, &root).map(Measure::Fixed);
            }
            Some(Decl::Let(None, Some(init))) => {
                let text = init.syntax().text().to_string();
                if text.starts_with("Box::new(") {
                    return Some(Measure::Fixed(layout::POINTER));
                }
                if text.starts_with("vec!") || text.starts_with("Vec::") {
                    return Some(Measure::Fixed(layout::VEC));
                }
                dims = typeck::array_dims_in_file(&init, 0);
            }
            _ => {}
        }
        let ty = self.ty_of(place.syntax())?;
        let Ty::Vec(_) = ty else {
            return self.ty_layout(&ty, &root).map(Measure::Fixed);
        };
        if dims.is_empty() {
            dims = typeck::array_dims_in_file(&place, 0);
        }
        if !dims.is_empty() {
            let mut elem = ty;
            for _ in &dims {
                let Ty::Vec(t) = elem else {
                    return None;
                };
                elem = *t;
            }
            let l = self.ty_layout(&elem, &root)?;
            let n: u64 = dims.iter().map(|&d| d as u64).product();
            return Some(Measure::Fixed(layout::plain(n * l.size, l.align)));
        }
        // `&xs[1..4]`
        if let ast::Expr::IndexExpr(ix) = super::strip_parens_expr(&place)
            && matches!(ix.index(), Some(ast::Expr::RangeExpr(_)))
        {
            return elem_of(&place).map(Measure::Slice);
        }
        None
    }

    /// The layout rustc gives a checked type: the number kinds, `bool`, `char`, tuples and the
    /// file's non-generic structs and enums.
    fn ty_layout(&self, t: &Ty, root: &SyntaxNode) -> Option<Layout> {
        match t {
            Ty::Tuple(ts) => Some(layout::reordered(
                &ts.iter()
                    .map(|t| self.ty_layout(t, root))
                    .collect::<Option<Vec<_>>>()?,
            )),
            Ty::Unit => Some(layout::plain(0, 1)),
            Ty::Adt(n, args) if args.is_empty() => layout::named_layout(n, root),
            t => {
                let n = u64::from(byte_width(t)?);
                Some(layout::plain(n, n.max(1)))
            }
        }
    }
}

/// What `size_of_val` / `align_of_val` find.
enum Measure {
    Fixed(Layout),
    /// A slice, by its element's layout: its size is known when the code runs.
    Slice(Layout),
}

/// `&mut x`, `&mut v[i]`, `&mut self.f`: a place JS can assign.
fn is_place_ref(e: &ast::Expr) -> bool {
    match e {
        ast::Expr::RefExpr(r) => r.expr().is_some_and(|i| is_pure(&i)),
        ast::Expr::ParenExpr(p) => p.expr().is_some_and(|i| is_place_ref(&i)),
        _ => false,
    }
}

/// The type a call names with a turbofish (`size_of::<u32>()`).
fn turbofish_type(c: &ast::CallExpr) -> Option<ast::Type> {
    use ra_ap_syntax::ast::HasGenericArgs;
    let ast::Expr::PathExpr(p) = c.expr()? else {
        return None;
    };
    p.path()?
        .segment()?
        .generic_arg_list()?
        .generic_args()
        .find_map(|a| match a {
            ast::GenericArg::TypeArg(t) => t.ty(),
            _ => None,
        })
}

/// `size_of::<T>()` for the types whose width is fixed in rustc: the number kinds, `bool`,
/// `char` and `()`.
fn byte_width(t: &Ty) -> Option<u32> {
    Some(match t {
        Ty::Int(k) => k.bits() / 8,
        Ty::IntLit => 4,
        Ty::Float { f32: true } => 4,
        Ty::Float { f32: false } => 8,
        Ty::Bool => 1,
        Ty::Char => 4,
        Ty::Unit => 0,
        _ => return None,
    })
}

fn int_bits(k: IntKind) -> u32 {
    match k {
        IntKind::I8 | IntKind::U8 => 8,
        IntKind::I16 | IntKind::U16 => 16,
        IntKind::I32 | IntKind::U32 => 32,
        _ => 64,
    }
}

/// The other signedness of the same width (`u32::cast_signed` gives `i32`).
fn flip_sign(k: IntKind) -> IntKind {
    match k {
        IntKind::I8 => IntKind::U8,
        IntKind::I16 => IntKind::U16,
        IntKind::I32 => IntKind::U32,
        IntKind::I64 => IntKind::U64,
        IntKind::I128 => IntKind::U128,
        IntKind::Isize => IntKind::Usize,
        IntKind::U8 => IntKind::I8,
        IntKind::U16 => IntKind::I16,
        IntKind::U32 => IntKind::I32,
        IntKind::U64 => IntKind::I64,
        IntKind::U128 => IntKind::I128,
        IntKind::Usize => IntKind::Isize,
    }
}

/// Why `mem::zeroed()` of a type has no value: the type whose all-zeros bits aren't valid.
pub(super) struct NoZero(String);

impl Codegen<'_> {
    /// `mem::zeroed()`: JS for the all-zeros value of the call's type (from its turbofish, the
    /// `let` it initializes, or the checked type): 0, `false`, `'\0'`, `None`, null raw
    /// pointers, and tuples, arrays and structs of those (an enum: its fieldless variant whose
    /// discriminant is 0). References, boxes, `String` / `Vec` and function pointers are never
    /// all zeros (rustc's `invalid_value` lint).
    /// The value `write_bytes(p, b, n)` fills with, as a function: an all-zero `T`, or the byte
    /// itself for a `u8` / `i8` buffer.
    pub(super) fn write_bytes_value(&mut self, node: &SyntaxNode, elem: &Ty, byte: Option<&ast::Expr>) -> Frag {
        if matches!(elem, Ty::Int(IntKind::U8 | IntKind::I8))
            && let Some(b) = byte
        {
            let (f, _) = self.emit_expr(b, None);
            let f = if matches!(elem, Ty::Int(IntKind::I8)) { f.wrap("((", ") << 24 >> 24)") } else { f };
            return f.wrap("(($b) => () => $b)(", ")");
        }
        let z = match self.zero_of_ty(elem, 0) {
            Ok(js) => js,
            Err(_) => {
                self.error(node, format!("the type `{}` does not permit zero-initialization", elem.describe()));
                "undefined".into()
            }
        };
        Frag::text(format!("() => {z}"))
    }

    pub(super) fn emit_zeroed(&mut self, c: &ast::CallExpr, ty: &Ty) -> Frag {
        let start = self.off(c.syntax());
        // (Else the checked type written out, so a struct's array fields keep their lengths.)
        let written = turbofish_type(c)
            .or_else(|| let_type_of(c.syntax()))
            .or_else(|| {
                let text = ty.describe();
                (!text.contains('{')).then(|| layout::parse_type(&text)).flatten()
            });
        let z = match (&written, self.file_root.clone()) {
            (Some(t), Some(root)) => self.zero_of_type(t, &root, &HashMap::new(), 0),
            _ => self.zero_of_ty(ty, 0),
        };
        match z {
            Ok(js) => Frag::mapped(start, js),
            Err(NoZero(t)) => {
                self.error(
                    c.syntax(),
                    format!("the type `{t}` does not permit zero-initialization"),
                );
                Frag::mapped(start, "undefined")
            }
        }
    }

    /// The zero of a written type; `subst`: the type arguments of the struct whose fields these
    /// are.
    fn zero_of_type(
        &mut self,
        t: &ast::Type,
        root: &SyntaxNode,
        subst: &HashMap<String, ast::Type>,
        depth: usize,
    ) -> Result<String, NoZero> {
        use ra_ap_syntax::ast::{HasGenericArgs, HasGenericParams, HasName};
        let no = || NoZero(t.syntax().text().to_string());
        if depth > 16 {
            return Err(no());
        }
        match t {
            ast::Type::ParenType(p) => match p.ty() {
                Some(t) => self.zero_of_type(&t, root, subst, depth + 1),
                None => Err(no()),
            },
            ast::Type::PtrType(_) => Ok("null".into()),
            ast::Type::TupleType(tt) => {
                let parts = tt
                    .fields()
                    .map(|f| self.zero_of_type(&f, root, subst, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(if parts.is_empty() {
                    "undefined".into()
                } else {
                    format!("[{}]", parts.join(", "))
                })
            }
            ast::Type::ArrayType(a) => {
                let n = typeck::array_type_len(t).ok_or_else(no)?;
                let elem = a.ty().ok_or_else(no)?;
                let z = self.zero_of_type(&elem, root, subst, depth + 1)?;
                Ok(if n <= 16 {
                    format!("[{}]", vec![z; n].join(", "))
                } else {
                    format!("Array.from({{ length: {n} }}, () => {z})")
                })
            }
            ast::Type::PathType(p) => {
                let seg = p.path().and_then(|p| p.segment()).ok_or_else(no)?;
                let name = seg.name_ref().ok_or_else(no)?.text().to_string();
                let args: Vec<ast::Type> = seg
                    .generic_arg_list()
                    .map(|g| {
                        g.generic_args()
                            .filter_map(|a| match a {
                                ast::GenericArg::TypeArg(t) => t.ty(),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if args.is_empty()
                    && let Some(s) = subst.get(&name)
                {
                    return self.zero_of_type(s, root, &HashMap::new(), depth + 1);
                }
                if name == "Option" {
                    return Ok("null".into());
                }
                let lowered = self.lower_type(t);
                if let Ok(z) = self.zero_of_prim(&lowered) {
                    return Ok(z);
                }
                // The file's structs (by their written field types, for array lengths).
                if let Some(s) = root
                    .descendants()
                    .filter_map(ast::Struct::cast)
                    .find(|s| s.name().is_some_and(|n| n.text() == name))
                {
                    let params: Vec<String> = s
                        .generic_param_list()
                        .map(|l| {
                            l.type_or_const_params()
                                .filter_map(|p| match p {
                                    ast::TypeOrConstParam::Type(tp) => {
                                        tp.name().map(|n| n.text().to_string())
                                    }
                                    _ => None,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let inner: HashMap<String, ast::Type> = params.into_iter().zip(args).collect();
                    let tys: Vec<Option<ast::Type>> = match s.field_list() {
                        Some(ast::FieldList::RecordFieldList(l)) => {
                            l.fields().map(|f| f.ty()).collect()
                        }
                        Some(ast::FieldList::TupleFieldList(l)) => {
                            l.fields().map(|f| f.ty()).collect()
                        }
                        None => Vec::new(),
                    };
                    let parts = tys
                        .into_iter()
                        .map(|f| self.zero_of_type(&f.ok_or_else(no)?, root, &inner, depth + 1))
                        .collect::<Result<Vec<_>, _>>()?;
                    return Ok(format!("new {}({})", self.class(&name), parts.join(", ")));
                }
                self.zero_of_ty(&lowered, depth + 1).map_err(|_| no())
            }
            _ => Err(no()),
        }
    }

    /// The zero of a number, `bool` or `char`.
    fn zero_of_prim(&self, t: &Ty) -> Result<String, NoZero> {
        match t {
            Ty::Int(_) | Ty::IntLit | Ty::Float { .. } | Ty::Bool | Ty::Char => {
                Ok(t.default_js().unwrap_or("0").into())
            }
            Ty::Unit => Ok("undefined".into()),
            _ => Err(NoZero(t.describe())),
        }
    }

    /// The zero of a checked type (with no array lengths: those come from the written type).
    pub(super) fn zero_of_ty(&mut self, t: &Ty, depth: usize) -> Result<String, NoZero> {
        let no = || NoZero(t.describe());
        if depth > 16 {
            return Err(no());
        }
        match t {
            Ty::Option(_) => Ok("null".into()),
            Ty::Tuple(ts) => Ok(format!(
                "[{}]",
                ts.iter()
                    .map(|t| self.zero_of_ty(t, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(", ")
            )),
            Ty::Adt(n, args) => {
                let def = self.types.adts.defs.get(n).ok_or_else(no)?;
                if def.is_enum {
                    let v = def
                        .variants
                        .iter()
                        .find(|v| v.discr == 0 && v.fields.is_empty())
                        .ok_or_else(no)?;
                    return Ok(format!("{}.{}", self.class(n), v.name));
                }
                let sub: HashMap<String, Ty> =
                    def.type_params.iter().cloned().zip(args.iter().cloned()).collect();
                let fields: Vec<Ty> = def
                    .variants
                    .first()
                    .ok_or_else(no)?
                    .fields
                    .iter()
                    .map(|f| crate::typeck::subst_params(&f.ty, &sub))
                    .collect();
                let parts = fields
                    .iter()
                    .map(|f| self.zero_of_ty(f, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(format!("new {}({})", self.class(n), parts.join(", ")))
            }
            t => self.zero_of_prim(t),
        }
    }
}

/// The written type of the `let` a call initializes (through `unsafe { .. }` and parentheses).
fn let_type_of(node: &SyntaxNode) -> Option<ast::Type> {
    use ra_ap_syntax::SyntaxKind;
    let mut n = node.clone();
    loop {
        let p = n.parent()?;
        if let Some(l) = ast::LetStmt::cast(p.clone()) {
            return if l.initializer().is_some_and(|i| i.syntax() == &n) {
                l.ty()
            } else {
                None
            };
        }
        let through = match p.kind() {
            SyntaxKind::PAREN_EXPR | SyntaxKind::BLOCK_EXPR => true,
            SyntaxKind::STMT_LIST => ast::StmtList::cast(p.clone())
                .and_then(|s| s.tail_expr())
                .is_some_and(|t| t.syntax() == &n),
            _ => false,
        };
        if !through {
            return None;
        }
        n = p;
    }
}

/// What `mem::swap` / `replace` / `take` reach through a `&mut` binding (`a: &mut i32`, `let r =
/// &mut s;`): a number, string, bool, char or `Option` lives in a cell, which the binding reads
/// as an assignable place (`a[0]`), not an object whose contents could be swapped.
fn cell_valued(t: &Ty) -> bool {
    let t = match t {
        Ty::MutRef(i) => i,
        t => t,
    };
    t.is_js_primitive() || matches!(t, Ty::Option(_))
}
