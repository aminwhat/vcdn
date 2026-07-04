use axum::http::{Method, Uri};

pub fn build(method: &Method, host: &str, uri: &Uri) -> String {
    let mut key = String::new();

    key.push_str(method.as_str());
    key.push(':');
    key.push_str(host);
    key.push(':');
    key.push_str(uri.path());

    if let Some(query) = uri.query() {
        key.push('?');
        key.push_str(query);
    }

    key
}
