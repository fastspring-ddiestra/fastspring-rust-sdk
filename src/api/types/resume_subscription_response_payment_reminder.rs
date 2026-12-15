pub use crate::prelude::*;

/// Details about the payment reminder interval.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResumeSubscriptionResponsePaymentReminder {
    /// Unit of the payment reminder interval (e.g., week, month).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Length of the payment reminder interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl ResumeSubscriptionResponsePaymentReminder {
    pub fn builder() -> ResumeSubscriptionResponsePaymentReminderBuilder {
        <ResumeSubscriptionResponsePaymentReminderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeSubscriptionResponsePaymentReminderBuilder {
    interval_unit: Option<String>,
    interval_length: Option<i64>,
}

impl ResumeSubscriptionResponsePaymentReminderBuilder {
    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResumeSubscriptionResponsePaymentReminder`].
    pub fn build(self) -> Result<ResumeSubscriptionResponsePaymentReminder, BuildError> {
        Ok(ResumeSubscriptionResponsePaymentReminder {
            interval_unit: self.interval_unit,
            interval_length: self.interval_length,
        })
    }
}
