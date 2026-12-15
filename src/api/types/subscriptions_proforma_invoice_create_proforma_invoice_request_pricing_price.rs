pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateProformaInvoiceRequestPricingPrice {
    /// The price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
}

impl CreateProformaInvoiceRequestPricingPrice {
    pub fn builder() -> CreateProformaInvoiceRequestPricingPriceBuilder {
        <CreateProformaInvoiceRequestPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateProformaInvoiceRequestPricingPriceBuilder {
    usd: Option<f64>,
}

impl CreateProformaInvoiceRequestPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateProformaInvoiceRequestPricingPrice`].
    pub fn build(self) -> Result<CreateProformaInvoiceRequestPricingPrice, BuildError> {
        Ok(CreateProformaInvoiceRequestPricingPrice { usd: self.usd })
    }
}
