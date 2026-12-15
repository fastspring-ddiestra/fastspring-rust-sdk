//! API client and types for the FastSpring API
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints
//! - [`types`] - Request, response, and model types

pub mod resources;
pub mod types;

pub use resources::{
    AccountsClient, CouponsClient, DFSClient, DataClient, EventsClient, InvoicesClient,
    OrdersClient, ProductsClient, QuotesClient, ReturnsClient, SubscriptionsClient, WebhooksClient,
};
pub use types::*;
