pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItem {
    /// Add-on product path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the add-on product. Set to 0 to remove the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Pricing details for the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItem {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemAddonsItemBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemAddonsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    pricing: Option<UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemAddonsItemBuilder {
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
        value: UpdateSubscriptionsRequestSubscriptionsItemAddonsItemPricing,
    ) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItemAddonsItem`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionsRequestSubscriptionsItemAddonsItem, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItemAddonsItem {
            product: self.product,
            quantity: self.quantity,
            pricing: self.pricing,
        })
    }
}
