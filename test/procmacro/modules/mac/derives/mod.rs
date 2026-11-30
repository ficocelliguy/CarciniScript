#![allow(dead_code)]
pub mod getters;

use syn::{Data, DeriveInput, Field, Fields, parse::Result, punctuated::Punctuated, token::Comma};

/// The struct's named fields, or an error at its name.
fn named_fields(input: &DeriveInput) -> Result<Punctuated<Field, Comma>> {
    match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => Ok(f.named.clone()),
            _ => Err(syn::Error::new_spanned(&input.ident, "Getters needs named fields")),
        },
        _ => Err(syn::Error::new(input.ident.span(), "Getters needs a struct")),
    }
}
