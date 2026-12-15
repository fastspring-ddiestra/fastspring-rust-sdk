use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod codes;
pub use codes::CodesClient;
pub struct CouponsClient {
    pub http_client: HttpClient,
    pub codes: CodesClient,
}

impl CouponsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            codes: CodesClient::new(config.clone())?,
        })
    }

    /// Returns an array of all coupon path identifiers.
    ///
    /// **Note:** Returns path identifiers only — not full coupon objects.
    /// Use `GET /coupons/{coupon_id}` to retrieve full details for a specific
    /// coupon. Expansion is not supported on this endpoint.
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
    ///     client.coupons.list(None).await;
    /// }
    /// ```
    pub async fn list(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ListCouponsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "coupons", None, None, options)
            .await
    }

    /// Creates a new coupon or updates an existing one. The operation is
    /// determined automatically based on whether the `coupon` path identifier
    /// already exists — no separate update endpoint is required.
    ///
    /// The `action` field in the response confirms which operation was
    /// performed: `coupon.create` or `coupon.update`.
    ///
    /// **Warning:** Including the `codes` array in an update request
    /// permanently replaces all existing codes. Omit the `codes` field to
    /// preserve existing codes.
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
    ///         .coupons
    ///         .create(
    ///             &CouponRequest {
    ///                 coupon: "summer-sale-2026".to_string(),
    ///                 order_level_discount: Some(true),
    ///                 discount: Some(DiscountConfig {
    ///                     r#type: Some(DiscountConfigType::Flat),
    ///                     amount: Some(DiscountConfigAmount {
    ///                         usd: Some(10.0),
    ///                         eur: Some(9.0),
    ///                         gbp: Some(8.0),
    ///                         ..Default::default()
    ///                     }),
    ///                     ..Default::default()
    ///                 }),
    ///                 reason: Some(CouponRequestReason {
    ///                     en: Some("Summer Sale — $10 off your order".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 limit: Some(500),
    ///                 available: Some(Availability {
    ///                     start: Some("2026-06-01".to_string()),
    ///                     end: Some("2026-08-31".to_string()),
    ///                     ..Default::default()
    ///                 }),
    ///                 codes: Some(vec!["SUMMER10".to_string()]),
    ///                 has_multi_discount: None,
    ///                 discounts: None,
    ///                 discount_period_count: None,
    ///                 apply_discount_immediately: None,
    ///                 combine: None,
    ///                 auto_select_discount: None,
    ///                 products: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CouponRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateCouponsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "coupons",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns full details for a specific coupon by its path identifier.
    ///
    /// # Arguments
    ///
    /// * `coupon_id` - The unique path identifier for the coupon.
    /// * `expand` - When `true`, expands product path identifiers to full product objects in the `products` array of the response.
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
    ///         .coupons
    ///         .retrieve(
    ///             &"summer-sale-2026".to_string(),
    ///             &CouponsRetrieveQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        coupon_id: &str,
        request: &CouponsRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CouponResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("coupons/{}", coupon_id),
                None,
                QueryBuilder::new()
                    .bool("expand", request.expand.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Adds new codes to an existing coupon. This operation is additive —
    /// existing codes are preserved and the new codes are appended.
    ///
    /// **Code handling**
    ///
    /// - **Case:** Codes are normalized to uppercase on storage. `summer10`
    /// and `SUMMER10` are treated as the same code.
    /// - **Duplicates:** Duplicate codes within a single request are
    /// accepted without error and echoed verbatim in the response, but
    /// storage silently dedupes to a single entry per unique
    /// (case-insensitive) code. Call
    /// `GET /coupons/{coupon_id}/codes` after a write to confirm the
    /// stored state.
    /// - **Format:** Codes must contain only alphanumeric characters,
    /// hyphens, and underscores. Spaces and other special characters
    /// are rejected.
    ///
    /// # Arguments
    ///
    /// * `coupon_id` - The unique path identifier for the coupon.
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
    ///         .coupons
    ///         .create_codes(
    ///             &"summer-sale-2026".to_string(),
    ///             &AddCodesRequest {
    ///                 codes: vec![
    ///                     "SUMMER10".to_string(),
    ///                     "SUMMER20".to_string(),
    ///                     "SUMMER30".to_string(),
    ///                 ],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_codes(
        &self,
        coupon_id: &str,
        request: &AddCodesRequest,
        options: Option<RequestOptions>,
    ) -> Result<AddCodesSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("coupons/{}", coupon_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Permanently deletes a coupon by its path identifier.
    ///
    /// **Warning:** A coupon cannot be deleted while it has active codes.
    /// Remove all codes first using `DELETE /coupons/{coupon_id}/codes`,
    /// then delete the coupon.
    ///
    /// # Arguments
    ///
    /// * `coupon_id` - The unique path identifier for the coupon.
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
    ///         .coupons
    ///         .delete(&"summer-sale-2026".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        coupon_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteCouponSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("coupons/{}", coupon_id),
                None,
                None,
                options,
            )
            .await
    }
}
