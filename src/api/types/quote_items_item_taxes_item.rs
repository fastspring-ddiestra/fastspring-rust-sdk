pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QuoteItemsItemTaxesItem {
    /// Tax amount for this item.
    #[serde(rename = "taxValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_value: Option<f64>,
    /// Total taxable amount for this item.
    #[serde(rename = "totalTaxable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_taxable: Option<f64>,
}

impl QuoteItemsItemTaxesItem {
    pub fn builder() -> QuoteItemsItemTaxesItemBuilder {
        <QuoteItemsItemTaxesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemTaxesItemBuilder {
    tax_value: Option<f64>,
    total_taxable: Option<f64>,
}

impl QuoteItemsItemTaxesItemBuilder {
    pub fn tax_value(mut self, value: f64) -> Self {
        self.tax_value = Some(value);
        self
    }

    pub fn total_taxable(mut self, value: f64) -> Self {
        self.total_taxable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemTaxesItem`].
    pub fn build(self) -> Result<QuoteItemsItemTaxesItem, BuildError> {
        Ok(QuoteItemsItemTaxesItem {
            tax_value: self.tax_value,
            total_taxable: self.total_taxable,
        })
    }
}
