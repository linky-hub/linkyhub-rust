# Linky Hub Rust SDK

Official async Rust client for the [Linky Hub API](https://linkyhub.net/api/v3) (v3).

`linkyhub::apis` and `linkyhub::models` are generated from the
[OpenAPI spec](https://github.com/linky-hub/linkyhub-openapi) (reqwest + serde). `LinkyHub::builder()`
is a small hand-written entry point that adds auth, a base URL override and retries.

## Install

```toml
[dependencies]
linkyhub = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Uses native TLS by default; for rustls: `linkyhub = { version = "0.1", default-features = false, features = ["rustls-tls"] }`.

## Quick start

```rust
use linkyhub::{apis::{links_api, profile_api}, models::LinksCreateRequest, LinkyHub};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LinkyHub::builder()
        .api_key(std::env::var("LINKYHUB_API_KEY")?) // a personal API key
        .build();

    // Who am I?
    let me = profile_api::profile_get(&config).await?;
    println!("{:?}", me.data.username);

    // Short links
    let links = links_api::links_list(&config).await?;
    println!("{} links", links.data.len());

    links_api::links_create(&config, LinksCreateRequest::new("https://example.com".into())).await?;
    Ok(())
}
```

Every operation in the spec is a function in the module for its tag (`orders_api`, `products_api`, ...),
named after its `operationId` (`orders.list` becomes `orders_list`). See [docs/](docs).

### Acting for a creator (OAuth)

Apps get access tokens from Atlas (OAuth 2.1 with PKCE). Pass the creator's token instead of an API key:

```rust
let config = LinkyHub::builder().access_token(token).build();
```

### Options

```rust
LinkyHub::builder()
    .api_key(key)
    .base_url("https://staging.example.com/api/v3") // default https://linkyhub.net/api/v3
    .max_retries(5)                                 // default 3, 0 turns retries off
    .http_client(reqwest::Client::builder().timeout(std::time::Duration::from_secs(10)).build()?)
    .build();
```

Retries: `429` is retried after `Retry-After`; `5xx` is retried with exponential backoff for
`GET`, `HEAD`, `PUT`, `DELETE` and for any request carrying an `Idempotency-Key` header.
The retry layer is the public `linkyhub::Retry` reqwest-middleware, so you can reuse it.

### Errors

Each function returns `Result<_, linkyhub::apis::Error<_>>`. A non-2xx answer is
`Error::ResponseError(ResponseContent { status, content, .. })`, where `content` holds
`{"error": "...", "message": "..."}`; branch on `error` (`insufficient_scope`, `not_found`, `rate_limited`, ...).

## Webhooks

Verify webhook deliveries with [linkyhub-webhooks-rust](https://github.com/linky-hub/linkyhub-webhooks-rust).

## Regenerating

```bash
./scripts/regenerate.sh   # needs Node and a JDK; fetches the latest spec, regenerates src/apis, src/models and docs/
cargo test
```

## License

MIT
