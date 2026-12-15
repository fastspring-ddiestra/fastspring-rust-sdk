pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateProformaInvoiceRequestPricing {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<CreateProformaInvoiceRequestPricingPrice>,
}

impl CreateProformaInvoiceRequestPricing {
    pub fn builder() -> CreateProformaInvoiceRequestPricingBuilder {
        <CreateProformaInvoiceRequestPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateProformaInvoiceRequestPricingBuilder {
    price: Option<CreateProformaInvoiceRequestPricingPrice>,
}

impl CreateProformaInvoiceRequestPricingBuilder {
    pub fn price(mut self, value: CreateProformaInvoiceRequestPricingPrice) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateProformaInvoiceRequestPricing`].
    pub fn build(self) -> Result<CreateProformaInvoiceRequestPricing, BuildError> {
        Ok(CreateProformaInvoiceRequestPricing { price: self.price })
    }
}
