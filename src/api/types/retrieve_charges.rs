pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RetrieveCharges {
    /// Three-letter currency code (<a href="https://en.wikipedia.org/wiki/ISO_4217">ISO 4217</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Total after discounts and taxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Three-letter currency code (<a href="https://en.wikipedia.org/wiki/ISO_4217">ISO 4217</a>).
    #[serde(rename = "payoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_currency: Option<String>,
    /// Total after discounts and taxes.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// The status of the charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RetrieveChargesStatus>,
    /// The order ID associated with this charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// The order reference associated with this charge.
    #[serde(rename = "orderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_reference: Option<String>,
    /// The subscription ID associated with this charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The timestamp when this charge happened (Unix).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// The timestamp when this charge happened (Unix).
    #[serde(rename = "timestampValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_value: Option<i64>,
    /// The timestamp when this charge happened (Unix seconds).
    #[serde(rename = "timestampInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_in_seconds: Option<i64>,
    /// The timestamp when this charge happened (MM/DD/YY).
    #[serde(rename = "timestampDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_display: Option<String>,
    /// The timestamp when this charge happened (<a href="https://www.iso.org/iso-8601-date-and-time-format.html">ISO 8601</a>).
    #[serde(rename = "timestampDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_display_iso8601: Option<String>,
}

impl RetrieveCharges {
    pub fn builder() -> RetrieveChargesBuilder {
        <RetrieveChargesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveChargesBuilder {
    currency: Option<String>,
    total: Option<f64>,
    payout_currency: Option<String>,
    total_in_payout_currency: Option<f64>,
    status: Option<RetrieveChargesStatus>,
    order: Option<String>,
    order_reference: Option<String>,
    subscription: Option<String>,
    timestamp: Option<i64>,
    timestamp_value: Option<i64>,
    timestamp_in_seconds: Option<i64>,
    timestamp_display: Option<String>,
    timestamp_display_iso8601: Option<String>,
}

impl RetrieveChargesBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn payout_currency(mut self, value: impl Into<String>) -> Self {
        self.payout_currency = Some(value.into());
        self
    }

    pub fn total_in_payout_currency(mut self, value: f64) -> Self {
        self.total_in_payout_currency = Some(value);
        self
    }

    pub fn status(mut self, value: RetrieveChargesStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn order_reference(mut self, value: impl Into<String>) -> Self {
        self.order_reference = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_value(mut self, value: i64) -> Self {
        self.timestamp_value = Some(value);
        self
    }

    pub fn timestamp_in_seconds(mut self, value: i64) -> Self {
        self.timestamp_in_seconds = Some(value);
        self
    }

    pub fn timestamp_display(mut self, value: impl Into<String>) -> Self {
        self.timestamp_display = Some(value.into());
        self
    }

    pub fn timestamp_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.timestamp_display_iso8601 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCharges`].
    pub fn build(self) -> Result<RetrieveCharges, BuildError> {
        Ok(RetrieveCharges {
            currency: self.currency,
            total: self.total,
            payout_currency: self.payout_currency,
            total_in_payout_currency: self.total_in_payout_currency,
            status: self.status,
            order: self.order,
            order_reference: self.order_reference,
            subscription: self.subscription,
            timestamp: self.timestamp,
            timestamp_value: self.timestamp_value,
            timestamp_in_seconds: self.timestamp_in_seconds,
            timestamp_display: self.timestamp_display,
            timestamp_display_iso8601: self.timestamp_display_iso8601,
        })
    }
}
