pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequestAddonsItem {
    /// Product identifier for the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Price override or discount for the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<EstimateSubscriptionsRequestAddonsItemPricing>,
}

impl EstimateSubscriptionsRequestAddonsItem {
    pub fn builder() -> EstimateSubscriptionsRequestAddonsItemBuilder {
        <EstimateSubscriptionsRequestAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestAddonsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    pricing: Option<EstimateSubscriptionsRequestAddonsItemPricing>,
}

impl EstimateSubscriptionsRequestAddonsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn pricing(mut self, value: EstimateSubscriptionsRequestAddonsItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequestAddonsItem`].
    pub fn build(self) -> Result<EstimateSubscriptionsRequestAddonsItem, BuildError> {
        Ok(EstimateSubscriptionsRequestAddonsItem {
            product: self.product,
            quantity: self.quantity,
            pricing: self.pricing,
        })
    }
}
