pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItem {
    /// The product path of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The quantity of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Pricing details of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItem {
    pub fn builder() -> EstimateSubscriptionSuccessResponseProposedPlanAddonsItemBuilder {
        <EstimateSubscriptionSuccessResponseProposedPlanAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseProposedPlanAddonsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    pricing: Option<EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing>,
}

impl EstimateSubscriptionSuccessResponseProposedPlanAddonsItemBuilder {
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
        value: EstimateSubscriptionSuccessResponseProposedPlanAddonsItemPricing,
    ) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponseProposedPlanAddonsItem`].
    pub fn build(
        self,
    ) -> Result<EstimateSubscriptionSuccessResponseProposedPlanAddonsItem, BuildError> {
        Ok(EstimateSubscriptionSuccessResponseProposedPlanAddonsItem {
            product: self.product,
            quantity: self.quantity,
            pricing: self.pricing,
        })
    }
}
