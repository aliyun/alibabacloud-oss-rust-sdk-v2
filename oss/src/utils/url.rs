use crate::client::ClientOptions;
use crate::utils::escape_path;
use crate::{OperationInput, UrlStyle};

pub(crate) fn build_url(input: &OperationInput, opts: &ClientOptions) -> (String, String) {
    if opts.endpoint.is_none() {
        return ("".to_string(), "".to_string());
    }

    let endpoint_string = opts
        .endpoint
        .as_ref()
        .expect("Endpoint not set")
        .host_str()
        .expect("Endpoint host not set")
        .to_string();

    let mut paths = vec![];

    let host = if let Some(bucket) = input.bucket.as_ref() {
        match opts.url_style {
            UrlStyle::VirtualHosted => {
                format!("{}.{}", bucket, endpoint_string)
            }
            UrlStyle::Path => {
                paths.push(bucket.clone());
                endpoint_string
            }
            UrlStyle::CName => endpoint_string,
        }
    } else {
        endpoint_string
    };

    if let Some(key) = &input.key {
        paths.push(escape_path(key, false));
    }

    let path = format!("/{}", paths.join("/"));
    (host, path)
}
