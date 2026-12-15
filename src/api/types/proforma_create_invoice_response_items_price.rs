pub use crate::prelude::*;

/// Price details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaCreateInvoiceResponseItemsPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl ProformaCreateInvoiceResponseItemsPrice {
    pub fn builder() -> ProformaCreateInvoiceResponseItemsPriceBuilder {
        <ProformaCreateInvoiceResponseItemsPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseItemsPriceBuilder {
    usd: Option<f64>,
}

impl ProformaCreateInvoiceResponseItemsPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseItemsPrice`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseItemsPrice, BuildError> {
        Ok(ProformaCreateInvoiceResponseItemsPrice { usd: self.usd })
    }
}
