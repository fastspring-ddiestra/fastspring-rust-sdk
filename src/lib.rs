//! # FastSpring API SDK
//!
//! The official Rust SDK for the FastSpring API.
//!
//! ## Getting Started
//!
//! ```rust
//! use dfs_sdk::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     let config = ClientConfig {
//!         username: Some("<username>".to_string()),
//!         password: Some("<password>".to_string()),
//!         ..Default::default()
//!     };
//!     let client = DFSClient::new(config).expect("Failed to build client");
//!     client
//!         .accounts
//!         .list(
//!             &AccountsListQueryRequest {
//!                 email: Some("first.last@domain.com".to_string()),
//!                 custom: Some("customKey".to_string()),
//!                 global: Some("ab-Cd9e8F6ghiJ-Okl3M3n".to_string()),
//!                 order_id: Some("aAB0cdefGHiJkL0m8n8OpQ".to_string()),
//!                 order_reference: Some("ABC230906-7581-30108".to_string()),
//!                 subscription_id: Some("84a1bCDEf86g_-HijK_LMN".to_string()),
//!                 products: Some("product-testing".to_string()),
//!                 refunds: Some("true".to_string()),
//!                 limit: Some(50.0),
//!                 page: Some(1.0),
//!                 ..Default::default()
//!             },
//!             None,
//!         )
//!         .await;
//! }
//! ```
//!
//! ## Modules
//!
//! - [`api`] - Core API types and models
//! - [`client`] - Client implementations
//! - [`config`] - Configuration options
//! - [`core`] - Core utilities and infrastructure
//! - [`error`] - Error types and handling
//! - [`prelude`] - Common imports for convenience

pub mod api;
pub mod client;
pub mod config;
pub mod core;
pub mod environment;
pub mod error;
pub mod prelude;

pub use api::*;
pub use client::*;
pub use config::*;
pub use core::*;
pub use environment::*;
pub use error::{ApiError, BuildError};
