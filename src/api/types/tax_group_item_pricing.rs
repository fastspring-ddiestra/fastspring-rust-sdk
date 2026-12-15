pub use crate::prelude::*;

/// Pricing container for overrides and virtual/non-catalog items.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxGroupItemPricing {
    /// Unit price in the group currency. Required for non-catalog products.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
}

impl TaxGroupItemPricing {
    pub fn builder() -> TaxGroupItemPricingBuilder {
        <TaxGroupItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxGroupItemPricingBuilder {
    price: Option<f64>,
}

impl TaxGroupItemPricingBuilder {
    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxGroupItemPricing`].
    pub fn build(self) -> Result<TaxGroupItemPricing, BuildError> {
        Ok(TaxGroupItemPricing { price: self.price })
    }
}
