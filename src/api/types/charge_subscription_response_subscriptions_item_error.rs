pub use crate::prelude::*;

/// Present only when `result` is `error`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionResponseSubscriptionsItemError {
    /// The decline reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The detailed decline reason.
    #[serde(rename = "reasonCodeMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code_message: Option<String>,
    /// Whether FastSpring will retry this charge later. `false` means it will not retry again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<bool>,
}

impl ChargeSubscriptionResponseSubscriptionsItemError {
    pub fn builder() -> ChargeSubscriptionResponseSubscriptionsItemErrorBuilder {
        <ChargeSubscriptionResponseSubscriptionsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionResponseSubscriptionsItemErrorBuilder {
    subscription: Option<String>,
    reason_code_message: Option<String>,
    retry: Option<bool>,
}

impl ChargeSubscriptionResponseSubscriptionsItemErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn reason_code_message(mut self, value: impl Into<String>) -> Self {
        self.reason_code_message = Some(value.into());
        self
    }

    pub fn retry(mut self, value: bool) -> Self {
        self.retry = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionResponseSubscriptionsItemError`].
    pub fn build(self) -> Result<ChargeSubscriptionResponseSubscriptionsItemError, BuildError> {
        Ok(ChargeSubscriptionResponseSubscriptionsItemError {
            subscription: self.subscription,
            reason_code_message: self.reason_code_message,
            retry: self.retry,
        })
    }
}
