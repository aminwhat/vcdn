use anyhow::Result;
use bytes::Bytes;
use reqwest::{Client, Method, StatusCode, header::HeaderMap};

pub struct OriginResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

pub async fn fetch(
    client: &Client,
    method: Method,
    url: String,
    headers: HeaderMap,
    body: Bytes,
) -> Result<OriginResponse> {
    let response = client
        .request(method, url)
        .headers(headers)
        .body(body)
        .send()
        .await?;

    let status = response.status();
    let headers = response.headers().clone();
    let body = response.bytes().await?;

    Ok(OriginResponse {
        status,
        headers,
        body,
    })
}
