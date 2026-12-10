//! Official Linky Hub SDK for Rust.
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use linkyhub::{apis::profile_api, LinkyHub};
//!
//! let config = LinkyHub::builder().api_key(std::env::var("LINKYHUB_API_KEY")?).build();
//! let me = profile_api::profile_get(&config).await?;
//! println!("{:?}", me.data.username);
//! # Ok(()) }
//! ```
//!
//! `apis` and `models` are generated from the OpenAPI spec; [`LinkyHub`] adds auth, a base URL
//! override and retries on 429 and 5xx.
#![allow(unused_imports)]
#![allow(clippy::too_many_arguments)]

extern crate reqwest;
extern crate serde;
extern crate serde_json;
extern crate serde_repr;
extern crate url;

pub mod apis;
pub mod models;

mod client;
pub use client::{retry_delay, LinkyHub, LinkyHubBuilder, Retry, DEFAULT_BASE_URL};
