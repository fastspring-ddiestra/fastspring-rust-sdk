pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem {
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

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItemBuilder {
    tax_value: Option<f64>,
    total_taxable: Option<f64>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItemBuilder {
    pub fn tax_value(mut self, value: f64) -> Self {
        self.tax_value = Some(value);
        self
    }

    pub fn total_taxable(mut self, value: f64) -> Self {
        self.total_taxable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem {
            tax_value: self.tax_value,
            total_taxable: self.total_taxable,
        })
    }
}
