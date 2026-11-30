//! serde's attributes for `JSON::stringify` / `JSON::parse`: `#[serde(rename = "..")]`,
//! `#[serde(rename_all = "camelCase")]`, `#[serde(skip)]`, `#[serde(default)]`, `#[serde(flatten)]`,
//! `#[serde(tag = "..")]` / `content` / `untagged`, `skip_serializing_if`, `alias`, `deny_unknown_fields`, `transparent` and `from` / `try_from` / `into` on the structs and enums of a file. (`#[derive(Serialize, Deserialize)]` itself is accepted and not needed:
//! JSON goes by the static type.)

use std::collections::HashMap;

use ra_ap_syntax::{
    AstNode, SyntaxKind,
    ast::{self, HasAttrs, HasName},
};

/// A field's attributes.
#[derive(Default, Clone, Debug)]
pub struct FieldAttrs {
    pub rename: Option<String>,
    pub skip_serializing: bool,
    pub skip_deserializing: bool,
    pub default: bool,
    /// `#[serde(flatten)]`: the field's own keys are written into (and read from) the
    /// struct's object.
    pub flatten: bool,
    /// `#[serde(with = "..")]`, `serialize_with` / `deserialize_with`: a custom conversion
    /// (not supported, reported by the type checker).
    pub with: Option<String>,
    /// `#[serde(skip_serializing_if = "path")]`: the function deciding to leave the field out.
    pub skip_if: Option<String>,
    /// `#[serde(alias = "..")]`: other keys the field is read from.
    pub aliases: Vec<String>,
}

/// A struct's or enum's attributes, and its fields' and variants'.
#[derive(Default, Clone, Debug)]
pub struct SerdeInfo {
    pub rename_all: Option<String>,
    /// By variant name (`""` for a struct's own fields), then field name.
    pub fields: HashMap<(String, String), FieldAttrs>,
    /// A variant's `rename`, and its own `rename_all` (for a struct variant's fields).
    pub variants: HashMap<String, (Option<String>, Option<String>)>,
    /// `#[serde(untagged)]` on an enum: a variant is written as its content alone and read as
    /// the first variant whose content matches.
    pub untagged: bool,
    /// `#[serde(tag = "type")]`: an internally tagged enum (the variant name as a field next to
    /// its content's), or a struct written with its name as that field.
    pub tag: Option<String>,
    /// `#[serde(content = "c")]` with `tag`: adjacently tagged (the content under its own key).
    pub content: Option<String>,
    /// `#[serde(deny_unknown_fields)]`: a key no field takes is an error when reading.
    pub deny_unknown: bool,
    /// `#[serde(transparent)]` on a struct: written and read as its one (unskipped) field.
    pub transparent: bool,
    /// `#[serde(from = "T")]` / `try_from` / `into`: read as a `T` and converted with the file's
    /// `From` / `TryFrom` impl, or converted into a `T` and written as one.
    pub from: Option<String>,
    pub try_from: Option<String>,
    pub into: Option<String>,
}

/// What the type checker resolved `from` / `try_from` / `into` to: the type written, and the
/// conversion (`Y.from$0(x)` and the like).
#[derive(Default, Clone, Debug)]
pub struct SerdeConvs {
    pub from: Option<(crate::ty::Ty, crate::adt::Conv)>,
    pub try_from: Option<(crate::ty::Ty, crate::adt::Conv)>,
    pub into: Option<(crate::ty::Ty, crate::adt::Conv)>,
}

/// `key = "value"` and bare `key` items of the `#[serde(..)]` attributes.
fn serde_items(item: &impl HasAttrs) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    for a in item.attrs() {
        if a.path().is_none_or(|p| p.syntax().text() != "serde") {
            continue;
        }
        let Some(tt) = a.syntax().descendants().find_map(ast::TokenTree::cast) else {
            continue;
        };
        let toks: Vec<_> = tt
            .syntax()
            .children_with_tokens()
            .filter_map(|e| e.into_token())
            .filter(|t| !t.kind().is_trivia())
            .collect();
        let mut i = 1;
        while i + 1 < toks.len() {
            if toks[i].kind() == SyntaxKind::IDENT {
                let key = toks[i].text().to_string();
                if toks[i + 1].kind() == SyntaxKind::EQ
                    && let Some(v) = toks.get(i + 2)
                {
                    let value = v.text().trim_matches('"').to_string();
                    out.push((key, Some(value)));
                    i += 3;
                    continue;
                }
                out.push((key, None));
            }
            i += 1;
        }
    }
    out
}

fn field_attrs(f: &impl HasAttrs) -> Option<FieldAttrs> {
    let items = serde_items(f);
    if items.is_empty() {
        return None;
    }
    let mut out = FieldAttrs::default();
    for (k, v) in items {
        match (k.as_str(), v) {
            ("rename", Some(v)) => out.rename = Some(v),
            ("skip", None) => {
                out.skip_serializing = true;
                out.skip_deserializing = true;
            }
            ("skip_serializing", None) => out.skip_serializing = true,
            ("skip_deserializing", None) => out.skip_deserializing = true,
            ("default", _) => out.default = true,
            ("flatten", None) => out.flatten = true,
            ("skip_serializing_if", Some(v)) => out.skip_if = Some(v),
            ("alias", Some(v)) => out.aliases.push(v),
            (k @ ("with" | "serialize_with" | "deserialize_with"), _) => out.with = Some(k.into()),
            _ => {}
        }
    }
    Some(out)
}

fn record_fields(info: &mut SerdeInfo, variant: &str, list: Option<ast::FieldList>) {
    match list {
        Some(ast::FieldList::RecordFieldList(l)) => {
            for f in l.fields() {
                if let (Some(n), Some(a)) = (f.name(), field_attrs(&f)) {
                    info.fields
                        .insert((variant.to_string(), n.text().to_string()), a);
                }
            }
        }
        Some(ast::FieldList::TupleFieldList(l)) => {
            for (i, f) in l.fields().enumerate() {
                if let Some(a) = field_attrs(&f) {
                    info.fields.insert((variant.to_string(), i.to_string()), a);
                }
            }
        }
        None => {}
    }
}

/// The serde attributes of the file's structs and enums, by name.
pub fn collect(src: &str) -> HashMap<String, SerdeInfo> {
    let mut out = HashMap::new();
    if !src.contains("serde") {
        return out;
    }
    let file = crate::macros::parse_tree(src);
    for item in file.syntax().descendants().filter_map(ast::Item::cast) {
        if let Some((name, info)) = info_of(&item) {
            out.insert(name, info);
        }
    }
    out
}

/// The serde attributes of one struct or enum, with its name.
pub fn info_of(item: &ast::Item) -> Option<(String, SerdeInfo)> {
    let mut info = SerdeInfo::default();
    let name = match item {
        ast::Item::Struct(s) => {
            record_fields(&mut info, "", s.field_list());
            s.name()
        }
        ast::Item::Enum(e) => {
            for v in e.variant_list().into_iter().flat_map(|l| l.variants()) {
                let Some(vn) = v.name() else { continue };
                let vn = vn.text().to_string();
                let mut rename = None;
                let mut rename_all = None;
                for (k, val) in serde_items(&v) {
                    match (k.as_str(), val) {
                        ("rename", Some(x)) => rename = Some(x),
                        ("rename_all", Some(x)) => rename_all = Some(x),
                        _ => {}
                    }
                }
                info.variants.insert(vn.clone(), (rename, rename_all));
                record_fields(&mut info, &vn, v.field_list());
            }
            e.name()
        }
        _ => return None,
    };
    let name = name?;
    let holder = ast::AnyHasAttrs::cast(item.syntax().clone());
    if let Some(h) = holder {
        for (k, v) in serde_items(&h) {
            if k == "rename_all"
                && let Some(v) = v
            {
                info.rename_all = Some(v);
            } else if k == "untagged" && v.is_none() {
                info.untagged = true;
            } else if k == "tag" && v.is_some() {
                info.tag = v;
            } else if k == "content" && v.is_some() {
                info.content = v;
            } else if k == "deny_unknown_fields" && v.is_none() {
                info.deny_unknown = true;
            } else if k == "transparent" && v.is_none() {
                info.transparent = true;
            } else if k == "from" && v.is_some() {
                info.from = v;
            } else if k == "try_from" && v.is_some() {
                info.try_from = v;
            } else if k == "into" && v.is_some() {
                info.into = v;
            }
        }
    }
    Some((name.text().to_string(), info))
}

/// serde's `rename_all` on a field name (snake_case in Rust).
pub fn rename_field(name: &str, rule: Option<&str>) -> String {
    let pascal = || {
        name.split('_')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                    None => String::new(),
                }
            })
            .collect::<String>()
    };
    match rule {
        Some("UPPERCASE") | Some("SCREAMING_SNAKE_CASE") => name.to_ascii_uppercase(),
        Some("PascalCase") => pascal(),
        Some("camelCase") => {
            let p = pascal();
            let mut c = p.chars();
            match c.next() {
                Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
                None => p,
            }
        }
        Some("kebab-case") => name.replace('_', "-"),
        Some("SCREAMING-KEBAB-CASE") => name.to_ascii_uppercase().replace('_', "-"),
        _ => name.to_string(),
    }
}

/// serde's `rename_all` on a variant name (PascalCase in Rust).
pub fn rename_variant(name: &str, rule: Option<&str>) -> String {
    let snake = || {
        let mut out = String::new();
        for (i, c) in name.chars().enumerate() {
            if c.is_uppercase() && i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        }
        out
    };
    match rule {
        Some("lowercase") => name.to_ascii_lowercase(),
        Some("UPPERCASE") => name.to_ascii_uppercase(),
        Some("camelCase") => {
            let mut c = name.chars();
            match c.next() {
                Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        }
        Some("snake_case") => snake(),
        Some("SCREAMING_SNAKE_CASE") => snake().to_ascii_uppercase(),
        Some("kebab-case") => snake().replace('_', "-"),
        Some("SCREAMING-KEBAB-CASE") => snake().to_ascii_uppercase().replace('_', "-"),
        _ => name.to_string(),
    }
}

/// What a `#[serde(skip_serializing_if = "path")]` calls.
#[derive(Debug, PartialEq)]
pub enum SkipIf {
    /// `Option::is_none` / `Option::is_some`.
    IsNone,
    IsSome,
    /// `Vec::is_empty`, `String::is_empty`, `HashMap::is_empty`, ..
    IsEmpty,
    /// `std::ops::Not::not` (for a `bool`).
    Not,
    /// One of the file's functions (`is_zero`), or an associated function (`Self::is_default`,
    /// `S::is_default`): the type, if any, and the name.
    Fn(Option<String>, String),
}

/// The function a `skip_serializing_if` path names; `None` for a path that names no function
/// this can call (more than a type and a name, or a std function other than the above).
pub fn skip_if(path: &str) -> Option<SkipIf> {
    let segs: Vec<&str> = path.split("::").map(str::trim).collect();
    let (last, before) = segs.split_last()?;
    let ty = before.last().copied();
    let std_coll = |t: &str| {
        matches!(
            t,
            "Vec" | "String" | "str" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "VecDeque"
                | "BinaryHeap" | "IndexMap" | "IndexSet" | "SmallVec" | "LinkedList"
        )
    };
    Some(match (ty, *last) {
        (Some("Option"), "is_none") => SkipIf::IsNone,
        (Some("Option"), "is_some") => SkipIf::IsSome,
        (Some(t), "is_empty") if std_coll(t) => SkipIf::IsEmpty,
        (Some("Not"), "not") => SkipIf::Not,
        (None, f) => SkipIf::Fn(None, f.to_string()),
        (Some(t), f) if before.len() == 1 => SkipIf::Fn(Some(t.to_string()), f.to_string()),
        _ => return None,
    })
}
