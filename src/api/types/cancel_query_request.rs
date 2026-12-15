pub use crate::prelude::*;

/// Query parameters for cancel
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelQueryRequest {
    /// Defines when the subscription cancellation should occur:
    ///
    /// - **Default (End of billing period)**: `1` - Cancels the subscription at the end of the current billing period.
    /// - **Immediate Cancellation**: `0` - Cancels the subscription immediately.
    #[serde(rename = "billingPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_period: Option<i64>,
}

impl CancelQueryRequest {
    pub fn builder() -> CancelQueryRequestBuilder {
        <CancelQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelQueryRequestBuilder {
    billing_period: Option<i64>,
}

impl CancelQueryRequestBuilder {
    pub fn billing_period(mut self, value: i64) -> Self {
        self.billing_period = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelQueryRequest`].
    pub fn build(self) -> Result<CancelQueryRequest, BuildError> {
        Ok(CancelQueryRequest {
            billing_period: self.billing_period,
        })
    }
}
