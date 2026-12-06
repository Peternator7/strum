pub use self::case_style::snakify;
pub use self::inner_variant_props::HasInnerVariantProperties;
pub use self::type_props::HasTypeProperties;
pub use self::variant_props::HasStrumVariantProperties;

pub mod case_style;
pub mod inner_variant_props;
mod metadata;
pub mod type_props;
pub mod variant_props;

use proc_macro2::{Span, TokenStream};
use quote::{quote, ToTokens};
use syn::spanned::Spanned;
use syn::{Fields, LitStr, Variant};

pub fn missing_parse_err_attr_error() -> syn::Error {
    syn::Error::new(
        Span::call_site(),
        "`parse_err_ty` and `parse_err_fn` attributes are both required.",
    )
}

pub fn non_enum_error() -> syn::Error {
    syn::Error::new(Span::call_site(), "This macro only supports enums.")
}

pub fn non_unit_variant_error() -> syn::Error {
    syn::Error::new(
        Span::call_site(),
        "This macro only supports enums of strictly unit variants. Consider \
        using it in conjunction with [`EnumDiscriminants`]",
    )
}

pub fn non_single_field_variant_error(attr: &str) -> syn::Error {
    syn::Error::new(
        Span::call_site(),
        format_args!(
            "The [`{}`] attribute only supports enum variants with a single field",
            attr
        ),
    )
}

pub fn strum_discriminants_passthrough_error(span: &impl Spanned) -> syn::Error {
    syn::Error::new(
        span.span(),
        "expected a pass-through attribute, e.g. #[strum_discriminants(serde(rename = \"var0\"))]",
    )
}

/// Builds the fields part of a variant constructor (`(..)`, `{ .. }` or nothing) where every field
/// is set to `Default::default()`, or to the function named by `default_with` if there is one.
///
/// `default_with` is the variant-level `#[strum(default_with = "..")]` value, used for tuple
/// variants. Named fields use their own field-level `#[strum(default_with = "..")]`.
pub fn default_variant_fields(
    variant: &Variant,
    default_with: Option<&LitStr>,
) -> syn::Result<TokenStream> {
    Ok(match &variant.fields {
        Fields::Unit => quote! {},
        Fields::Unnamed(fields) => {
            if let Some(value) = default_with {
                let func = proc_macro2::Ident::new(&value.value(), value.span());
                let defaults = vec![quote! { #func() }];
                quote! { (#(#defaults),*) }
            } else {
                let defaults = ::core::iter::repeat(quote!(::core::default::Default::default()))
                    .take(fields.unnamed.len());
                quote! { (#(#defaults),*) }
            }
        }
        Fields::Named(fields) => {
            let mut defaults = vec![];
            for field in &fields.named {
                let meta = field.get_variant_inner_properties()?;
                let field = field.ident.as_ref().unwrap();

                if let Some(default_with) = meta.default_with {
                    let func = proc_macro2::Ident::new(&default_with.value(), default_with.span());
                    defaults.push(quote! {
                        #field: #func()
                    });
                } else {
                    defaults.push(quote! { #field: ::core::default::Default::default() });
                }
            }

            quote! { {#(#defaults),*} }
        }
    })
}

pub fn occurrence_error<T: ToTokens>(fst: T, snd: T, attr: &str) -> syn::Error {
    let mut e = syn::Error::new_spanned(
        snd,
        format!("Found multiple occurrences of strum({})", attr),
    );
    e.combine(syn::Error::new_spanned(fst, "first one here"));
    e
}
