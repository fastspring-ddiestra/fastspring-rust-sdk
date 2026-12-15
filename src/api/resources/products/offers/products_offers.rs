use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct OffersClient {
    pub http_client: HttpClient,
}

impl OffersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Retrieves product offers based on a specific `product_path` and offer type.
    ///
    /// # Arguments
    ///
    /// * `product_path` - Unique identifier to reference a specific product, also known as the product path ID.
    /// * `type_` - A specific type of offer available for the product.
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
    ///         .offers
    ///         .retrieve(
    ///             &"basic-laptop".to_string(),
    ///             &ProductsOffersRetrieveQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        product_path: &str,
        request: &ProductsOffersRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAllOffersforProductByOfferTypeSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("products/offers/{}", product_path),
                None,
                QueryBuilder::new()
                    .serialize("type", request.r#type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates product offers or updates existing product offers.
    ///
    /// You can configure product offers to enhance the customer shopping experience by suggesting complementary or alternative products.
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
    ///     client.products.offers.create_or_update(&"premium-laptop".to_string(), &CreateorupdateProductOffersRequest {
    ///         products: Some(vec![CreateorupdateProductOffersRequestProductsItem {
    ///             product: Some("premium-keyboard".to_string()),
    ///             offers: Some(vec![CreateorupdateProductOffersRequestProductsItemOffersItem {
    ///                 r#type: Some(CreateorupdateProductOffersRequestProductsItemOffersItemType::CrossSell),
    ///                 display: Some(CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    ///                     en: Some("Discover our complementary products to maximize your results.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 items: Some(vec!["wireless-mouse".to_string(), "keyboard-cover".to_string()]),
    ///                 ..Default::default()
    ///             }, CreateorupdateProductOffersRequestProductsItemOffersItem {
    ///                 r#type: Some(CreateorupdateProductOffersRequestProductsItemOffersItemType::Addon),
    ///                 display: Some(CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    ///                     en: Some("Enhance your experience with additional features.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 items: Some(vec!["extra-storage".to_string()]),
    ///                 ..Default::default()
    ///             }, CreateorupdateProductOffersRequestProductsItemOffersItem {
    ///                 r#type: Some(CreateorupdateProductOffersRequestProductsItemOffersItemType::Upsell),
    ///                 display: Some(CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    ///                     en: Some("Upgrade to the premium version for more features.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 items: Some(vec!["premium-laptop".to_string()]),
    ///                 ..Default::default()
    ///             }, CreateorupdateProductOffersRequestProductsItemOffersItem {
    ///                 r#type: Some(CreateorupdateProductOffersRequestProductsItemOffersItemType::Downsell),
    ///                 display: Some(CreateorupdateProductOffersRequestProductsItemOffersItemDisplay {
    ///                     en: Some("Switch to a more affordable version of the product.".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 items: Some(vec!["basic-laptop".to_string()]),
    ///                 ..Default::default()
    ///             }]),
    ///             ..Default::default()
    ///         }]),
    ///         ..Default::default()
    ///     }, None).await;
    /// }
    /// ```
    pub async fn create_or_update(
        &self,
        product_path: &str,
        request: &CreateorupdateProductOffersRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProductOffersResponses, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("products/offers/{}", product_path),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
