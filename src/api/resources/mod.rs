//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Accounts**
//! - **Coupons**
//! - **Events**
//! - **Invoices**
//! - **Orders**
//! - **Products**
//! - **Quotes**
//! - **Returns**
//! - **Subscriptions**
//! - **Webhooks**
//! - **Data**

use crate::{ApiError, ClientConfig};

pub mod accounts;
pub mod coupons;
pub mod data;
pub mod events;
pub mod invoices;
pub mod orders;
pub mod products;
pub mod quotes;
pub mod returns;
pub mod subscriptions;
pub mod webhooks;
pub struct DFSClient {
    pub config: ClientConfig,
    pub accounts: AccountsClient,
    pub coupons: CouponsClient,
    pub events: EventsClient,
    pub invoices: InvoicesClient,
    pub orders: OrdersClient,
    pub products: ProductsClient,
    pub quotes: QuotesClient,
    pub returns: ReturnsClient,
    pub subscriptions: SubscriptionsClient,
    pub webhooks: WebhooksClient,
    pub data: DataClient,
}

impl DFSClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            accounts: AccountsClient::new(config.clone())?,
            coupons: CouponsClient::new(config.clone())?,
            events: EventsClient::new(config.clone())?,
            invoices: InvoicesClient::new(config.clone())?,
            orders: OrdersClient::new(config.clone())?,
            products: ProductsClient::new(config.clone())?,
            quotes: QuotesClient::new(config.clone())?,
            returns: ReturnsClient::new(config.clone())?,
            subscriptions: SubscriptionsClient::new(config.clone())?,
            webhooks: WebhooksClient::new(config.clone())?,
            data: DataClient::new(config.clone())?,
        })
    }
}

pub use accounts::AccountsClient;
pub use coupons::CouponsClient;
pub use data::DataClient;
pub use events::EventsClient;
pub use invoices::InvoicesClient;
pub use orders::OrdersClient;
pub use products::ProductsClient;
pub use quotes::QuotesClient;
pub use returns::ReturnsClient;
pub use subscriptions::SubscriptionsClient;
pub use webhooks::WebhooksClient;
