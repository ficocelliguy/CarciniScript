//! `type` aliases, as a pre-pass over the source text: each use of an alias (at the top of the
//! file, or inside a block for that block: `type Grid<T> = Vec<Vec<T>>;`) is replaced by the type it stands for, with its generic
//! arguments filled in, and the alias items go away. In expressions and patterns an alias of a
//! path type is written with turbofish (`Pt::new()` → `Point::new()`, `Ints::new()` →
//! `Vec::<i32>::new()`). An `OffsetMap` keeps positions pointing at the original text.

use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, SyntaxNode, TextRange, TextSize,
    ast::{self, HasGenericArgs, HasGenericParams, HasModuleItem, HasName, HasVisibility},
};

use crate::macros::EDITION;
use crate::mbe::OffsetMap;

struct Alias {
    name: String,
    params: Vec<String>,
    /// Each parameter's default (`E = Error`), for a use that leaves it out.
    defaults: Vec<Option<String>>,
    body: ast::Type,
    item: SyntaxNode,
    /// Where it can be used: the file, or the block it's declared in.
    scope: TextRange,
}

fn aliases(file: &SourceFile) -> Vec<Alias> {
    let mut out = Vec::new();
    let local = file
        .syntax()
        .descendants()
        .filter(|n| {
            n.parent()
                .is_some_and(|p| p.kind() == SyntaxKind::STMT_LIST)
        })
        .filter_map(ast::TypeAlias::cast);
    for t in file
        .items()
        .filter_map(|i| match i {
            ast::Item::TypeAlias(t) => Some(t),
            _ => None,
        })
        .chain(local)
    {
        let (Some(name), Some(body)) = (t.name(), t.ty()) else {
            continue;
        };
        let params = t
            .generic_param_list()
            .map(|l| {
                l.type_or_const_params()
                    .filter_map(|p| match p {
                        ast::TypeOrConstParam::Type(tp) => tp.name().map(|n| n.text().to_string()),
                        ast::TypeOrConstParam::Const(cp) => cp.name().map(|n| n.text().to_string()),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let defaults = t
            .generic_param_list()
            .map(|l| {
                l.type_or_const_params()
                    .filter_map(|p| match p {
                        ast::TypeOrConstParam::Type(tp) => tp
                            .name()
                            .map(|_| tp.default_type().map(|d| d.syntax().text().to_string())),
                        ast::TypeOrConstParam::Const(cp) => cp.name().map(|_| None),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let scope = match t.syntax().parent() {
            Some(p) if p.kind() == SyntaxKind::STMT_LIST => p.text_range(),
            _ => file.syntax().text_range(),
        };
        out.push(Alias {
            name: name.text().to_string(),
            params,
            defaults,
            body,
            item: t.syntax().clone(),
            scope,
        });
    }
    out
}

/// The alias `name` means at `n`: the one of the innermost scope around it.
fn find<'a>(table: &'a [Alias], name: &str, n: &SyntaxNode) -> Option<&'a Alias> {
    table
        .iter()
        .filter(|a| a.name == name && a.scope.contains_range(n.text_range()))
        .min_by_key(|a| a.scope.len())
}

pub fn has_aliases(text: &str) -> bool {
    text.contains("type ") && !aliases(&crate::macros::parse_tree(text)).is_empty()
}

/// The alias's type with `args` (source text) for its parameters.
fn instantiate(a: &Alias, args: &[String]) -> String {
    let mut out = String::new();
    for t in a
        .body
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
    {
        let param = (t.kind() == SyntaxKind::IDENT
            && t.parent().is_some_and(|p| p.kind() == SyntaxKind::NAME_REF))
        .then(|| a.params.iter().position(|p| p == t.text()))
        .flatten();
        match param {
            Some(i) => out.push_str(
                args.get(i)
                    .or_else(|| a.defaults.get(i)?.as_ref())
                    .map_or("_", String::as_str),
            ),
            None => out.push_str(t.text()),
        }
    }
    if matches!(
        a.body,
        ast::Type::DynTraitType(_) | ast::Type::ImplTraitType(_)
    ) {
        out = format!("({out})");
    }
    out
}

/// A path type's text as an expression path: generic arguments with turbofish.
fn turbofish(ty: &str) -> Option<String> {
    let file = SourceFile::parse(&format!("type X = {ty};"), EDITION).tree();
    let Some(ast::Item::TypeAlias(t)) = file.items().next() else {
        return None;
    };
    let Some(ast::Type::PathType(p)) = t.ty() else {
        return None;
    };
    let path = p.path()?;
    let mut segs: Vec<ast::PathSegment> = std::iter::successors(Some(path), |p| p.qualifier())
        .filter_map(|p| p.segment())
        .collect();
    segs.reverse();
    let mut parts = Vec::new();
    for s in segs {
        let mut part = s.name_ref()?.text().to_string();
        if let Some(g) = s.generic_arg_list() {
            let g = g.syntax().text().to_string();
            part.push_str("::");
            part.push_str(g.trim_start_matches("::"));
        }
        parts.push(part);
    }
    Some(parts.join("::"))
}

/// Whether a generic parameter named `name` around `n` shadows the alias.
fn shadowed(n: &SyntaxNode, name: &str) -> bool {
    n.ancestors().any(|a| {
        let params = ast::Fn::cast(a.clone())
            .and_then(|x| x.generic_param_list())
            .or_else(|| ast::Impl::cast(a.clone()).and_then(|x| x.generic_param_list()))
            .or_else(|| ast::Struct::cast(a.clone()).and_then(|x| x.generic_param_list()))
            .or_else(|| ast::Enum::cast(a.clone()).and_then(|x| x.generic_param_list()))
            .or_else(|| ast::Trait::cast(a.clone()).and_then(|x| x.generic_param_list()));
        params.is_some_and(|l| {
            l.type_or_const_params().any(|p| match p {
                ast::TypeOrConstParam::Type(tp) => tp.name().is_some_and(|x| x.text() == name),
                ast::TypeOrConstParam::Const(cp) => cp.name().is_some_and(|x| x.text() == name),
            })
        })
    })
}

fn generic_args(seg: &ast::PathSegment) -> Vec<String> {
    seg.generic_arg_list()
        .map(|l| {
            // (Lifetimes aren't among the parameters: they're erased.)
            l.generic_args()
                .filter(|g| !matches!(g, ast::GenericArg::LifetimeArg(_)))
                .map(|g| g.syntax().text().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Expand every alias in `text`, recording the edits in `map`.
pub fn expand(text: &mut String, map: &mut OffsetMap) {
    // Each round replaces the uses outside the aliases; one alias's body may name another, so
    // repeat until nothing changes, then drop the alias items.
    for round in 0..16 {
        let file = crate::macros::parse_tree(text);
        let table = aliases(&file);
        if table.is_empty() {
            return;
        }
        let in_alias = |n: &SyntaxNode| {
            table
                .iter()
                .any(|a| a.item.text_range().contains_range(n.text_range()))
        };
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for n in file.syntax().descendants() {
            if let Some(pt) = ast::PathType::cast(n.clone()) {
                let Some(path) = pt.path() else { continue };
                if path.qualifier().is_some() {
                    continue;
                }
                let Some(seg) = path.segment() else { continue };
                let Some(name) = seg.name_ref() else { continue };
                let Some(a) = find(&table, name.text(), &n) else {
                    continue;
                };
                if in_alias(&n) || shadowed(&n, name.text()) {
                    continue;
                }
                let r = n.text_range();
                edits.push((
                    r.start().into(),
                    r.end().into(),
                    instantiate(a, &generic_args(&seg)),
                ));
            } else if let Some(p) = ast::Path::cast(n.clone()) {
                // An expression or pattern path starting with an alias: `Pt::new()`, `Pt { .. }`.
                if p.syntax()
                    .parent()
                    .is_some_and(|x| ast::Path::can_cast(x.kind()))
                    || n.ancestors().any(|x| {
                        ast::PathType::can_cast(x.kind())
                            || ast::Use::can_cast(x.kind())
                            || ast::Attr::can_cast(x.kind())
                            || ast::MacroCall::can_cast(x.kind())
                    })
                {
                    continue;
                }
                let Some(first) = std::iter::successors(Some(p.clone()), |p| p.qualifier()).last()
                else {
                    continue;
                };
                let Some(seg) = first.segment() else { continue };
                let Some(name) = seg.name_ref() else { continue };
                let Some(a) = find(&table, name.text(), &n) else {
                    continue;
                };
                if in_alias(&n) || shadowed(&n, name.text()) {
                    continue;
                }
                let Some(new) = turbofish(&instantiate(a, &generic_args(&seg))) else {
                    continue;
                };
                let r = seg.syntax().text_range();
                edits.push((r.start().into(), r.end().into(), new));
            } else if n.kind() == SyntaxKind::TOKEN_TREE
                && n.ancestors().any(|p| ast::MacroCall::can_cast(p.kind()))
                && !n.ancestors().any(|p| {
                    ast::MacroRules::can_cast(p.kind()) || ast::MacroDef::can_cast(p.kind())
                })
            {
                // A macro call's arguments: `println!("{}", Pt::ORIGIN)`, an alias starting a path
                // (followed by `::`, not after one).
                let toks: Vec<_> = n
                    .children_with_tokens()
                    .filter_map(|e| e.into_token())
                    .filter(|t| !matches!(t.kind(), SyntaxKind::WHITESPACE | SyntaxKind::COMMENT))
                    .collect();
                // The tokens inside a turbofish's `<..>` (`Vec::<Pt>::new()`, `size_of::<Pt>()`),
                // where an alias is a type.
                let mut in_ty = vec![false; toks.len()];
                let mut depth = 0i32;
                for j in 0..toks.len() {
                    let x = toks[j].text();
                    let prev = |k: usize| (j >= k).then(|| toks[j - k].text());
                    if depth > 0 {
                        in_ty[j] = true;
                        match x {
                            "<" => depth += 1,
                            // (`->` in a `fn() -> T` isn't a closing `>`.)
                            ">" if prev(1) == Some("-") => {}
                            ">" | ">>" => depth -= x.len() as i32,
                            _ => {}
                        }
                        depth = depth.max(0);
                    } else if x == "<"
                        && (prev(1) == Some("::") || (prev(1) == Some(":") && prev(2) == Some(":")))
                    {
                        depth = 1;
                    }
                }
                for (i, t) in toks.iter().enumerate() {
                    let at = |j: usize| toks.get(j).map(|t| t.text().to_string());
                    let path_next = at(i + 1).as_deref() == Some("::")
                        || (at(i + 1).as_deref() == Some(":") && at(i + 2).as_deref() == Some(":"));
                    let path_before = i > 0
                        && matches!(at(i - 1).as_deref(), Some("::" | ":" | "$" | "." | "'"));
                    // An alias as a type: in a turbofish, or after `as`.
                    let as_type = !path_next
                        && (in_ty[i] || (i > 0 && at(i - 1).as_deref() == Some("as")));
                    if t.kind() != SyntaxKind::IDENT || !(path_next || as_type) || path_before {
                        continue;
                    }
                    let Some(a) = find(&table, t.text(), &n) else {
                        continue;
                    };
                    if in_alias(&n) || shadowed(&n, t.text()) {
                        continue;
                    }
                    // A generic alias takes its arguments by turbofish: `C::<i32>::MIN`.
                    let mut end = t.text_range().end();
                    let mut args = Vec::new();
                    // (A type takes them without the turbofish: `Vec::<C<i32>>`, and may leave
                    // them to the defaults.)
                    let lt = if as_type {
                        i + 1
                    } else if at(i + 1).as_deref() == Some("::") {
                        i + 2
                    } else {
                        i + 3
                    };
                    let has_args = at(lt).as_deref() == Some("<");
                    if !a.params.is_empty() && !has_args && !as_type {
                        continue;
                    }
                    if !a.params.is_empty() && has_args {
                        // (`>>` closes two.)
                        let (mut depth, mut arg_start, mut close) = (0i32, lt + 1, None);
                        for (j, x) in toks.iter().enumerate().skip(lt) {
                            match x.text() {
                                "<" | "(" | "[" => depth += 1,
                                ")" | "]" => depth -= 1,
                                ">" | ">>" => depth -= x.text().len() as i32,
                                "," if depth == 1 => {
                                    args.push((arg_start, j));
                                    arg_start = j + 1;
                                }
                                _ => {}
                            }
                            if depth <= 0 {
                                close = (depth == 0).then_some(j);
                                break;
                            }
                        }
                        let Some(close) = close else { continue };
                        if arg_start < close {
                            args.push((arg_start, close));
                        }
                        end = toks[close].text_range().end();
                    }
                    let text_of = |(s, e): (usize, usize)| {
                        let r = TextRange::new(
                            toks[s].text_range().start(),
                            toks[e - 1].text_range().end(),
                        ) - n.text_range().start();
                        n.text().to_string()[r].to_string()
                    };
                    let args: Vec<String> = args.into_iter().map(text_of).collect();
                    let new = if as_type {
                        instantiate(a, &args)
                    } else {
                        let Some(new) = turbofish(&instantiate(a, &args)) else {
                            continue;
                        };
                        new
                    };
                    edits.push((t.text_range().start().into(), end.into(), new));
                }
            }
        }
        if edits.is_empty() || round == 15 {
            for a in &table {
                let r = a.item.text_range();
                edits.push((r.start().into(), r.end().into(), String::new()));
            }
        }
        let done = edits.iter().all(|e| e.2.is_empty());
        edits.sort_by_key(|e| std::cmp::Reverse((e.0, e.1)));
        let mut last_start = usize::MAX;
        for (a, b, new) in edits {
            if b > last_start {
                continue;
            }
            text.replace_range(a..b, &new);
            map.replace(a, b, new.len());
            last_start = a;
        }
        if done {
            return;
        }
    }
}

/// Whether `text` may rename a std item in a `use` (`use std::collections::HashMap as Map;`).
pub fn has_use_renames(text: &str) -> bool {
    text.contains("use ") && text.contains(" as ")
}

/// `use std::collections::HashMap as Map;` (also `core::` / `alloc::`, in a list, and modules:
/// `use std::collections as coll;`): each use of `Map` in the file is written as the path it
/// stands for, `std::collections::HashMap`, which the compiler knows. (Renames of the file's own
/// items and of crates are resolved elsewhere.) Whether anything changed.
pub fn expand_use_renames(text: &mut String, map: &mut OffsetMap) -> bool {
    let file = crate::macros::parse_tree(text);
    let mut renames: std::collections::HashMap<String, String> = Default::default();
    let mut uses = Vec::new();
    for u in file.syntax().descendants().filter_map(ast::Use::cast) {
        uses.push(u.syntax().text_range());
        for (mut path, rename, star) in crate::typeck::use_leaves(&u) {
            let Some(r) = rename else { continue };
            if path.last().is_some_and(|s| s == "self") {
                path.pop();
            }
            if star
                || r == "_"
                || path.len() < 2
                || path.last() == Some(&r)
                || !matches!(path[0].as_str(), "std" | "core" | "alloc")
                // (`use std::fmt::Write as FmtWrite;`: the bundled renames already wrote its
                // uses as the prelude's `FmtWrite`.)
                || crate::bundled::renamed_item(&path).is_some()
            {
                continue;
            }
            renames.insert(r, path.join("::"));
        }
    }
    // (Not when the file declares something of that name too.)
    for n in file.syntax().descendants().filter_map(ast::Name::cast) {
        let is_rename = n
            .syntax()
            .parent()
            .is_some_and(|p| p.kind() == SyntaxKind::RENAME);
        if !is_rename {
            renames.remove(n.text());
        }
    }
    if renames.is_empty() {
        return false;
    }
    let mut edits = rename_uses_of(&file, &renames, &uses);
    let changed = !edits.is_empty();
    apply(text, map, &mut edits);
    changed
}

/// Non-trivia tokens of `file`.
fn tokens(file: &SourceFile) -> Vec<ra_ap_syntax::SyntaxToken> {
    file.syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| !t.kind().is_trivia())
        .collect()
}

/// Edits writing each use of a renamed name (a path's first segment, not a field, method, macro
/// or the name of something declared) as what it stands for. Not inside `uses`.
fn rename_uses_of(
    file: &SourceFile,
    renames: &std::collections::HashMap<String, String>,
    uses: &[TextRange],
) -> Vec<(usize, usize, String)> {
    let toks = tokens(file);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if t.kind() != SyntaxKind::IDENT {
            continue;
        }
        let Some(full) = renames.get(t.text()) else {
            continue;
        };
        let r = t.text_range();
        let prev = if i > 0 { toks[i - 1].text() } else { "" };
        let next = toks.get(i + 1).map(|t| t.text()).unwrap_or("");
        if uses.iter().any(|u| u.contains_range(r))
            || matches!(prev, "." | "::" | "$" | "'")
            || (prev == ":" && i >= 2 && toks[i - 2].text() == ":")
            || next == "!"
            || t.parent_ancestors()
                .any(|a| a.kind() == SyntaxKind::MACRO_RULES)
            || t.parent().is_some_and(|p| {
                p.kind() == SyntaxKind::NAME
                    || p.parent().is_some_and(|g| {
                        matches!(
                            g.kind(),
                            SyntaxKind::RECORD_EXPR_FIELD | SyntaxKind::RECORD_PAT_FIELD
                        )
                    })
            })
        {
            continue;
        }
        edits.push((usize::from(r.start()), usize::from(r.end()), full.clone()));
    }
    edits
}

pub(crate) fn apply(text: &mut String, map: &mut OffsetMap, edits: &mut [(usize, usize, String)]) {
    edits.sort_by_key(|e| std::cmp::Reverse((e.0, e.1)));
    let mut last_start = usize::MAX;
    for (a, b, new) in edits.iter() {
        if *b > last_start {
            continue;
        }
        text.replace_range(*a..*b, new);
        map.replace(*a, *b, new.len());
        last_start = *a;
    }
}

/// An edit removing `rename` (` as Name`) with the whitespace before it.
fn drop_rename(text: &str, rename: &ast::Rename) -> (usize, usize, String) {
    let r = rename.syntax().text_range();
    let end = usize::from(r.end());
    let start = usize::from(r.start());
    let start = start - (text[..start].len() - text[..start].trim_end().len());
    (start, end, String::new())
}

fn is_std_crate(name: &str) -> bool {
    matches!(name, "std" | "core" | "alloc")
}

/// Whether `text` may rename a crate (`extern crate itertools as it;`).
pub fn has_crate_renames(text: &str) -> bool {
    text.contains("extern crate") && text.contains(" as ")
        || (text.contains("js_sys") && !text.contains("mod js_sys"))
        || (text.contains("wasm_bindgen") && !text.contains("mod wasm_bindgen"))
}

/// `extern crate itertools as it;` (std or a bundled crate): the rename goes, and each path
/// starting with `it::` (also `crate::it::`, and in a `use`) starts with `itertools::` instead
/// (`std::` for `extern crate alloc as core_alloc;`). Between std's crates (`extern crate core as
/// std;`, `extern crate std as alloc;`) only the rename goes: they're one crate here. Other
/// crates are left for the "unresolved" error.
pub fn expand_crate_renames(text: &mut String, map: &mut OffsetMap) -> bool {
    let file = crate::macros::parse_tree(text);
    let mut renames: std::collections::HashMap<String, String> = Default::default();
    let mut edits = Vec::new();
    for e in file
        .syntax()
        .descendants()
        .filter_map(ast::ExternCrate::cast)
    {
        let (Some(n), Some(rename)) = (e.name_ref(), e.rename()) else {
            continue;
        };
        let Some(alias) = rename.name() else { continue };
        let (name, alias) = (n.text().to_string(), alias.text().to_string());
        let known = is_std_crate(&name) || crate::typeck::crates::BUNDLED.contains(&name.as_str());
        if !known || name == alias {
            continue;
        }
        edits.push(drop_rename(text, &rename));
        if is_std_crate(&name) && !is_std_crate(&alias) {
            // (std's paths are the best known.)
            renames.insert(alias, "std".to_string());
        } else if !is_std_crate(&name) {
            renames.insert(alias, name);
        }
    }
    // `js_sys::Math::floor(x)`: wasm-bindgen's crate of JS globals is the `js` crate here.
    if text.contains("js_sys") && !text.contains("mod js_sys") {
        renames.entry("js_sys".to_string()).or_insert_with(|| "js".to_string());
    }
    // `use wasm_bindgen::prelude::*;`, `wasm_bindgen::JsValue`, `wasm_bindgen::closure::Closure`: its
    // JS types are the `js` crate's too.
    if text.contains("wasm_bindgen") && !text.contains("mod wasm_bindgen") {
        renames
            .entry("wasm_bindgen".to_string())
            .or_insert_with(|| "js".to_string());
    }
    if edits.is_empty() && renames.is_empty() {
        return false;
    }
    let toks = tokens(&file);
    // (In a macro call's tokens, `::` is two `:`s: `println!("{}", it::join(..))`.)
    let colon2_at = |j: usize| {
        toks.get(j).is_some_and(|t| t.text() == "::")
            || (toks.get(j).is_some_and(|t| t.text() == ":")
                && toks.get(j + 1).is_some_and(|n| {
                    n.text() == ":" && n.text_range().start() == toks[j].text_range().end()
                }))
    };
    for (i, t) in toks.iter().enumerate() {
        if t.kind() != SyntaxKind::IDENT
            || !colon2_at(i + 1)
            || t.parent_ancestors()
                .any(|a| a.kind() == SyntaxKind::MACRO_RULES)
        {
            continue;
        }
        let Some(name) = renames.get(t.text()) else {
            continue;
        };
        let r = t.text_range();
        let mut prev = if i > 0 { toks[i - 1].text() } else { "" };
        // The token before `prev`.
        let mut b = i.checked_sub(2);
        // (`x::it::` in a macro call: the `::` before is two `:`s too.)
        if prev == ":" && i > 1 && colon2_at(i - 2) {
            prev = "::";
            b = i.checked_sub(3);
        }
        let before = b.map(|j| toks[j].text()).unwrap_or("");
        let start = match prev {
            "." | "$" | "'" => continue,
            // `crate::it::join` → `itertools::join`
            "::" if before == "crate"
                && b.is_none_or(|j| {
                    j == 0 || (toks[j - 1].text() != "::" && toks[j - 1].text() != ":")
                }) =>
            {
                toks[b.unwrap_or(i)].text_range().start()
            }
            "::" if b.is_some_and(|j| toks[j].kind() == SyntaxKind::IDENT)
                || matches!(before, ">" | "self" | "super" | "Self" | "crate") =>
            {
                continue;
            }
            _ => r.start(),
        };
        edits.push((start.into(), r.end().into(), name.clone()));
    }
    apply(text, map, &mut edits);
    true
}

/// A renamed import inside a block (`fn f() { use geo::Point as P; .. }`, `use
/// std::collections::HashMap as M;`): each use of the new name in the block, after the `use`, is
/// written as the path it stands for (`geo::Point`), and the `as P` goes. So the name is the
/// block's alone, as in rustc, and may be one an item of the file has too (`struct P`). Not
/// when the block declares something of that name, nor for a bundled crate's names (renamed
/// their own way) or `as _`. Whether anything changed.
pub fn expand_block_renames(text: &mut String, map: &mut OffsetMap) -> bool {
    if !(text.contains("use ") && text.contains(" as ")) {
        return false;
    }
    let file = crate::macros::parse_tree(text);
    let uses: Vec<TextRange> = file
        .syntax()
        .descendants()
        .filter_map(ast::Use::cast)
        .map(|u| u.syntax().text_range())
        .collect();
    let mut edits = Vec::new();
    for u in file.syntax().descendants().filter_map(ast::Use::cast) {
        let Some(block) = u
            .syntax()
            .parent()
            .filter(|p| p.kind() == SyntaxKind::STMT_LIST)
        else {
            continue;
        };
        for tree in u.syntax().descendants().filter_map(ast::UseTree::cast) {
            if tree.use_tree_list().is_some() || tree.star_token().is_some() {
                continue;
            }
            let Some(rename) = tree.rename() else { continue };
            let Some(alias) = rename.name().map(|n| n.text().to_string()) else {
                continue;
            };
            // The path, with the prefixes of the lists around it (`use a::{b::C as D}`).
            let mut path: Vec<String> = Vec::new();
            for t in tree.syntax().ancestors().filter_map(ast::UseTree::cast) {
                if let Some(p) = t.path() {
                    let segs: Vec<String> = p
                        .segments()
                        .map(|s| s.syntax().text().to_string())
                        .collect();
                    path.splice(0..0, segs);
                }
            }
            if path.last().is_some_and(|s| s == "self") {
                path.pop();
            }
            if path.len() < 2
                || path.last() == Some(&alias)
                || crate::typeck::crates::BUNDLED.contains(&path[0].as_str())
                || crate::bundled::renamed_item(&path).is_some()
            {
                continue;
            }
            // (A name the block declares itself shadows it somewhere.)
            if block.descendants().filter_map(ast::Name::cast).any(|n| {
                n.text() == alias.as_str()
                    && n.syntax()
                        .parent()
                        .is_none_or(|p| p.kind() != SyntaxKind::RENAME)
            }) {
                continue;
            }
            let after = u.syntax().text_range().end();
            let end = block.text_range().end();
            let one: std::collections::HashMap<String, String> =
                [(alias.clone(), path.join("::"))].into_iter().collect();
            edits.extend(
                rename_uses_of(&file, &one, &uses)
                    .into_iter()
                    .filter(|e| e.0 >= usize::from(after) && e.1 <= usize::from(end)),
            );
            // (A `use` of one path from another file goes whole: every use of it is written
            // out. A std trait's stays, for its methods.)
            if u.use_tree().is_some_and(|t| t.syntax() == tree.syntax()) && !is_std_crate(&path[0])
            {
                let r = u.syntax().text_range();
                edits.push((r.start().into(), r.end().into(), String::new()));
            } else {
                edits.push(drop_rename(text, &rename));
            }
        }
    }
    if edits.is_empty() {
        return false;
    }
    apply(text, map, &mut edits);
    true
}

/// Whether `text` may name an inline module of a `mod` file (`geo::shapes::Circle`).
pub fn has_inline_module_imports(text: &str) -> bool {
    text.contains("mod ") && text.matches("::").count() >= 2
}

/// The inline modules of `src` that `segs` goes down through (`shapes`, `a::b`), if it names an
/// item inside one: how many segments are modules.
fn inline_module_depth(src: &str, segs: &[String]) -> usize {
    let file = crate::macros::parse_tree(src);
    let mut items: Vec<ast::Item> = file.items().collect();
    let mut depth = 0;
    while depth + 1 < segs.len() {
        let Some(list) = items.iter().find_map(|i| match i {
            ast::Item::Module(m)
                if m.name().is_some_and(|n| n.text() == segs[depth].as_str())
                    && m.visibility().is_some()
                    && !crate::adt::test_only(m.syntax()) =>
            {
                m.item_list()
            }
            _ => None,
        }) else {
            break;
        };
        items = list.items().collect();
        depth += 1;
    }
    depth
}

/// Paths into a `mod` file's inline modules (`use geo::shapes::Circle;`, `geo::shapes::area(..)`,
/// `use stamp::{context::NoContext, ..}`): `modflat` moves those items to the module file's top
/// level as `shapes__Circle`, so the paths are written that way, and a name a `use` brings in is
/// written so where it's used (`Circle` → `shapes__Circle`; an `as` name too). Folder modules
/// (`pointer/invariant.rs`) are real `mod` files and need nothing.
pub fn expand_inline_module_imports(
    text: &mut String,
    map: &mut OffsetMap,
    files: Option<(&str, crate::typeck::Resolver)>,
) -> bool {
    let Some((filename, resolver)) = files else {
        return false;
    };
    let file = crate::macros::parse_tree(text);
    // How many of this file's inline modules are around `n`.
    let inline_levels = |n: &SyntaxNode| {
        n.ancestors()
            .filter_map(ast::Module::cast)
            .filter(|m| m.item_list().is_some())
            .count()
    };
    // Module files' sources, by the path from this file (`geo`, `geo::shapes`).
    let mut srcs: std::collections::HashMap<String, Option<(String, String)>> = Default::default();
    // For `segs` (a path as written, inside `levels` of this file's inline modules): the
    // segments that are inline modules of a `mod` file, as (first index, count), and the mangled
    // name of the item they lead to. Only paths from the crate root: `crate::`, as many `super::`
    // as there are inline modules around, or none at the top (`self::` there too).
    let mut resolve = |segs: &[String], levels: usize| -> Option<(usize, usize, String)> {
        let supers = segs.iter().take_while(|s| *s == "super").count();
        let start = match segs.first().map(String::as_str) {
            Some("crate") => 1,
            Some("super") if supers == levels => supers,
            Some("self") if levels == 0 => 1,
            _ if levels == 0 && supers == 0 => 0,
            _ => return None,
        };
        let mut cur = filename.to_string();
        let mut src: Option<String> = None;
        let mut i = start;
        while i + 1 < segs.len() {
            let key = segs[start..=i].join("::");
            let found = srcs
                .entry(key)
                .or_insert_with(|| {
                    // (The `mod` is declared in `cur`, whose text has its `#[path]`.)
                    let parent_text = src.as_deref().unwrap_or(text);
                    crate::typeck::find_module_in(&cur, parent_text, &segs[i], resolver)
                        .map(|(p, t, _)| (p, t))
                })
                .clone();
            let Some((p, t)) = found else { break };
            cur = p;
            src = Some(t);
            i += 1;
        }
        let src = src?;
        let depth = inline_module_depth(&src, &segs[i..]);
        (depth > 0).then(|| (i, depth, segs[i..=i + depth].join("__")))
    };
    // (The name only: a segment's generic arguments stay.)
    let seg_end = |s: &ast::PathSegment| {
        s.name_ref()
            .map_or(s.syntax().text_range(), |n| n.syntax().text_range())
            .end()
    };
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    // (Where the name is known (None: the whole file), the name, what it's written.)
    let mut renames: Vec<(Option<TextRange>, String, String)> = Vec::new();
    // (Where it's known, the name, the module's path, the inline modules around the `use`.)
    let mut module_names: Vec<(Option<TextRange>, String, Vec<String>, usize)> = Vec::new();
    let mut uses = Vec::new();
    for u in file.syntax().descendants().filter_map(ast::Use::cast) {
        uses.push(u.syntax().text_range());
        let top = u
            .syntax()
            .parent()
            .is_some_and(|p| p.kind() == SyntaxKind::SOURCE_FILE);
        let levels = inline_levels(u.syntax());
        // The `use` is written again, one per leaf (`use geo::shapes::{area, Circle};` is `use
        // geo::shapes__area; use geo::shapes__Circle;`), when a leaf names such an item.
        let leaves = crate::typeck::use_leaves(&u);
        let mut out = Vec::new();
        let mut any = false;
        for (path, rename, star) in &leaves {
            let target = (!star && path.last().is_some_and(|l| l != "self"))
                .then(|| resolve(path, levels))
                .flatten();
            // `use geo::shapes;` (or `as sh`): the inline module itself, whose name stands for
            // its path where the `use` reaches; the `use` goes.
            if !star
                && path.last().is_some_and(|l| l != "self")
                && let Some((i, depth, _)) = resolve(
                    &path.iter().cloned().chain(["_".to_string()]).collect::<Vec<_>>(),
                    levels,
                )
                && i + depth == path.len()
            {
                any = true;
                let name = rename
                    .clone()
                    .unwrap_or_else(|| path.last().cloned().unwrap_or_default());
                if name != "_" {
                    let scope = u.syntax().parent().filter(|_| !top).map(|p| p.text_range());
                    module_names.push((scope, name, path.clone(), levels));
                }
                continue;
            }
            let Some((i, depth, mangled)) = target else {
                let mut p = path.join("::");
                if *star {
                    p.push_str("::*");
                } else if let Some(stem) = p.strip_suffix("::self") {
                    p = stem.to_string();
                }
                if let Some(r) = rename {
                    p = format!("{p} as {r}");
                }
                out.push(p);
                continue;
            };
            any = true;
            let mut written: Vec<String> = path[..i].to_vec();
            written.push(mangled.clone());
            written.extend(path[i + depth + 1..].iter().cloned());
            let name = rename
                .clone()
                .unwrap_or_else(|| path.last().cloned().unwrap_or_default());
            if name == "_" {
                out.push(format!("{} as _", written.join("::")));
                continue;
            }
            out.push(written.join("::"));
            // (The name is the item's where the `use` reaches: the file, or the block or inline
            // module the `use` is in.)
            let scope = u.syntax().parent().filter(|_| !top).map(|p| p.text_range());
            renames.push((scope, name, mangled));
        }
        if !any {
            continue;
        }
        let vis = u
            .visibility()
            .map(|v| format!("{} ", v.syntax().text()))
            .unwrap_or_default();
        let start = u
            .visibility()
            .map(|v| v.syntax().text_range().start())
            .or_else(|| u.use_token().map(|t| t.text_range().start()));
        let Some(start) = start else { continue };
        let all: Vec<String> = out.iter().map(|p| format!("{vis}use {p};")).collect();
        edits.push((
            start.into(),
            u.syntax().text_range().end().into(),
            all.join(" "),
        ));
    }
    // `shapes::Circle` after `use geo::shapes;`: `geo::shapes__Circle`.
    for p in file.syntax().descendants().filter_map(ast::Path::cast) {
        if module_names.is_empty() {
            break;
        }
        if p.syntax()
            .parent()
            .is_some_and(|q| q.kind() == SyntaxKind::PATH)
            || p.syntax().ancestors().any(|a| a.kind() == SyntaxKind::USE)
        {
            continue;
        }
        let segs: Vec<ast::PathSegment> = p.segments().collect();
        let names: Vec<String> = segs
            .iter()
            .map(|s| s.name_ref().map_or(String::new(), |n| n.text().to_string()))
            .collect();
        if names.len() < 2 || names.iter().any(String::is_empty) {
            continue;
        }
        let at = p.syntax().text_range();
        // (The innermost scope's, for a name a block's `use` shadows.)
        let Some((_, _, module, levels)) = module_names
            .iter()
            .filter(|(scope, n, _, _)| *n == names[0] && scope.is_none_or(|s| s.contains_range(at)))
            .min_by_key(|(scope, ..)| scope.map_or(usize::MAX, |s| usize::from(s.len())))
        else {
            continue;
        };
        let full: Vec<String> = module.iter().chain(&names[1..]).cloned().collect();
        let Some((i, depth, mangled)) = resolve(&full, *levels) else {
            continue;
        };
        // (`full[i + depth]` is the item; in the path as written, segment `i + depth - k`.)
        let Some(last) = (i + depth + 1).checked_sub(module.len()).and_then(|j| segs.get(j)) else {
            continue;
        };
        let mut written = full[..i].join("::");
        if !written.is_empty() {
            written.push_str("::");
        }
        written.push_str(&mangled);
        edits.push((
            segs[0].syntax().text_range().start().into(),
            seg_end(last).into(),
            written,
        ));
    }
    // Paths elsewhere: `geo::shapes::area(..)`, `stamp::context::NoContext`.
    for p in file.syntax().descendants().filter_map(ast::Path::cast) {
        if p.syntax()
            .parent()
            .is_some_and(|q| q.kind() == SyntaxKind::PATH)
            || p.syntax().ancestors().any(|a| a.kind() == SyntaxKind::USE)
        {
            continue;
        }
        let segs: Vec<ast::PathSegment> = p.segments().collect();
        let names: Vec<String> = segs
            .iter()
            .map(|s| s.name_ref().map_or(String::new(), |n| n.text().to_string()))
            .collect();
        if names.len() < 3 || names.iter().any(String::is_empty) {
            continue;
        }
        let Some((i, depth, mangled)) = resolve(&names, inline_levels(p.syntax())) else {
            continue;
        };
        let (a, b) = (
            segs[i].syntax().text_range().start(),
            seg_end(&segs[i + depth]),
        );
        edits.push((a.into(), b.into(), mangled));
    }
    // And inside macro arguments (`println!("{}", geo::shapes::area(&c))`), which are tokens.
    for tt in file
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|m| m.token_tree())
    {
        // (Nested macro calls' trees are inside this one's; their tokens are seen once.)
        if tt
            .syntax()
            .ancestors()
            .skip(1)
            .any(|a| a.kind() == SyntaxKind::TOKEN_TREE)
        {
            continue;
        }
        let toks: Vec<ra_ap_syntax::SyntaxToken> = tt
            .syntax()
            .descendants_with_tokens()
            .filter_map(|e| e.into_token())
            .filter(|t| !t.kind().is_trivia())
            .collect();
        let mut k = 0;
        while k < toks.len() {
            let starts = toks[k].kind() == SyntaxKind::IDENT
                && (k == 0 || !matches!(toks[k - 1].text(), ":" | "::" | "." | "$"));
            if !starts {
                k += 1;
                continue;
            }
            // `a::b::c` as tokens: ident (`::` ident)*, the `::` one token or two.
            let sep = |j: usize| -> Option<usize> {
                match toks.get(j).map(|t| t.text()) {
                    Some("::") => Some(j + 1),
                    Some(":") if toks.get(j + 1).is_some_and(|t| t.text() == ":") => Some(j + 2),
                    _ => None,
                }
            };
            let mut run = vec![k];
            while let Some(&last) = run.last()
                && let Some(next) = sep(last + 1)
                && toks
                    .get(next)
                    .is_some_and(|t| t.kind() == SyntaxKind::IDENT)
            {
                run.push(next);
            }
            let names: Vec<String> = run.iter().map(|&j| toks[j].text().to_string()).collect();
            // (`b::X(1)` after `use geo::a::b;`, as for the paths above.)
            let at = toks[k].text_range();
            if names.len() >= 2
                && let Some((_, _, module, levels)) = module_names
                    .iter()
                    .filter(|(scope, n, _, _)| *n == names[0] && scope.is_none_or(|s| s.contains_range(at)))
                    .min_by_key(|(scope, ..)| scope.map_or(usize::MAX, |s| usize::from(s.len())))
                && let full = module.iter().chain(&names[1..]).cloned().collect::<Vec<_>>()
                && let Some((i, depth, mangled)) = resolve(&full, *levels)
                && let Some(&last) = (i + depth + 1).checked_sub(module.len()).and_then(|j| run.get(j))
            {
                let mut written = full[..i].join("::");
                if !written.is_empty() {
                    written.push_str("::");
                }
                written.push_str(&mangled);
                edits.push((at.start().into(), toks[last].text_range().end().into(), written));
            } else if names.len() >= 3
                && let Some((i, depth, mangled)) = resolve(&names, inline_levels(tt.syntax()))
            {
                let (a, b) = (
                    toks[run[i]].text_range().start(),
                    toks[run[i + depth]].text_range().end(),
                );
                edits.push((a.into(), b.into(), mangled));
            }
            k = run.last().map_or(k, |&j| j) + 1;
        }
    }
    if edits.is_empty() {
        return false;
    }
    // (A name that's also declared here would be a conflict rustc reports.)
    for (scope, name, mangled) in renames {
        let one = std::collections::HashMap::from([(name, mangled)]);
        edits.extend(
            rename_uses_of(&file, &one, &uses)
                .into_iter()
                .filter(|e| scope.is_none_or(|s| s.contains(TextSize::from(e.0 as u32)))),
        );
    }
    apply(text, map, &mut edits);
    true
}

/// Whether `text` may rename an imported item (`use geo::Point as P;`), or import one that a
/// `mod` file renamed.
pub fn has_import_renames(text: &str) -> bool {
    text.contains("use ") && (text.contains(" as ") || text.contains("mod "))
}

/// `use geo::Point as P;` / `use serde_json::Value as Json;` at the top of the file, for a type,
/// trait or constant (both names capitalized) of a `mod` file or a crate: the rename goes and
/// each use of `P` is written `Point`. Not when that would be ambiguous: the file declares or
/// imports another `Point`, or renames two different `Point`s (types share one namespace here, so
/// those stay an error). Std's are `expand_use_renames`'s, inline modules' `modflat`'s.
///
/// With the file's name and a resolver, a `use geo::AreaError;` whose `mod` file renames it
/// (`pub use area::Error as AreaError;`) is `use geo::Error;` the same way: the module exports
/// the type by its own name.
pub fn expand_import_renames(
    text: &mut String,
    map: &mut OffsetMap,
    files: Option<(&str, crate::typeck::Resolver)>,
) -> bool {
    let file = crate::macros::parse_tree(text);
    // `geo::AreaError` → `Error`, from `mod` files' `pub use`s.
    let reexported = |path: &[String]| -> Option<String> {
        let (filename, resolver) = files?;
        let rel: Vec<&String> = path
            .iter()
            .skip_while(|s| matches!(s.as_str(), "crate" | "self"))
            .collect();
        let (name, mods) = rel.split_last()?;
        if mods.is_empty() {
            return None;
        }
        let mut cur = filename.to_string();
        let mut src: Option<String> = None;
        for m in mods {
            let parent_text = src.as_deref().unwrap_or(text);
            let (p, t, _) = crate::typeck::find_module_in(&cur, parent_text, m, resolver)?;
            cur = p;
            src = Some(t);
        }
        crate::typeck::pub_use_renames(&src?).remove(name.as_str())
    };
    // `use geo::*;`: the renames of the `mod` file `geo`'s `pub use`s, (alias, real name).
    let glob_renames = |path: &[String]| -> Vec<(String, String)> {
        let Some((filename, resolver)) = files else {
            return Vec::new();
        };
        let mut cur = filename.to_string();
        let mut src: Option<String> = None;
        for m in path.iter().skip_while(|s| matches!(s.as_str(), "crate" | "self")) {
            let parent_text = src.as_deref().unwrap_or(text);
            let Some((p, t, _)) = crate::typeck::find_module_in(&cur, parent_text, m, resolver)
            else {
                return Vec::new();
            };
            cur = p;
            src = Some(t);
        }
        src.map(|s| crate::typeck::pub_use_renames(&s).into_iter().collect())
            .unwrap_or_default()
    };
    let capital = crate::typeck::capitalized;
    // alias → (original name, its path); the original name → its paths.
    let mut renames: std::collections::HashMap<String, (String, String)> = Default::default();
    let mut paths: std::collections::HashMap<String, std::collections::HashSet<String>> =
        Default::default();
    let mut drops: Vec<(ast::Rename, String)> = Vec::new();
    // `use geo::AreaError;` leaves whose last segment is written `Error`.
    let mut renamed_leaves: Vec<(ast::NameRef, String)> = Vec::new();
    let mut uses = Vec::new();
    for u in file.syntax().descendants().filter_map(ast::Use::cast) {
        uses.push(u.syntax().text_range());
        let top = u
            .syntax()
            .parent()
            .is_some_and(|p| p.kind() == SyntaxKind::SOURCE_FILE);
        let mut trees: Vec<ast::UseTree> = u
            .syntax()
            .descendants()
            .filter_map(ast::UseTree::cast)
            .filter(|t| t.use_tree_list().is_none())
            .collect();
        for (path, rename, star) in crate::typeck::use_leaves(&u) {
            let tree = (!trees.is_empty()).then(|| trees.remove(0));
            if star && top && !path.is_empty() && !is_std_crate(&path[0]) {
                // (The module exports the type by its own name, which the glob brings in.)
                let module = path
                    .iter()
                    .map(String::as_str)
                    .skip_while(|s| matches!(*s, "crate" | "self"))
                    .collect::<Vec<_>>()
                    .join("::");
                for (alias, real) in glob_renames(&path) {
                    let real_path = format!("{module}::{real}");
                    paths.entry(real.clone()).or_default().insert(real_path.clone());
                    renames.entry(alias).or_insert((real, real_path));
                }
            }
            if star || path.is_empty() {
                continue;
            }
            let orig = path.last().cloned().unwrap_or_default();
            let full = path
                .iter()
                .map(String::as_str)
                .skip_while(|s| matches!(*s, "crate" | "self"))
                .collect::<Vec<_>>()
                .join("::");
            // (A renamed import doesn't bring in its original name, but one that this pass
            // writes back does.)
            let Some(alias) = rename else {
                if top
                    && capital(&orig)
                    && let Some(real) = reexported(&path)
                    && let Some(seg) = tree
                        .as_ref()
                        .and_then(|t| t.path())
                        .and_then(|p| p.segment())
                        .and_then(|s| s.name_ref())
                {
                    let mut real_path = full
                        .rsplit_once("::")
                        .map_or(String::new(), |p| p.0.to_string());
                    real_path.push_str("::");
                    real_path.push_str(&real);
                    paths
                        .entry(real.clone())
                        .or_default()
                        .insert(real_path.clone());
                    renamed_leaves.push((seg, orig.clone()));
                    renames.insert(orig, (real, real_path));
                    continue;
                }
                paths.entry(orig).or_default().insert(full);
                continue;
            };
            if !top
                || alias == orig
                || path.len() < 2
                || is_std_crate(&path[0])
                || !capital(&alias)
                || !capital(&orig)
            {
                continue;
            }
            paths.entry(orig.clone()).or_default().insert(full.clone());
            if let Some(prev) = renames.get(&alias)
                && prev.1 != full
            {
                renames.insert(alias.clone(), (String::new(), String::new()));
                continue;
            }
            renames.insert(alias.clone(), (orig, full.clone()));
            if let Some(r) = tree.and_then(|t| t.rename()) {
                drops.push((r, alias));
            }
        }
    }
    // Names the file declares (not the `as` names).
    let mut declared = std::collections::HashSet::new();
    for n in file.syntax().descendants().filter_map(ast::Name::cast) {
        if n.syntax()
            .parent()
            .is_none_or(|p| p.kind() != SyntaxKind::RENAME)
        {
            declared.insert(n.text().to_string());
        }
    }
    renames.retain(|alias, (orig, _)| {
        !orig.is_empty()
            && !declared.contains(alias.as_str())
            && !declared.contains(orig.as_str())
            && paths.get(orig.as_str()).is_none_or(|p| p.len() == 1)
    });
    if renames.is_empty() {
        return false;
    }
    let names: std::collections::HashMap<String, String> = renames
        .iter()
        .map(|(a, (o, _))| (a.clone(), o.clone()))
        .collect();
    let mut edits = rename_uses_of(&file, &names, &uses);
    for (r, alias) in drops {
        if names.contains_key(&alias) {
            edits.push(drop_rename(text, &r));
        }
    }
    for (seg, alias) in renamed_leaves {
        if let Some(real) = names.get(&alias) {
            let r = seg.syntax().text_range();
            edits.push((r.start().into(), r.end().into(), real.clone()));
        }
    }
    apply(text, map, &mut edits);
    true
}

/// A `mod` file's public generic aliases (`pub type Grid<T> = Vec<Vec<T>>;`), used from the file
/// that loads it: `use geo::Grid;` (or `use geo::*`) and `geo::Grid<u8>`. The module's alias
/// items are copied into this file as `type Grid__geo<T> = ..;` (their bodies' paths to the
/// module's own types written `geo::Point`), each imported name as an alias of that, and the
/// qualified paths written `Grid__geo<u8>`, for `expand` to expand like the file's own. (Plain
/// aliases are exported as types; the `use` stays, and resolves to the module's export.)
pub fn expand_module_aliases(
    text: &mut String,
    map: &mut OffsetMap,
    files: Option<(&str, crate::typeck::Resolver)>,
) -> bool {
    let Some((filename, resolver)) = files else {
        return false;
    };
    if !text.contains("mod ") {
        return false;
    }
    let file = crate::macros::parse_tree(text);
    // module -> [(alias name, generic params text, parameter names, body with paths qualified)]
    type Found = Vec<(String, String, Vec<String>, String)>;
    let mut found: Vec<(String, Found)> = Vec::new();
    for item in file.items() {
        let ast::Item::Module(m) = item else { continue };
        if m.item_list().is_some() || crate::adt::test_only(m.syntax()) {
            continue;
        }
        let Some(mname) = m.name() else { continue };
        let mname = mname.text().to_string();
        let Some((_, src, _)) = crate::typeck::find_module_in(filename, text, &mname, resolver)
        else {
            continue;
        };
        if !src.contains("type ") {
            continue;
        }
        let msrc = crate::macros::parse_tree(&src);
        let generic: Vec<ast::TypeAlias> = msrc
            .items()
            .filter(|i| !crate::adt::test_only(i.syntax()))
            .filter_map(|i| match i {
                ast::Item::TypeAlias(t)
                    if t.visibility().is_some() && t.generic_param_list().is_some() =>
                {
                    Some(t)
                }
                _ => None,
            })
            .collect();
        if generic.is_empty() {
            continue;
        }
        let generic_names: Vec<String> = generic
            .iter()
            .filter_map(|t| t.name().map(|n| n.text().to_string()))
            .collect();
        let items = crate::modclash::local_type_names(&msrc);
        let mut out = Vec::new();
        for t in &generic {
            let (Some(name), Some(body), Some(gpl)) = (t.name(), t.ty(), t.generic_param_list())
            else {
                continue;
            };
            let params: Vec<String> = gpl
                .type_or_const_params()
                .filter_map(|p| match p {
                    ast::TypeOrConstParam::Type(tp) => tp.name().map(|n| n.text().to_string()),
                    ast::TypeOrConstParam::Const(cp) => cp.name().map(|n| n.text().to_string()),
                })
                .collect();
            let mut qualified = String::new();
            for tok in body
                .syntax()
                .descendants_with_tokens()
                .filter_map(|e| e.into_token())
            {
                let first_seg = tok.kind() == SyntaxKind::IDENT
                    && tok
                        .parent()
                        .filter(|p| p.kind() == SyntaxKind::NAME_REF)
                        .and_then(|p| p.parent())
                        .and_then(ast::PathSegment::cast)
                        .and_then(|s| s.syntax().parent())
                        .and_then(ast::Path::cast)
                        .is_some_and(|p| p.qualifier().is_none());
                let x = tok.text();
                if first_seg && !params.iter().any(|p| p == x) && items.contains(x) {
                    if generic_names.iter().any(|g| g == x) {
                        qualified.push_str(&format!("{x}__{mname}"));
                    } else {
                        qualified.push_str(&format!("{mname}::{x}"));
                    }
                } else {
                    qualified.push_str(x);
                }
            }
            out.push((name.text().to_string(), gpl.syntax().text().to_string(), params, qualified));
        }
        found.push((mname, out));
    }
    if found.is_empty() {
        return false;
    }
    let lookup = |m: &str, n: &str| {
        found
            .iter()
            .find(|(fm, _)| fm == m)
            .and_then(|(_, a)| a.iter().find(|x| x.0 == n))
    };
    let local = crate::modclash::local_type_names(&file);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    // Imported names (local name, module, alias): `use geo::Grid;`, `use crate::geo::{Grid,
    // sum};`, `use geo::*;`.
    let mut imported: Vec<(String, String, String)> = Vec::new();
    for u in file.items().filter_map(|i| match i {
        ast::Item::Use(u) => Some(u),
        _ => None,
    }) {
        let Some(tree) = u.use_tree() else { continue };
        let mut stack = vec![(tree, Vec::<String>::new())];
        while let Some((t, prefix)) = stack.pop() {
            let mut path = prefix.clone();
            if let Some(p) = t.path() {
                path.extend(p.segments().filter_map(|s| s.name_ref()).map(|n| n.text().to_string()));
            }
            if let Some(list) = t.use_tree_list() {
                stack.extend(list.use_trees().map(|c| (c, path.clone())));
                continue;
            }
            let rel: Vec<&str> = path
                .iter()
                .map(String::as_str)
                .skip_while(|s| matches!(*s, "crate" | "self"))
                .collect();
            if t.star_token().is_some() {
                if let [m] = rel.as_slice()
                    && let Some((_, aliases)) = found.iter().find(|(fm, _)| fm == m)
                {
                    for a in aliases {
                        if !local.contains(&a.0) {
                            imported.push((a.0.clone(), m.to_string(), a.0.clone()));
                        }
                    }
                }
            } else if let [m, n] = rel.as_slice()
                && lookup(m, n).is_some()
            {
                let as_name = t
                    .rename()
                    .and_then(|r| r.name())
                    .map_or(n.to_string(), |x| x.text().to_string());
                imported.push((as_name, m.to_string(), n.to_string()));
            }
        }
    }
    // Qualified paths: `geo::Grid<u8>`, `crate::geo::Grid::<u8>::new()`.
    for p in file.syntax().descendants().filter_map(ast::Path::cast) {
        if p.syntax().ancestors().any(|a| ast::Use::can_cast(a.kind())) {
            continue;
        }
        let (Some(q), Some(seg)) = (p.qualifier(), p.segment()) else {
            continue;
        };
        let Some(nr) = seg.name_ref() else { continue };
        let Some(m) = crate::modclash::module_of_path(&q) else {
            continue;
        };
        if lookup(&m, &nr.text()).is_none() {
            continue;
        }
        let start = usize::from(q.syntax().text_range().start());
        let end = usize::from(nr.syntax().text_range().end());
        edits.push((start, end, format!("{}__{m}", nr.text())));
    }
    let mut added = String::new();
    for (m, aliases) in &found {
        for (n, gpl, _, body) in aliases {
            added.push_str(&format!("\ntype {n}__{m}{gpl} = {body};"));
        }
    }
    for (local_name, m, n) in &imported {
        if let Some((_, gpl, params, _)) = lookup(m, n) {
            added.push_str(&format!("\ntype {local_name}{gpl} = {n}__{m}<{}>;", params.join(", ")));
        }
    }
    added.push('\n');
    edits.push((text.len(), text.len(), added));
    apply(text, map, &mut edits);
    true
}
