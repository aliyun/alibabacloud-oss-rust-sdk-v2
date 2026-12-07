use crate::client::ClientOptions;
use crate::utils::escape_path;
use crate::{OperationInput, UrlStyle};

pub(crate) fn build_url(input: &OperationInput, opts: &ClientOptions) -> (String, String) {
    if opts.endpoint.is_none() {
        return ("".to_string(), "".to_string());
    }

    // The authority keeps the endpoint port.
    let endpoint = opts.endpoint.as_ref().expect("Endpoint not set");
    let endpoint_host = endpoint.host_str().expect("Endpoint host not set");
    let endpoint_string = match endpoint.port() {
        Some(port) => format!("{}:{}", endpoint_host, port),
        None => endpoint_host.to_string(),
    };

    let mut paths = vec![];

    let host = if let Some(bucket) = input.bucket.as_ref() {
        match opts.url_style {
            UrlStyle::VirtualHosted => {
                format!("{}.{}", bucket, endpoint_string)
            }
            UrlStyle::Path => {
                paths.push(bucket.clone());
                // Bucket-only URLs keep a trailing slash.
                if input.key.is_none() {
                    paths.push(String::new());
                }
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
