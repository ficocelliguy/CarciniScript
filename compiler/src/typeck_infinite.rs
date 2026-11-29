//! Types that contain themselves without indirection (`struct N { next: Option<N> }`) have
//! infinite size: rustc's E0072. JS objects would take them, so they're rejected here for rustc's
//! sake. A child module of `typeck`.

use std::collections::{HashMap, HashSet};

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericArgs, HasName},
};

use super::{Checker, RawDiag};

/// Wrappers that hold their argument in place: a type inside one is still inside the outer type.
const IN_PLACE: &[&str] = &[
    "Option", "Result", "Cell", "RefCell", "UnsafeCell", "Mutex", "RwLock", "ManuallyDrop",
    "MaybeUninit", "Wrapping", "Reverse", "OnceCell",
];

/// The file's structs and enums held in place by type `t`, with where each is named.
fn in_place(t: &ast::Type, adts: &HashSet<String>, out: &mut Vec<(String, (usize, usize))>) {
    match t {
        ast::Type::PathType(p) => {
            let Some(path) = p.path() else { return };
            let Some(seg) = path.segment() else { return };
            let Some(name) = seg.name_ref().map(|n| n.text().to_string()) else { return };
            // (`crate::N` / `self::N` are the file's `N`; `std::..::Option` is std's.)
            let qualifier = path.qualifier().map(|q| q.syntax().text().to_string());
            let local = qualifier.as_deref().is_none_or(|q| q == "crate" || q == "self");
            if local && adts.contains(&name) {
                let r = p.syntax().text_range();
                out.push((name, (r.start().into(), r.end().into())));
            } else if IN_PLACE.contains(&name.as_str()) {
                for g in seg.generic_arg_list().into_iter().flat_map(|l| l.generic_args()) {
                    if let ast::GenericArg::TypeArg(ta) = g
                        && let Some(inner) = ta.ty()
                    {
                        in_place(&inner, adts, out);
                    }
                }
            }
        }
        ast::Type::TupleType(tt) => {
            for f in tt.fields() {
                in_place(&f, adts, out);
            }
        }
        ast::Type::ArrayType(a) => {
            if let Some(inner) = a.ty() {
                in_place(&inner, adts, out);
            }
        }
        ast::Type::ParenType(p) => {
            if let Some(inner) = p.ty() {
                in_place(&inner, adts, out);
            }
        }
        _ => {}
    }
}

fn field_types(fl: Option<ast::FieldList>) -> Vec<ast::Type> {
    match fl {
        Some(ast::FieldList::RecordFieldList(l)) => l.fields().filter_map(|f| f.ty()).collect(),
        Some(ast::FieldList::TupleFieldList(l)) => l.fields().filter_map(|f| f.ty()).collect(),
        None => Vec::new(),
    }
}

/// "`A`", "`A` and `B`", "`A`, `B`, and `C`".
fn names(ns: &[String]) -> String {
    let t: Vec<String> = ns.iter().map(|n| format!("`{n}`")).collect();
    match t.len() {
        1 => t[0].clone(),
        2 => format!("{} and {}", t[0], t[1]),
        n => format!("{}, and {}", t[..n - 1].join(", "), t[n - 1]),
    }
}

impl Checker<'_> {
    /// rustc's E0072 for each cycle of structs and enums holding each other in place.
    pub(super) fn check_infinite_types(&mut self, file: &ast::SourceFile) {
        // (name, header range `struct N`, field types)
        let mut decls: Vec<(String, (usize, usize), Vec<ast::Type>)> = Vec::new();
        for item in crate::adt::all_items(file) {
            let (name, kw, tys) = match &item {
                ast::Item::Struct(s) => (s.name(), s.struct_token(), field_types(s.field_list())),
                ast::Item::Enum(e) => (
                    e.name(),
                    e.enum_token(),
                    e.variant_list()
                        .into_iter()
                        .flat_map(|l| l.variants())
                        .flat_map(|v| field_types(v.field_list()))
                        .collect(),
                ),
                _ => continue,
            };
            let (Some(name), Some(kw)) = (name, kw) else { continue };
            let header = (kw.text_range().start().into(), name.syntax().text_range().end().into());
            decls.push((name.text().to_string(), header, tys));
        }
        if decls.is_empty() {
            return;
        }
        let adts: HashSet<String> = decls.iter().map(|d| d.0.clone()).collect();
        // (A name declared twice, `#[cfg]` twins, is left alone.)
        if adts.len() != decls.len() {
            return;
        }
        let mut edges: HashMap<String, Vec<(String, (usize, usize))>> = HashMap::new();
        let mut headers: HashMap<String, (usize, usize)> = HashMap::new();
        for (name, header, tys) in &decls {
            let mut out = Vec::new();
            for t in tys {
                in_place(t, &adts, &mut out);
            }
            edges.insert(name.clone(), out);
            headers.insert(name.clone(), *header);
        }
        // Each type on a cycle, with the cycle found from it (depth-first, in source order).
        let mut reported: HashSet<Vec<String>> = HashSet::new();
        for (start, _, _) in &decls {
            let Some(cycle) = find_cycle(start, &edges) else { continue };
            let mut key: Vec<String> = cycle.iter().map(|c| c.0.clone()).collect();
            key.sort();
            if !reported.insert(key) {
                continue;
            }
            // In source order: each type's header and the field naming the next one.
            let mut members = cycle;
            members.sort_by_key(|m| headers[&m.0].0);
            let ns: Vec<String> = members.iter().map(|m| m.0.clone()).collect();
            let what = if ns.len() == 1 { "type" } else { "types" };
            let (s, e) = headers[&members[0].0];
            let mut spans = Vec::new();
            for (i, (n, use_at)) in members.iter().enumerate() {
                if i > 0 {
                    let h = headers[n];
                    spans.push((h.0, h.1, String::new()));
                }
                spans.push((use_at.0, use_at.1, "recursive without indirection".to_string()));
            }
            self.diags.push(RawDiag {
                start: s,
                end: e,
                message: format!("recursive {what} {} {} infinite size", names(&ns), if ns.len() == 1 { "has" } else { "have" }),
                severity: "error",
                help: None,
                spans,
            });
        }
    }
}

/// A cycle through `start`, if any: each member with where it names the next.
fn find_cycle(
    start: &str,
    edges: &HashMap<String, Vec<(String, (usize, usize))>>,
) -> Option<Vec<(String, (usize, usize))>> {
    fn go(
        cur: &str,
        start: &str,
        edges: &HashMap<String, Vec<(String, (usize, usize))>>,
        path: &mut Vec<(String, (usize, usize))>,
        seen: &mut HashSet<String>,
    ) -> bool {
        for (next, at) in edges.get(cur).into_iter().flatten() {
            path.push((cur.to_string(), *at));
            if next == start {
                return true;
            }
            if seen.insert(next.clone()) && go(next, start, edges, path, seen) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    let mut seen = HashSet::new();
    go(start, start, edges, &mut path, &mut seen).then_some(path)
}
