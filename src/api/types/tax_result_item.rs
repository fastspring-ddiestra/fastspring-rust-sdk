pub use crate::prelude::*;

/// Per-item preview result. An item that was evaluated has `productPath`, the prices and `tax`;
/// an item that could not be evaluated has only `error`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxResultItem {
    /// Product identifier/path provided in the request.
    #[serde(rename = "productPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_path: Option<String>,
    /// Item price excluding tax when priceMode is GROSS (or base price used to compute tax).
    #[serde(rename = "listPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub list_price: Option<f64>,
    /// Localized display string for the list price.
    #[serde(rename = "listPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_price_display: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<TaxDetail>,
    #[serde(rename = "productTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_total: Option<ProductTotal>,
    /// Error payload when previewing the item failed. Present only on items that could not be evaluated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TaxResultItemError>,
}

impl TaxResultItem {
    pub fn builder() -> TaxResultItemBuilder {
        <TaxResultItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxResultItemBuilder {
    product_path: Option<String>,
    list_price: Option<f64>,
    list_price_display: Option<String>,
    tax: Option<TaxDetail>,
    product_total: Option<ProductTotal>,
    error: Option<TaxResultItemError>,
}

impl TaxResultItemBuilder {
    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn list_price(mut self, value: f64) -> Self {
        self.list_price = Some(value);
        self
    }

    pub fn list_price_display(mut self, value: impl Into<String>) -> Self {
        self.list_price_display = Some(value.into());
        self
    }

    pub fn tax(mut self, value: TaxDetail) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn product_total(mut self, value: ProductTotal) -> Self {
        self.product_total = Some(value);
        self
    }

    pub fn error(mut self, value: TaxResultItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxResultItem`].
    pub fn build(self) -> Result<TaxResultItem, BuildError> {
        Ok(TaxResultItem {
            product_path: self.product_path,
            list_price: self.list_price,
            list_price_display: self.list_price_display,
            tax: self.tax,
            product_total: self.product_total,
            error: self.error,
        })
    }
}
