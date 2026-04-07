#![doc = include_str!("../README.md")]

#[proc_macro_attribute]
/// This attribute macro removes the `const` qualifier from a function, allowing it to be used in both const and non-const contexts.
/// # Example
/// ```rust
/// use maybe_const::maybe_const;
/// #[cfg_attr(feature = "unconst", maybe_const)]
/// const fn foo() -> i32 {
///    42
/// }
/// ```
pub fn maybe_const(_attr: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let mut item = syn::parse_macro_input!(input as syn::ItemFn);

    item.sig.constness = None;

    quote::quote!(#item).into()
}