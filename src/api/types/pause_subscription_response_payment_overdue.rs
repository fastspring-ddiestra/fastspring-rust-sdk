pub use crate::prelude::*;

/// Details about overdue payment settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PauseSubscriptionResponsePaymentOverdue {
    /// Unit of the overdue payment interval (e.g., week, month).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Length of the overdue payment interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Total number of overdue payment intervals allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Number of overdue payment notifications already sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<i64>,
}

impl PauseSubscriptionResponsePaymentOverdue {
    pub fn builder() -> PauseSubscriptionResponsePaymentOverdueBuilder {
        <PauseSubscriptionResponsePaymentOverdueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseSubscriptionResponsePaymentOverdueBuilder {
    interval_unit: Option<String>,
    interval_length: Option<i64>,
    total: Option<i64>,
    sent: Option<i64>,
}

impl PauseSubscriptionResponsePaymentOverdueBuilder {
    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn sent(mut self, value: i64) -> Self {
        self.sent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PauseSubscriptionResponsePaymentOverdue`].
    pub fn build(self) -> Result<PauseSubscriptionResponsePaymentOverdue, BuildError> {
        Ok(PauseSubscriptionResponsePaymentOverdue {
            interval_unit: self.interval_unit,
            interval_length: self.interval_length,
            total: self.total,
            sent: self.sent,
        })
    }
}
