use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub mod offers;
pub use offers::OffersClient;
pub mod price;
pub use price::PriceClient;
pub struct ProductsClient {
    pub http_client: HttpClient,
    pub offers: OffersClient,
    pub price: PriceClient,
}

impl ProductsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            offers: OffersClient::new(config.clone())?,
            price: PriceClient::new(config.clone())?,
        })
    }

    /// Returns a list of all product path IDs.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client.products.list(None).await;
    /// }
    /// ```
    pub async fn list(&self, options: Option<RequestOptions>) -> Result<GetAllProducts, ApiError> {
        self.http_client
            .execute_request(Method::GET, "products", None, None, options)
            .await
    }

    /// Creates products or updates existing products.
    ///
    /// If you are creating products in bulk, you can add up to 300 at a time.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client.products.create_or_update(&CreateoneormorenewproductsRequest {
    ///         products: vec![CreateoneormorenewproductsRequestProductsItem {
    ///             product: "new-laptop".to_string(),
    ///             display: CreateoneormorenewproductsRequestProductsItemDisplay {
    ///                 en: Some("New Laptop".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             pricing: CreateoneormorenewproductsRequestProductsItemPricing {
    ///                 price: CreateoneormorenewproductsRequestProductsItemPricingPrice {
    ///                     usd: 444.99,
    ///                     eur: Some(899.99),
    ///                     ..Default::default()
    ///                 },
    ///                 trial: Some(14),
    ///                 interval: Some(CreateoneormorenewproductsRequestProductsItemPricingInterval::Month),
    ///                 interval_length: Some(1),
    ///                 quantity_behavior: Some(CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior::Allow),
    ///                 payment_collected: Some(true),
    ///                 paid_trial: Some(false),
    ///                 quantity_discounts: Some(HashMap::from([("10".to_string(), CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue::Double(25.0))])),
    ///                 discount_reason: Some(CreateoneormorenewproductsRequestProductsItemPricingDiscountReason {
    ///                     en: Some("Seasonal Promotion".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 discount_duration: Some(1),
    ///                 reminder_notification: Some(CreateoneormorenewproductsRequestProductsItemPricingReminderNotification {
    ///                     enabled: Some(true),
    ///                     interval: Some(CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationInterval::Day),
    ///                     interval_length: Some(3),
    ///                     ..Default::default()
    ///                 }),
    ///                 overdue_notification: Some(CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification {
    ///                     enabled: Some(true),
    ///                     interval: Some(CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationInterval::Day),
    ///                     interval_length: Some(3),
    ///                     amount: Some(10),
    ///                     ..Default::default()
    ///                 }),
    ///                 cancellation: Some(CreateoneormorenewproductsRequestProductsItemPricingCancellation {
    ///                     interval: Some(CreateoneormorenewproductsRequestProductsItemPricingCancellationInterval::Month),
    ///                     interval_length: Some(2),
    ///                     ..Default::default()
    ///                 }),
    ///                 ..Default::default()
    ///             },
    ///             badge: Some(CreateoneormorenewproductsRequestProductsItemBadge {
    ///                 en: Some("Best Value".to_string()),
    ///                 ..Default::default()
    ///             }),
    ///             rank: Some(1),
    ///             description: Some(CreateoneormorenewproductsRequestProductsItemDescription {
    ///                 summary: Some(CreateoneormorenewproductsRequestProductsItemDescriptionSummary {
    ///                     en: Some("A lightweight, high-performance laptop.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 action: Some(CreateoneormorenewproductsRequestProductsItemDescriptionAction {
    ///                     en: Some("Buy now to experience unparalleled portability.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 full: Some(CreateoneormorenewproductsRequestProductsItemDescriptionFull {
    ///                     en: Some("The New Laptop is designed for students and professionals on the go.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 ..Default::default()
    ///             }),
    ///             fulfillment: Some(CreateoneormorenewproductsRequestProductsItemFulfillment {
    ///                 instructions: Some(CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions {
    ///                     en: Some("Ships within 2-3 business days.".to_string()),
    ///                     es: Some("Se envía en 2-3 días hábiles.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 ..Default::default()
    ///             }),
    ///             image: Some("https://example.com/images/new-laptop.jpg".to_string()),
    ///             format: Some(CreateoneormorenewproductsRequestProductsItemFormat::Digital),
    ///             sku: Some("sku-98765".to_string()),
    ///             attributes: Some(CreateoneormorenewproductsRequestProductsItemAttributes {
    ///                 color: Some("Silver".to_string()),
    ///                 storage: Some("512GB SSD".to_string()),
    ///                 ..Default::default()
    ///             }),
    ///             ..Default::default()
    ///         }]
    ///     }, None).await;
    /// }
    /// ```
    pub async fn create_or_update(
        &self,
        request: &CreateoneormorenewproductsRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateOrUpdateProductsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "products",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the details of an existing product with the given `product_path`.
    ///
    /// # Arguments
    ///
    /// * `product_path` - Unique identifier to reference a specific product, also known as the product path ID.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .products
    ///         .retrieve(&"premium-laptop".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        product_path: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetProductsByPth, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("products/{}", product_path),
                None,
                None,
                options,
            )
            .await
    }

    /// Deletes a product with the given `product_path`.
    ///
    /// # Arguments
    ///
    /// * `product_path` - Unique identifier to reference a specific product, also known as the product path ID.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .products
    ///         .delete(&"premium-laptop".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        product_path: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteProductSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("products/{}", product_path),
                None,
                None,
                options,
            )
            .await
    }

    /// Preview estimated indirect taxes (VAT, GST, sales tax) for products before checkout.
    ///
    /// Returns per-item details:
    /// - `jurisdiction`, `taxType`, `taxRate`, `taxPercent`, `taxPrice`, and localized display amounts.
    ///
    /// Send requests as one or more country/currency groups:
    /// - U.S. groups: include `zip` at the **group level** to compute sales tax. If omitted, the response may return `taxRate: 0` and `taxPrice: 0`. ZIP is only supported at the group level.
    /// - Pricing:
    ///
    /// - Virtual/non-catalog items: `pricing.price` is required.
    /// - Catalog items: if `pricing.price` (or `price`) is provided, it overrides the catalog price for the preview.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .products
    ///         .preview_tax(
    ///             &TaxRequest {
    ///                 groups: vec![TaxGroup {
    ///                     country: "US".to_string(),
    ///                     currency: "USD".to_string(),
    ///                     zip: Some("35006".to_string()),
    ///                     items: vec![TaxGroupItem {
    ///                         product: "virtual-coaching".to_string(),
    ///                         pricing: Some(TaxGroupItemPricing {
    ///                             price: Some(299.0),
    ///                             ..Default::default()
    ///                         }),
    ///                         ..Default::default()
    ///                     }],
    ///                     ..Default::default()
    ///                 }],
    ///                 page: None,
    ///                 limit: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn preview_tax(
        &self,
        request: &TaxRequest,
        options: Option<RequestOptions>,
    ) -> Result<TaxResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "products/tax",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
