pub use crate::prelude::*;

/// Merchant contact details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaInvoiceResponseMerchantContact {
    /// Name of the merchant.
    #[serde(rename = "merchantName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<String>,
    /// Address of the merchant.
    #[serde(rename = "merchantAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_address: Option<String>,
}

impl ProformaInvoiceResponseMerchantContact {
    pub fn builder() -> ProformaInvoiceResponseMerchantContactBuilder {
        <ProformaInvoiceResponseMerchantContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseMerchantContactBuilder {
    merchant_name: Option<String>,
    merchant_address: Option<String>,
}

impl ProformaInvoiceResponseMerchantContactBuilder {
    pub fn merchant_name(mut self, value: impl Into<String>) -> Self {
        self.merchant_name = Some(value.into());
        self
    }

    pub fn merchant_address(mut self, value: impl Into<String>) -> Self {
        self.merchant_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseMerchantContact`].
    pub fn build(self) -> Result<ProformaInvoiceResponseMerchantContact, BuildError> {
        Ok(ProformaInvoiceResponseMerchantContact {
            merchant_name: self.merchant_name,
            merchant_address: self.merchant_address,
        })
    }
}
