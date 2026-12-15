pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceItemItemTaxesItem {
    /// Tax line ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ID of the invoice item this tax applies to.
    #[serde(rename = "itemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// Amount of tax applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub value: Option<f64>,
    /// Tax rate percentage.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_rate: Option<f64>,
    /// Whether tax was calculated from gross.
    #[serde(rename = "fromGross")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_gross: Option<bool>,
    /// Optional tax line description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Type of tax applied.
    #[serde(rename = "taxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type: Option<String>,
}

impl InvoiceItemItemTaxesItem {
    pub fn builder() -> InvoiceItemItemTaxesItemBuilder {
        <InvoiceItemItemTaxesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceItemItemTaxesItemBuilder {
    id: Option<String>,
    item_id: Option<String>,
    value: Option<f64>,
    tax_rate: Option<f64>,
    from_gross: Option<bool>,
    description: Option<String>,
    tax_type: Option<String>,
}

impl InvoiceItemItemTaxesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn item_id(mut self, value: impl Into<String>) -> Self {
        self.item_id = Some(value.into());
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn tax_rate(mut self, value: f64) -> Self {
        self.tax_rate = Some(value);
        self
    }

    pub fn from_gross(mut self, value: bool) -> Self {
        self.from_gross = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn tax_type(mut self, value: impl Into<String>) -> Self {
        self.tax_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceItemItemTaxesItem`].
    pub fn build(self) -> Result<InvoiceItemItemTaxesItem, BuildError> {
        Ok(InvoiceItemItemTaxesItem {
            id: self.id,
            item_id: self.item_id,
            value: self.value,
            tax_rate: self.tax_rate,
            from_gross: self.from_gross,
            description: self.description,
            tax_type: self.tax_type,
        })
    }
}
