pub use crate::prelude::*;

/// Cancellation details for the product pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemPricingCancellation {
    /// The cancellation interval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<GetProductsByPthProductsItemPricingCancellationInterval>,
    /// Length of the cancellation interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl GetProductsByPthProductsItemPricingCancellation {
    pub fn builder() -> GetProductsByPthProductsItemPricingCancellationBuilder {
        <GetProductsByPthProductsItemPricingCancellationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingCancellationBuilder {
    interval: Option<GetProductsByPthProductsItemPricingCancellationInterval>,
    interval_length: Option<i64>,
}

impl GetProductsByPthProductsItemPricingCancellationBuilder {
    pub fn interval(
        mut self,
        value: GetProductsByPthProductsItemPricingCancellationInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingCancellation`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricingCancellation, BuildError> {
        Ok(GetProductsByPthProductsItemPricingCancellation {
            interval: self.interval,
            interval_length: self.interval_length,
        })
    }
}
