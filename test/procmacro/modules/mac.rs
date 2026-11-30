// A proc-macro crate split over `mod` files: `mod name;` next to it (`mac/derives/mod.rs`),
// nested modules, `crate::` and `super::` paths between them, and `use syn::..` /
// `use quote::..` in each module file.
use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod derives;
mod util;

/// `#[derive(Getters)]`: `get_<field>(&self)` per named field, and `getter_names()`.
#[proc_macro_derive(Getters)]
pub fn getters(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match derives::getters::expand(&input) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// `shout!(words)`: the words as an upper-case string literal.
#[proc_macro]
pub fn shout(input: TokenStream) -> TokenStream {
    util::shout(&input.to_string()).into()
}
