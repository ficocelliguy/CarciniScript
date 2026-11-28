// Proc macros using `ParseStream::step` / `cursor` and spans beyond `call_site()`.
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenTree};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, LitInt, Result, Token, parse_macro_input};

/// `@name` parsed with `step`: an `@` then an identifier.
struct At(Ident);

impl Parse for At {
    fn parse(input: ParseStream) -> Result<Self> {
        input.step(|cursor| {
            if let Some((p, rest)) = cursor.punct() {
                if p.as_char() == '@' {
                    if let Some((ident, rest)) = rest.ident() {
                        return Ok((At(ident), rest));
                    }
                }
            }
            Err(cursor.error("expected `@name`"))
        })
    }
}

/// A word `skip` consumed with `step`, then everything up to `;` as token trees.
fn skip_word(input: ParseStream) -> Result<bool> {
    input.step(|cursor| match cursor.ident() {
        Some((i, rest)) if i == "skip" => Ok((true, rest)),
        _ => Ok((false, *cursor)),
    })
}

struct Line {
    at: At,
    skipped: bool,
    rest: Vec<String>,
    count: Option<LitInt>,
}

impl Parse for Line {
    fn parse(input: ParseStream) -> Result<Self> {
        let at: At = input.parse()?;
        let skipped = skip_word(input)?;
        let mut rest = Vec::new();
        // Peek with `cursor()` without consuming.
        while !input.cursor().eof() {
            if let Some((p, _)) = input.cursor().punct() {
                if p.as_char() == ';' {
                    break;
                }
            }
            if input.cursor().literal().is_some() {
                break;
            }
            let tt = input.step(|c| match c.token_tree() {
                Some((tt, next)) => Ok((tt, next)),
                None => Err(c.error("unexpected end")),
            })?;
            rest.push(tt.to_string());
        }
        let count = if input.peek(LitInt) { Some(input.parse()?) } else { None };
        input.parse::<Token![;]>()?;
        Ok(Line { at, skipped, rest, count })
    }
}

struct Lines(Vec<Line>);

impl Parse for Lines {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut v = Vec::new();
        while !input.is_empty() {
            v.push(input.parse()?);
        }
        Ok(Lines(v))
    }
}

/// `tags!(@a x y; @b skip z 3;)` prints each line.
#[proc_macro]
pub fn tags(input: TokenStream) -> TokenStream {
    let Lines(lines) = parse_macro_input!(input as Lines);
    let out = lines.iter().map(|l| {
        let name = l.at.0.to_string();
        let skipped = l.skipped;
        let rest = l.rest.join(" ");
        let count = l.count.as_ref().map(|c| c.base10_parse::<u32>().unwrap()).unwrap_or(0);
        quote! { println!("{} skipped={} rest=[{}] count={}", #name, #skipped, #rest, #count); }
    });
    quote! { #(#out)* }.into()
}

/// Spans beyond `call_site()`: `def_site`/`mixed_site`, `resolved_at`, `located_at`, `set_span`
/// on built tokens, `Ident::new` with another ident's span.
#[proc_macro]
pub fn spanned(input: TokenStream) -> TokenStream {
    let input = proc_macro2::TokenStream::from(input);
    let mut out = proc_macro2::TokenStream::new();
    for tt in input {
        if let TokenTree::Ident(i) = tt {
            let sp = i.span().resolved_at(Span::mixed_site()).located_at(i.span());
            let joined = i.span().join(sp).unwrap_or(sp);
            let fname = Ident::new(&format!("show_{}", i), joined);
            let mut lit = proc_macro2::Literal::string(&i.to_string());
            lit.set_span(Span::call_site().located_at(sp));
            let mut id2 = fname.clone();
            id2.set_span(i.span());
            out.extend(quote! {
                fn #fname() -> &'static str { #lit }
                println!("{}", #id2());
            });
        }
    }
    let _ = Span::mixed_site().resolved_at(Span::call_site());
    quote! { #out }.into()
}
