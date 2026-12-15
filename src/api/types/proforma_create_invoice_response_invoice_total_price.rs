pub use crate::prelude::*;

/// Total price of the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaCreateInvoiceResponseInvoiceTotalPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl ProformaCreateInvoiceResponseInvoiceTotalPrice {
    pub fn builder() -> ProformaCreateInvoiceResponseInvoiceTotalPriceBuilder {
        <ProformaCreateInvoiceResponseInvoiceTotalPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseInvoiceTotalPriceBuilder {
    usd: Option<f64>,
}

impl ProformaCreateInvoiceResponseInvoiceTotalPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseInvoiceTotalPrice`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseInvoiceTotalPrice, BuildError> {
        Ok(ProformaCreateInvoiceResponseInvoiceTotalPrice { usd: self.usd })
    }
}
