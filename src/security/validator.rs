use axum::http::{Method, StatusCode, Uri};

pub fn validate(method: &Method, host: &str, uri: &Uri) -> Result<(), StatusCode> {
    // Only allow common proxy methods.
    match *method {
        Method::GET
        | Method::HEAD
        | Method::POST
        | Method::PUT
        | Method::PATCH
        | Method::DELETE
        | Method::OPTIONS => {}
        _ => return Err(StatusCode::METHOD_NOT_ALLOWED),
    }

    if host.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = uri.path();

    if path.contains("..") {
        return Err(StatusCode::BAD_REQUEST);
    }

    if path.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }

    if path.contains("//") {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(())
}
