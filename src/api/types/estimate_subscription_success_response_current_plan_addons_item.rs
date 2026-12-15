pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItem {
    /// The product path of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The quantity of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Pricing details of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItem {
    pub fn builder() -> EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemBuilder {
        <EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    pricing: Option<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing>,
}

impl EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn pricing(
        mut self,
        value: EstimateSubscriptionSuccessResponseCurrentPlanAddonsItemPricing,
    ) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseCurrentPlanAddonsItem`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseCurrentPlanAddonsItem, BuildError> {
        Ok(EstimateSubscriptionSuccessResponseCurrentPlanAddonsItem {
            product: self.product,
            quantity: self.quantity,
            pricing: self.pricing,
        })
    }
}
