pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostSubscriptionSyncResponseReportItem {
    /// Cumulative Annual Run Rate until the endDate selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub arr: Option<f64>,
    /// Cumulative number of subscriptions until the endDate selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscriptions: Option<f64>,
    /// Subscribers lost in the selected period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscriber_loss: Option<f64>,
    /// Sum of subscriber loss over the prior 30 days divided by the active customers 30 days ago.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub customer_churn: Option<f64>,
    /// Cumulative number of subscribers until the endDate selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscribers: Option<f64>,
    /// (MRR for the current day - MRR 30 days ago)/ MRR 30 days ago.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub mrr_growth_rate: Option<f64>,
    /// New subscribers in the selected period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub new_subscribers: Option<f64>,
    /// Cumulative Average Monthly Recurring Revenue until the endDate selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub average_mrr: Option<f64>,
    /// Cumulative Monthly Recurring Revenue until the endDate selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub mrr: Option<f64>,
    /// The product name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Date of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_date: Option<String>,
    /// Number of cancellations in the selected period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellations: Option<i64>,
    /// Sum of MRR decrease over the prior 30 days divided by the MRR 30 days ago.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub revenue_churn: Option<f64>,
    /// The AVG MRR divided by the customer churn (percentage).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub lifetime_value: Option<f64>,
    /// MRR decrease in the selected period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub mrr_decrease: Option<f64>,
    /// MRR increase in the selected period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub mrr_increase: Option<f64>,
    /// An identifier for the store or site associated with the quote/report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// The country name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_name: Option<String>,
    /// Number of activations in the selected period of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub activations: Option<f64>,
}

impl PostSubscriptionSyncResponseReportItem {
    pub fn builder() -> PostSubscriptionSyncResponseReportItemBuilder {
        <PostSubscriptionSyncResponseReportItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostSubscriptionSyncResponseReportItemBuilder {
    arr: Option<f64>,
    subscriptions: Option<f64>,
    subscriber_loss: Option<f64>,
    customer_churn: Option<f64>,
    subscribers: Option<f64>,
    mrr_growth_rate: Option<f64>,
    new_subscribers: Option<f64>,
    average_mrr: Option<f64>,
    mrr: Option<f64>,
    product_name: Option<String>,
    occurred_date: Option<String>,
    cancellations: Option<i64>,
    revenue_churn: Option<f64>,
    lifetime_value: Option<f64>,
    mrr_decrease: Option<f64>,
    mrr_increase: Option<f64>,
    site_id: Option<String>,
    country_name: Option<String>,
    activations: Option<f64>,
}

impl PostSubscriptionSyncResponseReportItemBuilder {
    pub fn arr(mut self, value: f64) -> Self {
        self.arr = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: f64) -> Self {
        self.subscriptions = Some(value);
        self
    }

    pub fn subscriber_loss(mut self, value: f64) -> Self {
        self.subscriber_loss = Some(value);
        self
    }

    pub fn customer_churn(mut self, value: f64) -> Self {
        self.customer_churn = Some(value);
        self
    }

    pub fn subscribers(mut self, value: f64) -> Self {
        self.subscribers = Some(value);
        self
    }

    pub fn mrr_growth_rate(mut self, value: f64) -> Self {
        self.mrr_growth_rate = Some(value);
        self
    }

    pub fn new_subscribers(mut self, value: f64) -> Self {
        self.new_subscribers = Some(value);
        self
    }

    pub fn average_mrr(mut self, value: f64) -> Self {
        self.average_mrr = Some(value);
        self
    }

    pub fn mrr(mut self, value: f64) -> Self {
        self.mrr = Some(value);
        self
    }

    pub fn product_name(mut self, value: impl Into<String>) -> Self {
        self.product_name = Some(value.into());
        self
    }

    pub fn occurred_date(mut self, value: impl Into<String>) -> Self {
        self.occurred_date = Some(value.into());
        self
    }

    pub fn cancellations(mut self, value: i64) -> Self {
        self.cancellations = Some(value);
        self
    }

    pub fn revenue_churn(mut self, value: f64) -> Self {
        self.revenue_churn = Some(value);
        self
    }

    pub fn lifetime_value(mut self, value: f64) -> Self {
        self.lifetime_value = Some(value);
        self
    }

    pub fn mrr_decrease(mut self, value: f64) -> Self {
        self.mrr_decrease = Some(value);
        self
    }

    pub fn mrr_increase(mut self, value: f64) -> Self {
        self.mrr_increase = Some(value);
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
        self
    }

    pub fn country_name(mut self, value: impl Into<String>) -> Self {
        self.country_name = Some(value.into());
        self
    }

    pub fn activations(mut self, value: f64) -> Self {
        self.activations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostSubscriptionSyncResponseReportItem`].
    pub fn build(self) -> Result<PostSubscriptionSyncResponseReportItem, BuildError> {
        Ok(PostSubscriptionSyncResponseReportItem {
            arr: self.arr,
            subscriptions: self.subscriptions,
            subscriber_loss: self.subscriber_loss,
            customer_churn: self.customer_churn,
            subscribers: self.subscribers,
            mrr_growth_rate: self.mrr_growth_rate,
            new_subscribers: self.new_subscribers,
            average_mrr: self.average_mrr,
            mrr: self.mrr,
            product_name: self.product_name,
            occurred_date: self.occurred_date,
            cancellations: self.cancellations,
            revenue_churn: self.revenue_churn,
            lifetime_value: self.lifetime_value,
            mrr_decrease: self.mrr_decrease,
            mrr_increase: self.mrr_increase,
            site_id: self.site_id,
            country_name: self.country_name,
            activations: self.activations,
        })
    }
}
