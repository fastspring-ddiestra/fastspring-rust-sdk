pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateSubscriptionReportRequest {
    /// Filtering criteria for the subscription report, including date ranges, product filters, country codes, and segments.
    #[serde(default)]
    pub filter: GenerateSubscriptionReportRequestFilter,
    /// Columns to include in the subscription report:
    ///
    /// | Column                     | Description                                                                                                     |
    /// |----------------------------|-----------------------------------------------------------------------------------------------------------------|
    /// | `activations`             | Number of activations in the selected period.                                                                    |
    /// | `arr`                     | Cumulative Annual Run Rate until endDate.                                                                        |
    /// | `average_mrr`             | Cumulative Average MRR until endDate.                                                                            |
    /// | `buyer_email`             | Buyer’s email address.                                                                                           |
    /// | `buyer_id`                | Unique ID for the buyer.                                                                                         |
    /// | `cancellations`           | Number of cancellations in the selected period.                                                                  |
    /// | `chargeback_true_false`   | `true` if the order was charged back, `false` if successful.                                                     |
    /// | `churn_type`              | Churn type if canceled.                                                                                          |
    /// | `company_id`              | Seller's unique ID.                                                                                              |
    /// | `company_name`            | Seller's name.                                                                                                   |
    /// | `country_iso`             | 2-letter ISO country code.                                                                                       |
    /// | `country_name`            | English country name.                                                                                            |
    /// | `coupon`                  | The coupon code used.                                                                                            |
    /// | `customer_churn`          | Subscriber loss over prior 30 days / active customers 30 days ago.                                              |
    /// | `discount`                | Discount amount.                                                                                                 |
    /// | `driving_offer_type`      | e.g., cross-sell, upsell, bundle, addon, etc.                                                                    |
    /// | `driving_product_path`    | Parent product path.                                                                                             |
    /// | `lifetime_value`          | Average MRR / customer churn.                                                                                    |
    /// | `mrr`                     | Cumulative Monthly Recurring Revenue until endDate.                                                               |
    /// | `mrr_decrease`            | MRR decrease.                                                                                                    |
    /// | `mrr_downgrade`           | MRR from downgrades in the selected period.                                                                      |
    /// | `mrr_growth_rate`         | (current MRR - MRR 30 days ago) / (MRR 30 days ago).                                                              |
    /// | `mrr_increase`            | MRR increase in the selected period.                                                                             |
    /// | `mrr_paused`              | MRR from pauses in the selected period.                                                                          |
    /// | `mrr_resumed`             | MRR from resumes in the selected period.                                                                         |
    /// | `mrr_upgrade`             | MRR from upgrades in the selected period.                                                                        |
    /// | `new_subscribers`         | Number of new subscribers in the selected period.                                                                |
    /// | `occurred_date`           | Date of the subscription.                                                                                        |
    /// | `order_id`                | Order ID.                                                                                                        |
    /// | `product_display_name`    | Display name of the product.                                                                                     |
    /// | `product_id`              | Internal product ID.                                                                                             |
    /// | `product_name`            | Product name.                                                                                                    |
    /// | `product_path`            | Primary key for the product.                                                                                     |
    /// | `purchase_type`           | `first` or `recurring` (renewal).                                                                                |
    /// | `return_true_false`       | `true` if returned, `false` otherwise.                                                                           |
    /// | `revenue_churn`           | (MRR decrease) / (MRR 30 days ago).                                                                              |
    /// | `segment`                 | Group label for a product/country set.                                                                           |
    /// | `store_id`                | ID of the store.                                                                                                 |
    /// | `store_name`              | Name of the store.                                                                                               |
    /// | `subscriber_loss`         | Subscribers lost in the selected period.                                                                         |
    /// | `subscribers`             | Cumulative subscribers until endDate.                                                                            |
    /// | `subscription_id`         | Unique subscription identifier.                                                                                  |
    /// | `subscription_period`     | Length of the subscription.                                                                                      |
    /// | `subscription_period_end` | End date of the subscription period.                                                                             |
    /// | `subscription_period_start` | Start date of the subscription period.                                                                         |
    /// | `subscription_quantity`   | Subscription units from order creation.                                                                          |
    /// | `subscription_start_date` | The subscription’s start date.                                                                                   |
    /// | `subscription_status`     | The subscription status.                                                                                         |
    /// | `subscription_true_false` | `true` if subscription product, `false` for a one-time product.                                                  |
    /// | `subscriptions`           | Cumulative subscriptions until endDate.                                                                          |
    /// | `sync_date`               | The last sync date for the data.                                                                                 |
    /// | `transaction_currency`    | Currency of the order.                                                                                           |
    /// | `transaction_date`        | Date of the order.                                                                                               |
    /// | `transaction_day`         | Day-month of the transaction.                                                                                    |
    /// | `transaction_month`       | Month of the transaction.                                                                                        |
    /// | `transaction_time_utc`    | UTC time of the transaction.                                                                                     |
    /// | `transaction_year`        | Year of the transaction.                                                                                         |
    #[serde(rename = "reportColumns")]
    #[serde(default)]
    pub report_columns: Vec<String>,
    /// Fields used to group or aggregate the data:
    ///
    /// | Field                      | Description                                    |
    /// |----------------------------|------------------------------------------------|
    /// | `buyer_email`             | Buyer’s email address.                         |
    /// | `buyer_id`                | Unique ID for the buyer’s orders.             |
    /// | `company_id`              | The seller’s unique ID.                       |
    /// | `company_name`            | The seller’s name.                            |
    /// | `country_iso`             | 2-letter ISO country code.                    |
    /// | `country_name`            | English name for the country.                 |
    /// | `coupon`                  | The coupon code used.                         |
    /// | `chargeback_true_false`   | `true` if order charged back, `false` if not. |
    /// | `churn_type`              | Churn type when canceled.                     |
    /// | `discount`                | The discount amount.                          |
    /// | `driving_offer_type`      | e.g., cross-sell, upsell, addon, etc.         |
    /// | `driving_product_path`    | The parent product path.                      |
    /// | `occurred_date`           | The date of the subscription.                |
    /// | `order_id`                | The order ID.                                 |
    /// | `product_display_name`    | Display name of the product.                  |
    /// | `product_id`              | Internal product ID.                          |
    /// | `product_name`            | Product name.                                 |
    /// | `product_path`            | Primary product path.                         |
    /// | `purchase_type`           | `first` or `recurring` (renewal).            |
    /// | `return_true_false`       | `true` if returned, `false` otherwise.        |
    /// | `segment`                 | Groups products/countries with shared traits. |
    /// | `store_id`                | The store’s ID.                               |
    /// | `store_name`              | The store’s name.                             |
    /// | `subscription_id`         | Unique subscription identifier.              |
    /// | `subscription_period`     | The subscription length.                      |
    /// | `subscription_period_end` | End date of the subscription period.          |
    /// | `subscription_period_start`| Start date of the subscription period.       |
    /// | `subscription_start_date` | The subscription start date.                  |
    /// | `subscription_status`     | The subscription status.                      |
    /// | `subscription_true_false` | `true` if subscription product, `false` if not.|
    /// | `sync_date`               | Last sync date.                               |
    /// | `transaction_currency`    | The currency of the order.                    |
    /// | `transaction_date`        | The date of the order.                        |
    /// | `transaction_day`         | Day-month of the subscription transaction.    |
    /// | `transaction_month`       | Month of the transaction.                     |
    /// | `transaction_year`        | Year of the transaction.                      |
    #[serde(rename = "groupBy")]
    #[serde(default)]
    pub group_by: Vec<String>,
    /// Number of records to return per page.
    #[serde(rename = "pageCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_count: Option<i64>,
    /// Specifies the page number of results to be returned.
    #[serde(rename = "pageNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Indicates if the report generation was requested asynchronously.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#async: Option<bool>,
    /// List of emails to notify upon job completion.
    #[serde(rename = "notificationEmails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_emails: Option<Vec<String>>,
}

impl GenerateSubscriptionReportRequest {
    pub fn builder() -> GenerateSubscriptionReportRequestBuilder {
        <GenerateSubscriptionReportRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateSubscriptionReportRequestBuilder {
    filter: Option<GenerateSubscriptionReportRequestFilter>,
    report_columns: Option<Vec<String>>,
    group_by: Option<Vec<String>>,
    page_count: Option<i64>,
    page_number: Option<i64>,
    r#async: Option<bool>,
    notification_emails: Option<Vec<String>>,
}

impl GenerateSubscriptionReportRequestBuilder {
    pub fn filter(mut self, value: GenerateSubscriptionReportRequestFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn report_columns(mut self, value: Vec<String>) -> Self {
        self.report_columns = Some(value);
        self
    }

    pub fn group_by(mut self, value: Vec<String>) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn page_count(mut self, value: i64) -> Self {
        self.page_count = Some(value);
        self
    }

    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }

    pub fn r#async(mut self, value: bool) -> Self {
        self.r#async = Some(value);
        self
    }

    pub fn notification_emails(mut self, value: Vec<String>) -> Self {
        self.notification_emails = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerateSubscriptionReportRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](GenerateSubscriptionReportRequestBuilder::filter)
    /// - [`report_columns`](GenerateSubscriptionReportRequestBuilder::report_columns)
    /// - [`group_by`](GenerateSubscriptionReportRequestBuilder::group_by)
    pub fn build(self) -> Result<GenerateSubscriptionReportRequest, BuildError> {
        Ok(GenerateSubscriptionReportRequest {
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
            report_columns: self
                .report_columns
                .ok_or_else(|| BuildError::missing_field("report_columns"))?,
            group_by: self
                .group_by
                .ok_or_else(|| BuildError::missing_field("group_by"))?,
            page_count: self.page_count,
            page_number: self.page_number,
            r#async: self.r#async,
            notification_emails: self.notification_emails,
        })
    }
}
