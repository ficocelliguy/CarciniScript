use proc_macro2::TokenStream;
use quote::quote;

pub fn shout(words: &str) -> TokenStream {
    let loud = format!("{}!", words.to_uppercase());
    quote!(#loud)
}

/// The getter's name for a field.
pub(crate) fn getter_name(field: &str) -> String {
    format!("get_{field}")
}
