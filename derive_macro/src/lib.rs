use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    DeriveInput, Ident, LitInt, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

enum Associativity {
    Left,
    Right,
}

impl ToTokens for Associativity {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(match &self {
            Self::Left => quote! {Associativity::Left},
            Self::Right => quote! {Associativity::Right},
        })
    }
}

struct OperatorAttr {
    prec: LitInt,
    _comma: Token![,],
    assoc: Ident,
}

impl Parse for OperatorAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            prec: input.parse()?,
            _comma: input.parse()?,
            assoc: input.parse()?,
        })
    }
}

#[proc_macro_derive(
    TolTokenKind,
    attributes(keyword, stmt_starter, semicolon_inferrable, operator)
)]
pub fn derive_tokenkind(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let data_enum = match input.data {
        syn::Data::Enum(e) => e,
        _ => panic!("Token only works on enums"),
    };

    let enum_name = &input.ident;
    let mut keyword_arms = Vec::new();
    let mut keyword_variants = Vec::new();
    let mut stmt_starter_variants = Vec::new();
    let mut inferrable_variants = Vec::new();
    let mut operator_variants = Vec::new();
    let mut operator_assoc_arms = Vec::new();
    let mut operator_prec_arms = Vec::new();

    for variant in &data_enum.variants {
        let variant_name = &variant.ident;

        let mut has_keyword = false;
        let mut has_stmt_starter = false;
        let mut has_semicolon_inferrable = false;
        let mut has_operator = false;

        for attr in variant.attrs.iter() {
            if attr.path().is_ident("keyword") {
                has_keyword = true;
            } else if attr.path().is_ident("stmt_starter") {
                has_stmt_starter = true;
            } else if attr.path().is_ident("semicolon_inferrable") {
                has_semicolon_inferrable = true;
            } else if attr.path().is_ident("operator") {
                has_operator = true;
                let opattr: OperatorAttr = attr.parse_args().unwrap();
                let precedence = opattr.prec;

                let assoc = match opattr.assoc.to_string().as_str() {
                    "left" => Associativity::Left,
                    "right" => Associativity::Right,
                    _ => panic!("Invalid associativity: {}", opattr.assoc),
                };

                operator_assoc_arms.push(quote! { Some(#assoc) });
                operator_prec_arms.push(quote! { #precedence });
            }
        }

        if has_keyword {
            let kw_str = variant_name.to_string().to_lowercase();
            keyword_arms.push(quote! {
                #kw_str => Some(Self::#variant_name)
            });
            keyword_variants.push(quote! {
                Self::#variant_name
            });
        }

        if has_stmt_starter {
            stmt_starter_variants.push(quote! {
                Self::#variant_name
            });
        }

        if has_semicolon_inferrable {
            inferrable_variants.push(quote! {
                Self::#variant_name
            });
        }

        if has_operator {
            operator_variants.push(quote! {
                Self::#variant_name
            });
        }
    }

    let is_keyword_body = if keyword_variants.is_empty() {
        quote! {false}
    } else {
        quote! {
            matches!(self, #(#keyword_variants)|*)
        }
    };
    let starts_a_statement_body = if stmt_starter_variants.is_empty() {
        quote! {false}
    } else {
        quote! {matches!(self, #(#stmt_starter_variants)|*)}
    };
    let is_semicolon_inferrable_body = if inferrable_variants.is_empty() {
        quote! {false}
    } else {
        quote! {matches!(self, #(#inferrable_variants)|*)}
    };
    let expanded = quote! {
        impl #enum_name {
            /// Returns Some(Self) if it is a keyword or None from a given &str
            pub fn from_keyword(s: &str) -> Option<Self> {
                match s {
                    #(#keyword_arms,)*
                    _ => None,
                }
            }

            pub fn is_keyword(&self) -> bool {
                #is_keyword_body
            }

            pub fn starts_a_statement(&self) -> bool {
                #starts_a_statement_body
            }

            pub fn is_semicolon_inferrable(&self) -> bool {
                #is_semicolon_inferrable_body
            }

            pub fn assoc(&self) -> Option<Associativity> {
                match self {
                    #(#operator_variants => #operator_assoc_arms,)*
                    _ => None,
                }
            }

            pub fn prec(&self) -> u8 {
                match self {
                    #(#operator_variants => #operator_prec_arms,)*
                    _ => 0
                }
            }
        }
    };

    TokenStream::from(expanded)
}
