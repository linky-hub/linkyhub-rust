use std::time::Duration;

use reqwest::{Request, Response};
use reqwest_middleware::{ClientBuilder, Middleware, Next};

use crate::apis::configuration::Configuration;

/// The production API.
pub const DEFAULT_BASE_URL: &str = "https://linkyhub.net/api/v3";

/// Builds a [`Configuration`] to pass to any function in [`crate::apis`].
pub struct LinkyHub;

impl LinkyHub {
    pub fn builder() -> LinkyHubBuilder {
        LinkyHubBuilder { token: None, base_url: DEFAULT_BASE_URL.to_owned(), max_retries: 3, client: None }
    }
}

pub struct LinkyHubBuilder {
    token: Option<String>,
    base_url: String,
    max_retries: u32,
    client: Option<reqwest::Client>,
}

impl LinkyHubBuilder {
    /// A personal API key (Dashboard, Developers, API keys).
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.token = Some(key.into());
        self
    }

    /// An OAuth access token from Atlas.
    pub fn access_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Defaults to <https://linkyhub.net/api/v3>.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into().trim_end_matches('/').to_owned();
        self
    }

    /// Retries on 429 and 5xx; 0 turns retries off. Default 3.
    pub fn max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    /// Use your own reqwest client (proxies, timeouts).
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.client = Some(client);
        self
    }

    pub fn build(self) -> Configuration {
        let client = ClientBuilder::new(self.client.unwrap_or_default())
            .with(Retry { max_retries: self.max_retries })
            .build();
        Configuration {
            base_path: self.base_url,
            user_agent: Some(concat!("linkyhub-rust/", env!("CARGO_PKG_VERSION")).to_owned()),
            client,
            bearer_access_token: self.token,
            ..Configuration::default()
        }
    }
}

/// How long to wait before retry `attempt` (0-based), or `None` to give up.
/// 429 is always retried (the request was refused); 5xx only when repeating it is safe.
pub fn retry_delay(
    status: u16,
    method: &str,
    has_idempotency_key: bool,
    retry_after: Option<&str>,
    attempt: u32,
    max_retries: u32,
) -> Option<Duration> {
    if attempt >= max_retries {
        return None;
    }
    let idempotent = matches!(method, "GET" | "HEAD" | "OPTIONS" | "PUT" | "DELETE");
    if !(status == 429 || (status >= 500 && (idempotent || has_idempotency_key))) {
        return None;
    }
    if let Some(secs) = retry_after.and_then(|v| v.trim().parse::<u64>().ok()) {
        return Some(Duration::from_secs(secs.min(60)));
    }
    Some(Duration::from_millis((500u64 << attempt.min(10)).min(8000)))
}

/// reqwest-middleware layer that retries 429 and 5xx, honouring `Retry-After`.
pub struct Retry {
    pub max_retries: u32,
}

#[async_trait::async_trait]
impl Middleware for Retry {
    async fn handle(
        &self,
        req: Request,
        extensions: &mut http::Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        let mut attempt = 0;
        loop {
            // A streaming body cannot be replayed; send it once.
            let Some(copy) = req.try_clone() else {
                return next.run(req, extensions).await;
            };
            let res = next.clone().run(copy, extensions).await?;
            let wait = retry_delay(
                res.status().as_u16(),
                req.method().as_str(),
                req.headers().contains_key("idempotency-key"),
                res.headers().get("retry-after").and_then(|v| v.to_str().ok()),
                attempt,
                self.max_retries,
            );
            match wait {
                None => return Ok(res),
                Some(d) => {
                    drop(res);
                    tokio::time::sleep(d).await;
                    attempt += 1;
                }
            }
        }
    }
}
