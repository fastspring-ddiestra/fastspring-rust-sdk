pub use crate::prelude::*;

/// Cancellation details for the product pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingCancellation {
    /// The cancellation interval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<CreateoneormorenewproductsRequestProductsItemPricingCancellationInterval>,
    /// Length of the cancellation interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingCancellation {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemPricingCancellationBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingCancellationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingCancellationBuilder {
    interval: Option<CreateoneormorenewproductsRequestProductsItemPricingCancellationInterval>,
    interval_length: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingCancellationBuilder {
    pub fn interval(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingCancellationInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingCancellation`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingCancellation, BuildError> {
        Ok(
            CreateoneormorenewproductsRequestProductsItemPricingCancellation {
                interval: self.interval,
                interval_length: self.interval_length,
            },
        )
    }
}
