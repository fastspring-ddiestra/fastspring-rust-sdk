pub use crate::prelude::*;

/// Settings related to subscription cancellation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResumeSubscriptionResponseCancellationSetting {
    /// Type of cancellation setting (e.g., AFTER_LAST_NOTIFICATION).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation: Option<String>,
    /// Unit of the cancellation interval (e.g., week, month).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Length of the cancellation interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl ResumeSubscriptionResponseCancellationSetting {
    pub fn builder() -> ResumeSubscriptionResponseCancellationSettingBuilder {
        <ResumeSubscriptionResponseCancellationSettingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeSubscriptionResponseCancellationSettingBuilder {
    cancellation: Option<String>,
    interval_unit: Option<String>,
    interval_length: Option<i64>,
}

impl ResumeSubscriptionResponseCancellationSettingBuilder {
    pub fn cancellation(mut self, value: impl Into<String>) -> Self {
        self.cancellation = Some(value.into());
        self
    }

    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResumeSubscriptionResponseCancellationSetting`].
    pub fn build(self) -> Result<ResumeSubscriptionResponseCancellationSetting, BuildError> {
        Ok(ResumeSubscriptionResponseCancellationSetting {
            cancellation: self.cancellation,
            interval_unit: self.interval_unit,
            interval_length: self.interval_length,
        })
    }
}
