pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoiceRequestInvoiceItemsItem {
    /// Product identifier or catalog path.
    #[serde(rename = "productPath")]
    #[serde(default)]
    pub product_path: String,
    /// Number of units purchased.
    #[serde(default)]
    pub quantity: i64,
    /// Stock Keeping Unit (SKU) identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Whether to use pricing from the catalog.
    #[serde(rename = "useCatalogPricing")]
    #[serde(default)]
    pub use_catalog_pricing: bool,
    /// Display name override for this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Short description of the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Additional descriptive text displayed below the corresponding line item on the invoice. Useful for including custom details, disclaimers, or item-specific notes that appear directly beneath the product entry.
    #[serde(rename = "extendedItemDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_item_description: Option<String>,
}

impl InvoiceRequestInvoiceItemsItem {
    pub fn builder() -> InvoiceRequestInvoiceItemsItemBuilder {
        <InvoiceRequestInvoiceItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceRequestInvoiceItemsItemBuilder {
    product_path: Option<String>,
    quantity: Option<i64>,
    sku: Option<String>,
    use_catalog_pricing: Option<bool>,
    display: Option<String>,
    summary: Option<String>,
    extended_item_description: Option<String>,
}

impl InvoiceRequestInvoiceItemsItemBuilder {
    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn use_catalog_pricing(mut self, value: bool) -> Self {
        self.use_catalog_pricing = Some(value);
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn extended_item_description(mut self, value: impl Into<String>) -> Self {
        self.extended_item_description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceRequestInvoiceItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product_path`](InvoiceRequestInvoiceItemsItemBuilder::product_path)
    /// - [`quantity`](InvoiceRequestInvoiceItemsItemBuilder::quantity)
    /// - [`use_catalog_pricing`](InvoiceRequestInvoiceItemsItemBuilder::use_catalog_pricing)
    pub fn build(self) -> Result<InvoiceRequestInvoiceItemsItem, BuildError> {
        Ok(InvoiceRequestInvoiceItemsItem {
            product_path: self
                .product_path
                .ok_or_else(|| BuildError::missing_field("product_path"))?,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            sku: self.sku,
            use_catalog_pricing: self
                .use_catalog_pricing
                .ok_or_else(|| BuildError::missing_field("use_catalog_pricing"))?,
            display: self.display,
            summary: self.summary,
            extended_item_description: self.extended_item_description,
        })
    }
}
