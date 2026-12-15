pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxGroupItem {
    /// Product identifier (may be a catalog path or a virtual/non-catalog name).
    #[serde(default)]
    pub product: String,
    /// Pricing container for overrides and virtual/non-catalog items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<TaxGroupItemPricing>,
}

impl TaxGroupItem {
    pub fn builder() -> TaxGroupItemBuilder {
        <TaxGroupItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxGroupItemBuilder {
    product: Option<String>,
    pricing: Option<TaxGroupItemPricing>,
}

impl TaxGroupItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn pricing(mut self, value: TaxGroupItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxGroupItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product`](TaxGroupItemBuilder::product)
    pub fn build(self) -> Result<TaxGroupItem, BuildError> {
        Ok(TaxGroupItem {
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            pricing: self.pricing,
        })
    }
}
