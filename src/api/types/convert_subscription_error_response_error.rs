pub use crate::prelude::*;

/// Details about the error encountered.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertSubscriptionErrorResponseError {
    /// Why the subscription couldn't be converted.
    #[serde(rename = "subscription.convert")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_convert: Option<String>,
}

impl ConvertSubscriptionErrorResponseError {
    pub fn builder() -> ConvertSubscriptionErrorResponseErrorBuilder {
        <ConvertSubscriptionErrorResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertSubscriptionErrorResponseErrorBuilder {
    subscription_convert: Option<String>,
}

impl ConvertSubscriptionErrorResponseErrorBuilder {
    pub fn subscription_convert(mut self, value: impl Into<String>) -> Self {
        self.subscription_convert = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConvertSubscriptionErrorResponseError`].
    pub fn build(self) -> Result<ConvertSubscriptionErrorResponseError, BuildError> {
        Ok(ConvertSubscriptionErrorResponseError {
            subscription_convert: self.subscription_convert,
        })
    }
}
