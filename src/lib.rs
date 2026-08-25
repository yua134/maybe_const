#![doc = include_str!("../README.md")]

use proc_macro::{Span, TokenTree};

#[proc_macro_attribute]
/// Removes the `const` qualifier from a function.
///
/// This attribute is intended to be used with `cfg_attr` when a function needs
/// to be `const` in some configurations but non-`const` in others.
///
/// # Example
/// ```rust
/// use maybe_const::maybe_const;
/// #[cfg_attr(feature = "unconst", maybe_const)]
/// const fn foo() -> i32 {
///    42
/// }
/// ```
/// # Note
///
/// This macro recognizes function definitions according to the Rust Reference:
/// - https://doc.rust-lang.org/reference/items.html
/// - https://doc.rust-lang.org/reference/items/functions.html
pub fn maybe_const(_attr: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let mut tokens = input.into_iter().collect::<Vec<_>>();
    let mut i = 0;

    // #[some_attribute]
    while matches!(
        (tokens.get(i), tokens.get(i + 1)),
        (
            Some(TokenTree::Punct(p)),
            Some(TokenTree::Group(g))
        )
        if p.as_char() == '#' && g.delimiter() == proc_macro::Delimiter::Bracket
    ) {
        i += 2;
    }

    // pub
    if matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "pub"
    ) {
        i += 1;

        // (crate) or (super) or (self)
        if matches!(
            tokens.get(i),
            Some(TokenTree::Group(g)) if g.delimiter() == proc_macro::Delimiter::Parenthesis
        ) {
            i += 1;
        }
    }

    // const
    if matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "const"
    ) {
        tokens.remove(i);
    }

    // async
    if matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "async"
    ) {
        i += 1;
    }

    // unsafe or safe
    if matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "safe" || ident.to_string() == "unsafe"
    ) {
        i += 1;
    }

    // extern "ABI"
    if matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "extern"
    ) {
        i += 1;

        // "ABI"
        if matches!(
            tokens.get(i),
            Some(TokenTree::Literal(_))
        ) {
            i += 1;
        }
    }

    // fn
    if !matches!(
        tokens.get(i),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "fn"
    ) {
        return error_at(tokens.get(i).map(|tt| tt.span()).unwrap_or_else(|| Span::call_site()), "expected function definition");
    }

    proc_macro::TokenStream::from_iter(tokens)
}

fn error_at(span: Span, msg: &str) -> proc_macro::TokenStream {
    let mut compile_error = proc_macro::Ident::new("compile_error", span);
    compile_error.set_span(span);

    let mut bang = proc_macro::Punct::new('!', proc_macro::Spacing::Alone);
    bang.set_span(span);

    let mut message = proc_macro::Literal::string(msg);
    message.set_span(span);

    let mut args = proc_macro::Group::new(
        proc_macro::Delimiter::Parenthesis,
        proc_macro::TokenStream::from(<proc_macro::Literal as Into<proc_macro::TokenTree>>::into(message))
    );
    args.set_span(span);

    let mut semi = proc_macro::Punct::new(';', proc_macro::Spacing::Alone);
    semi.set_span(span);

    proc_macro::TokenStream::from_iter([
        <proc_macro::Ident as Into<proc_macro::TokenTree>>::into(compile_error),
        <proc_macro::Punct as Into<proc_macro::TokenTree>>::into(bang),
        <proc_macro::Group as Into<proc_macro::TokenTree>>::into(args),
        <proc_macro::Punct as Into<proc_macro::TokenTree>>::into(semi),
    ])
}
