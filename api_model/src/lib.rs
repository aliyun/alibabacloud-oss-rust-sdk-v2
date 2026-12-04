extern crate proc_macro;

mod request_field_type;
mod result_field_type;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Field, LitStr, PathArguments, Type};

use self::request_field_type::RequestFieldType;
use self::result_field_type::ResultFieldType;

/// Parses `#[field(type = "...", rename = "...")]` into (type, rename).
fn parse_field_attr(attr: &syn::Attribute) -> syn::Result<(Option<String>, Option<String>)> {
    let mut ty = None;
    let mut rename = None;
    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("type") {
            let lit: LitStr = meta.value()?.parse()?;
            ty = Some(lit.value());
            Ok(())
        } else if meta.path.is_ident("rename") {
            let lit: LitStr = meta.value()?.parse()?;
            rename = Some(lit.value());
            Ok(())
        } else {
            Err(meta.error("expected `type` or `rename`"))
        }
    })?;
    Ok((ty, rename))
}

/// Collects the `field` attribute of a struct field. Fields without a
/// `type` tag are skipped by the generated code.
fn field_meta(field: &Field) -> syn::Result<(Option<String>, Option<String>)> {
    let mut ty = None;
    let mut rename = None;
    for attr in &field.attrs {
        if attr.path().is_ident("field") {
            let (t, r) = parse_field_attr(attr)?;
            if t.is_some() {
                ty = t;
            }
            if r.is_some() {
                rename = r;
            }
        }
    }
    Ok((ty, rename))
}

fn is_option_type(field: &Field) -> bool {
    if let Type::Path(type_path) = &field.ty {
        if let Some(segment) = type_path.path.segments.last() {
            if segment.ident == "Option" {
                if let PathArguments::AngleBracketed(args) = &segment.arguments {
                    return args.args.len() == 1;
                }
            }
        }
    }
    false
}

/// Derives the request-side helpers for an OSS request model.
///
/// The struct must have a `common` field holding `headers` and `parameters`
/// maps (see `RequestCommon`). Fields tagged with
/// `#[field(type = "header" | "query", rename = "...")]` are exported through
/// the generated `header_map()` / `query_map()` methods.
#[proc_macro_derive(OssRequestModel, attributes(field))]
pub fn request_model_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_ident = &input.ident;

    let fields = match &input.data {
        syn::Data::Struct(data) => &data.fields,
        _ => {
            return quote! {
                compile_error!("OssRequestModel can be only derived for structs");
            }
            .into();
        }
    };

    let mut header_insert_vec = vec![];
    let mut query_insert_vec = vec![];

    for field in fields.iter() {
        let field_ident = field.ident.as_ref().unwrap();
        let (ty, rename) = match field_meta(field) {
            Ok(meta) => meta,
            Err(e) => return e.to_compile_error().into(),
        };
        let ty = match ty {
            Some(t) => t,
            None => continue,
        };
        let field_type = match ty.parse::<RequestFieldType>() {
            Ok(ft) => ft,
            Err(_) => {
                return quote! {
                    compile_error!("Invalid field type for field, expected one of: [header, query]");
                }
                .into();
            }
        };
        let key = rename.unwrap_or_else(|| field_ident.to_string());
        let insert = if is_option_type(field) {
            quote! {
                if self.#field_ident.is_some() {
                    map.insert(
                        #key.to_string(),
                        self.#field_ident.as_ref().unwrap().to_string()
                    );
                }
            }
        } else {
            quote! {
                map.insert(
                    #key.to_string(),
                    self.#field_ident.to_string()
                );
            }
        };
        match field_type {
            RequestFieldType::Header => header_insert_vec.push(insert),
            RequestFieldType::Query => query_insert_vec.push(insert),
        }
    }

    let output = quote! {
        impl #struct_ident {
            /// get header map, including those from common
            pub fn header_map(&self) -> std::collections::HashMap<String, String> {
                let mut map = std::collections::HashMap::new();
                #( #header_insert_vec )*
                Self::merge_map_case_insensitive(&map, &self.common.headers)
            }

            /// get query map, including those from common
            pub fn query_map(&self) -> std::collections::HashMap<String, String> {
                let mut map = std::collections::HashMap::new();
                #( #query_insert_vec )*
                Self::merge_map_case_insensitive(&map, &self.common.parameters)
            }

            /// add header to request.common
            pub fn add_header(&mut self, key: &str, value: &str) {
                self.common.headers.insert(key.to_string(), value.to_string());
            }

            /// add query to request.common
            pub fn add_query(&mut self, key: &str, value: &str) {
                self.common.parameters.insert(key.to_string(), value.to_string());
            }

            fn merge_map_case_insensitive(
                base: &std::collections::HashMap<String, String>,
                new: &std::collections::HashMap<String, String>,
            ) -> std::collections::HashMap<String, String> {
                let mut merge_map = base.clone();

                // {base.key.to_lowercase(): base.key}
                let key_indices: std::collections::HashMap<String, String> =
                    base.keys().map(|k| (k.to_lowercase(), k.clone())).collect();

                new.iter().for_each(|(new_key, v)| {
                    let new_lower_key = new_key.to_lowercase();
                    if let Some(base_key) = key_indices.get(&new_lower_key) {
                        // base key exists, use base key
                        merge_map.insert(base_key.clone(), v.clone());
                    } else {
                        // base key not exists, just insert
                        merge_map.insert(new_key.clone(), v.clone());
                    }
                });

                merge_map
            }
        }
    };

    output.into()
}

/// Derives the result-side helper for an OSS result model.
///
/// The struct must have a `common` field holding `status` and `headers`
/// (see `ResultCommon`). Fields tagged with
/// `#[field(type = "header", rename = "...")]` are filled from the response
/// headers by the generated `update_result()` method. Header values that
/// fail to parse into the field type are ignored (the field stays `None`).
#[proc_macro_derive(OssResultModel, attributes(field))]
pub fn result_model_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_ident = &input.ident;

    let fields = match &input.data {
        syn::Data::Struct(data) => &data.fields,
        _ => {
            return quote! {
                compile_error!("OssResultModel can be only derived for structs");
            }
            .into();
        }
    };

    let mut header_update_vec = vec![];

    for field in fields.iter() {
        let field_ident = field.ident.as_ref().unwrap();
        let (ty, rename) = match field_meta(field) {
            Ok(meta) => meta,
            Err(e) => return e.to_compile_error().into(),
        };
        let ty = match ty {
            Some(t) => t,
            None => continue,
        };
        match ty.parse::<ResultFieldType>() {
            Ok(ResultFieldType::Header) => {}
            _ => {
                return quote! {
                    compile_error!("Invalid field type for field, expected one of: [header]");
                }
                .into();
            }
        }
        let header_tag = rename.unwrap_or_else(|| field_ident.to_string());
        header_update_vec.push(quote! {
            self.#field_ident = output.headers.iter().find_map(|(k, v)| {
                if k.as_str().eq_ignore_ascii_case(#header_tag) {
                    // `FromStr` trait implemented; tolerate malformed values
                    v.parse().ok()
                } else {
                    None
                }
            });
        });
    }

    let output = quote! {
        impl #struct_ident {
            /// update common and header-derived fields from the operation output
            pub fn update_result(&mut self, output: &::alibabacloud_oss_sdk_rust_v2::OperationOutput) {
                // modify common
                self.common.status = output.status.clone();
                self.common.headers = output.headers.clone();

                // modify other fields
                #( #header_update_vec )*
            }
        }
    };

    output.into()
}
