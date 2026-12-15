use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod coterm;
pub use coterm::CotermClient;
pub mod proforma_invoice;
pub use proforma_invoice::ProformaInvoiceClient;
pub mod cancel_survey;
pub use cancel_survey::CancelSurveyClient;
pub struct SubscriptionsClient {
    pub http_client: HttpClient,
    pub coterm: CotermClient,
    pub proforma_invoice: ProformaInvoiceClient,
    pub cancel_survey: CancelSurveyClient,
}

impl SubscriptionsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            coterm: CotermClient::new(config.clone())?,
            proforma_invoice: ProformaInvoiceClient::new(config.clone())?,
            cancel_survey: CancelSurveyClient::new(config.clone())?,
        })
    }

    /// Returns a list of all subscription IDs.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Filter subscriptions by the associated account ID.
    /// * `begin` - Specify the beginning of a date range in yyyy-mm-dd format.
    /// * `end` - Specify the end of a date range in yyyy-mm-dd format.
    /// * `event` - Specify the event type to filter results. Valid values include `canceled`, `charged`, `created`, `deactivated`, `trialended`, or `trialstarted`.
    ///
    /// Must be used with the `begin` and `end` parameters.
    /// * `products` - Filter subscriptions by specific product IDs.
    /// * `scope` - Specify the scope to filter by `test` or `live` subscriptions. If not provided, both live and test subscriptions are returned by default.
    /// * `status` - Specify the subscription status to filter results. Valid values include `active`, `canceled`, `deactivated`, `overdue`, or `trial`.
    /// * `page` - Specify the page number of results to retrieve. Defaults to 1 if not provided.
    /// * `limit` - Specify the maximum number of results per page. Defaults to 50 if not provided.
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
    ///         .subscriptions
    ///         .list(
    ///             &SubscriptionsListQueryRequest {
    ///                 account_id: Some("abCdE1FGH2Hij3KLMnOpqR".to_string()),
    ///                 begin: Some("2025-01-01".to_string()),
    ///                 end: Some("2025-12-31".to_string()),
    ///                 products: Some("product-12345".to_string()),
    ///                 page: Some(1),
    ///                 limit: Some(50),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &SubscriptionsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAllSubscriptionsInstancesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "subscriptions",
                None,
                QueryBuilder::new()
                    .string("accountId", request.account_id.clone())
                    .string("begin", request.begin.clone())
                    .string("end", request.end.clone())
                    .serialize("event", request.event.clone())
                    .string("products", request.products.clone())
                    .serialize("scope", request.scope.clone())
                    .serialize("status", request.status.clone())
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Updates active subscriptions, including product changes, discounts, add-ons, renewal settings, and more.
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
    ///         .subscriptions
    ///         .update(
    ///             &UpdateSubscriptionsRequest {
    ///                 subscriptions: vec![UpdateSubscriptionsRequestSubscriptionsItem {
    ///                     subscription: "aBCDE12fGH3iJkL4mNOpqr".to_string(),
    ///                     product: Some("new-monthly-subscription".to_string()),
    ///                     quantity: Some(1),
    ///                     coupons: Some(vec!["coupon_code".to_string()]),
    ///                     prorate: Some(true),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &UpdateSubscriptionsRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generates a preview of the estimated charges, credits, or refunds for a subscription before making any changes.
    ///
    /// This endpoint returns a prorated estimate for only one subscription per request.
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
    ///         .subscriptions
    ///         .estimate(
    ///             &EstimateSubscriptionsRequest {
    ///                 subscription: "aBCDE12fGH3iJkL4mNOpqr".to_string(),
    ///                 product: Some("hulu".to_string()),
    ///                 quantity: Some(1),
    ///                 pricing: Some(EstimateSubscriptionsRequestPricing {
    ///                     price: Some(EstimateSubscriptionsRequestPricingPrice {
    ///                         usd: Some(50.0),
    ///                         eur: Some(45.0),
    ///                         ..Default::default()
    ///                     }),
    ///                     ..Default::default()
    ///                 }),
    ///                 addons: Some(vec![EstimateSubscriptionsRequestAddonsItem {
    ///                     product: Some("extra-storage".to_string()),
    ///                     quantity: Some(2),
    ///                     pricing: Some(EstimateSubscriptionsRequestAddonsItemPricing {
    ///                         price: Some(EstimateSubscriptionsRequestAddonsItemPricingPrice {
    ///                             usd: Some(5.0),
    ///                             eur: Some(4.5),
    ///                             ..Default::default()
    ///                         }),
    ///                         ..Default::default()
    ///                     }),
    ///                     ..Default::default()
    ///                 }]),
    ///                 prorate: Some(true),
    ///                 coupons: Some(vec!["20AMOFF".to_string()]),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn estimate(
        &self,
        request: &EstimateSubscriptionsRequest,
        options: Option<RequestOptions>,
    ) -> Result<EstimateSubscriptionSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/estimate",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Transfers up to 20 subscriptions from a source account to a target account within the same `siteId`.
    ///
    ///
    /// - `sourceAccountId` and `targetAccountId` (if provided) must reference the same `siteId`.
    /// - A maximum of 20 subscriptions can be transferred per request.
    ///
    ///
    /// In the “Try It!” panel, open the **EXAMPLES** dropdown to select a request example:
    ///
    ///
    /// | **Request example**             | **When to use it**                                                                                          |
    /// | ---------------------------- | ---------------------------------------------------------------------------------------------------------- |
    /// | New Account Transfer     | Create a new target account **and** transfer subscriptions in one call.                                     |
    /// | Existing Account Transfer | Transfer subscriptions to an **existing** target account.                                                  |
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
    ///         .subscriptions
    ///         .transfer(
    ///             &TransferSubscriptionsRequest {
    ///                 initiated_by: "first.last@domain.com".to_string(),
    ///                 source_account_id: "aAB0cdefGHiJkL0m8n8OpQ".to_string(),
    ///                 target_account: TransferSubscriptionsRequestTargetAccount {
    ///                     email: "first.last@domain.com".to_string(),
    ///                     account: TransferSubscriptionsRequestTargetAccountAccount {
    ///                         first_name: Some("First".to_string()),
    ///                         last_name: Some("Last".to_string()),
    ///                         company: Some("Company Name".to_string()),
    ///                         phone: Some("555-555-5555".to_string()),
    ///                         language: Some("en".to_string()),
    ///                         address: TransferSubscriptionsRequestTargetAccountAccountAddress {
    ///                             line1: Some("123 Main Street".to_string()),
    ///                             city: Some("Santa Barbara".to_string()),
    ///                             region: Some("US-CA".to_string()),
    ///                             country: Some("US".to_string()),
    ///                             postal_code: Some("93101".to_string()),
    ///                             ..Default::default()
    ///                         },
    ///                         ..Default::default()
    ///                     },
    ///                     ..Default::default()
    ///                 },
    ///                 subscriptions: vec![
    ///                     "1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///                     "12cDfgHIjKLmNOPqRs_tUV".to_string(),
    ///                 ],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn transfer(
        &self,
        request: &TransferSubscriptionsRequest,
        options: Option<RequestOptions>,
    ) -> Result<TransferSubscriptionSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/transfer",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the details of a subscription with the given `subscription_id`.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
    /// * `account_id` - Filter subscriptions by the associated account ID.
    /// * `begin` - Specify the beginning of a date range in yyyy-mm-dd format.
    /// * `end` - Specify the end of a date range in yyyy-mm-dd format.
    /// * `event` - Specify the event type to filter results. Valid values include `canceled`, `charged`, `created`, `deactivated`, `trialended`, or `trialstarted`.
    /// Must be used with the `begin` and `end` parameters.
    /// * `products` - Filter subscriptions by specific product IDs. Use commas to separate multiple values.
    /// * `scope` - Specify the scope to filter by `test` or `live` subscriptions. If not provided, both live and test subscriptions are returned by default.
    /// * `status` - Specify the subscription status to filter results. Valid values include `active`, `canceled`, `deactivated`, `overdue`, or `trial`.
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
    ///         .subscriptions
    ///         .retrieve(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &SubscriptionsRetrieveQueryRequest {
    ///                 account_id: Some("abCdE1FGH2Hij3KLMnOpqR".to_string()),
    ///                 begin: Some("2025-01-01".to_string()),
    ///                 end: Some("2025-12-31".to_string()),
    ///                 products: Some("product-12345".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        subscription_id: &str,
        request: &SubscriptionsRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetASubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/{}", subscription_id),
                None,
                QueryBuilder::new()
                    .string("accountId", request.account_id.clone())
                    .string("begin", request.begin.clone())
                    .string("end", request.end.clone())
                    .serialize("event", request.event.clone())
                    .string("products", request.products.clone())
                    .serialize("scope", request.scope.clone())
                    .serialize("status", request.status.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Cancels an active subscription with the given `subscription_id`.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
    /// * `billing_period` - Defines when the subscription cancellation should occur:
    ///
    /// - **Default (End of billing period)**: `1` - Cancels the subscription at the end of the current billing period.
    /// - **Immediate Cancellation**: `0` - Cancels the subscription immediately.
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
    ///         .subscriptions
    ///         .cancel(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &CancelQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn cancel(
        &self,
        subscription_id: &str,
        request: &CancelQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CancelSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("subscriptions/{}", subscription_id),
                None,
                QueryBuilder::new()
                    .int("billingPeriod", request.billing_period.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns an array of order objects associated with the given `subscription_id`.
    ///
    /// Each order object provides detailed information about transactions related to the subscription, including:
    /// - **Original Order**: The initial purchase associated with the subscription.
    /// - **Rebills**: Recurring transactions for subscription renewals.
    /// - **Prorations and Edits**: Transactions related to prorated adjustments or subscription changes.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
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
    ///         .subscriptions
    ///         .list_entries(&"1abc2DE_FGhIjKLm3NoPQR".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn list_entries(
        &self,
        subscription_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SubscriptionEntriesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/{}/entries", subscription_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Charges a customer for their [managed subscription](https://developer.fastspring.com/docs/managed-subscriptions-and-usage-based-billing).
    ///
    /// This API processes charges immediately and sends notifications to the customer. It is used for managed subscriptions that rely on seller actions for charges, reminders, and deactivation, with no internal subscription date tracking.
    ///
    /// For large rebill volumes (e.g., January 1st annual renewals), we recommend to divide workloads into batches and call the endpoint sequentially, waiting for each batch to complete.Partial failures in a batch are detailed in the response for each subscription.
    ///
    /// **Note:** Routine payment failures (e.g., insufficient funds, soft decline) are now returned with a `200` status instead of `400`. The per-subscription `result` field indicates whether that subscription succeeded or failed; see the `error` object for failure details. `400` is now reserved for requests that were rejected outright — a hard decline blocking retry until the payment method is updated, or a subscription that has exceeded its max retry limit.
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
    ///         .subscriptions
    ///         .rebill(
    ///             &ChargeSubscriptionRequest {
    ///                 subscriptions: vec![ChargeSubscriptionRequestSubscriptionsItem {
    ///                     subscription: "subscription-id".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn rebill(
        &self,
        request: &ChargeSubscriptionRequest,
        options: Option<RequestOptions>,
    ) -> Result<ChargeSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/charge",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Pauses a subscription with the given `subscription_id`.
    ///
    /// The subscription pauses on the next billing cycle date and transitions to a "paused" status instead of charging the customer.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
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
    ///         .subscriptions
    ///         .pause(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &PauseSubscriptionRequest {
    ///                 pause_period_count: 2,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn pause(
        &self,
        subscription_id: &str,
        request: &PauseSubscriptionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PauseSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/{}/pause", subscription_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Resumes a subscription that has been scheduled for a pause.
    ///
    /// If you cancel an upcoming pause, FastSpring will immediately charge the customer and start a new billing cycle.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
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
    ///         .subscriptions
    ///         .resume(&"1abc2DE_FGhIjKLm3NoPQR".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn resume(
        &self,
        subscription_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ResumeSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/{}/resume", subscription_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Creates a session that allows a buyer to reactivate a trial subscription and convert it to a paid subscription.
    ///
    /// **Preconditions:**
    ///
    /// - The subscription is a trial without any payment method added.
    /// - The subscription was deactivated because the trial period ended without a payment method being added.
    /// - The subscription conversion period is still active.
    /// - Conversion is enabled for the subscription.
    /// - The reactivation request is made within the allowed conversion period: Deactivation date + conversion days <= API call date.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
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
    ///         .subscriptions
    ///         .convert(&"1abc2DE_FGhIjKLm3NoPQR".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn convert(
        &self,
        subscription_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConvertExpiredTrialWithoutPaymentMethodResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/{}/convert", subscription_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns an array of subscription plan change history entries, detailing what changed, when the change occurred, and how it was modified.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
    /// * `scope` - Specify the item type to filter results. Valid values include `base_plan` and `add_on`.
    /// * `order` - Specify the sort order of the results. Valid values include `increasing` and `decreasing`. The default value is `decreasing`.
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
    ///         .subscriptions
    ///         .list_history(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &ListHistoryQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_history(
        &self,
        subscription_id: &str,
        request: &ListHistoryQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SubscriptionHistoryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/{}/history", subscription_id),
                None,
                QueryBuilder::new()
                    .serialize("scope", request.scope.clone())
                    .serialize("order", request.order.clone())
                    .build(),
                options,
            )
            .await
    }
}
