use proc_macro::TokenStream;
use proc_macro2::{Span as Span2, TokenStream as TokenStream2};

pub(crate) fn expand(args: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(Span2::call_site(), "`defmt::file!()` takes no arguments")
            .to_compile_error()
            .into();
    }
    expand_inner().into()
}

#[cfg(defmt_span_file)]
fn expand_inner() -> TokenStream2 {
    use syn::parse_quote;

    use crate::construct;

    // `Span::call_site().file()` is the path of the file being compiled, as passed to
    // `rustc` (possibly remapped); this mirrors what `core::file!()` expands to.
    let path = proc_macro::Span::call_site().file();
    construct::interned_string(&path, "str", false, None, &parse_quote!(defmt))
}

#[cfg(not(defmt_span_file))]
fn expand_inner() -> TokenStream2 {
    syn::Error::new(
        Span2::call_site(),
        "`defmt::file!()` requires rustc 1.88 or newer",
    )
    .to_compile_error()
}
