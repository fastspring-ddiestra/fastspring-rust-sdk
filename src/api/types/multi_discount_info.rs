pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MultiDiscountInfo {
    /// Indicates whether this coupon uses a multi-tier discount configuration.
    #[serde(rename = "hasMultipleDiscounts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_multiple_discounts: Option<bool>,
    /// Array of multi-tier discount configurations. Populated only when `hasMultipleDiscounts` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounts: Option<Vec<MultiDiscountTier>>,
}

impl MultiDiscountInfo {
    pub fn builder() -> MultiDiscountInfoBuilder {
        <MultiDiscountInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiDiscountInfoBuilder {
    has_multiple_discounts: Option<bool>,
    discounts: Option<Vec<MultiDiscountTier>>,
}

impl MultiDiscountInfoBuilder {
    pub fn has_multiple_discounts(mut self, value: bool) -> Self {
        self.has_multiple_discounts = Some(value);
        self
    }

    pub fn discounts(mut self, value: Vec<MultiDiscountTier>) -> Self {
        self.discounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MultiDiscountInfo`].
    pub fn build(self) -> Result<MultiDiscountInfo, BuildError> {
        Ok(MultiDiscountInfo {
            has_multiple_discounts: self.has_multiple_discounts,
            discounts: self.discounts,
        })
    }
}
