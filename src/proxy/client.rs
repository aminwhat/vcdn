use anyhow::Result;
use reqwest::{Client, Method, Response, header::HeaderMap};

pub async fn fetch(
    client: &Client,
    method: Method,
    url: String,
    headers: HeaderMap,
    body: reqwest::Body,
) -> Result<Response> {
    Ok(client
        .request(method, url)
        .headers(headers)
        .body(body)
        .send()
        .await?)
}
