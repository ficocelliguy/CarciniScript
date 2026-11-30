use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::DeriveInput;

use super::named_fields;
use crate::util::getter_name;

pub fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let fields = named_fields(input)?;
    let members: Vec<_> = fields.iter().map(|f| f.ident.clone().unwrap()).collect();
    let types: Vec<_> = fields.iter().map(|f| f.ty.clone()).collect();
    let labels: Vec<String> = members.iter().map(|m| getter_name(&m.to_string())).collect();
    let getters: Vec<_> = labels.iter().map(|l| format_ident!("{}", l)).collect();
    Ok(quote! {
        impl #name {
            #( pub fn #getters(&self) -> &#types { &self.#members } )*

            pub fn getter_names() -> Vec<&'static str> {
                vec![#(#labels),*]
            }
        }
    })
}
