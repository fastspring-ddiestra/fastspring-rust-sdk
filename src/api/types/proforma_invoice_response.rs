pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaInvoiceResponse {
    /// Header details of the proforma invoice.
    #[serde(rename = "proformaInvoiceHeader")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proforma_invoice_header: Option<ProformaInvoiceResponseProformaInvoiceHeader>,
    /// Support contact details.
    #[serde(rename = "supportContact")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_contact: Option<ProformaInvoiceResponseSupportContact>,
    /// Merchant contact details.
    #[serde(rename = "merchantContact")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_contact: Option<ProformaInvoiceResponseMerchantContact>,
    /// Customer contact details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<ProformaInvoiceResponseContact>,
    /// Details of the items in the proforma invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<ProformaInvoiceResponseItems>,
}

impl ProformaInvoiceResponse {
    pub fn builder() -> ProformaInvoiceResponseBuilder {
        <ProformaInvoiceResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseBuilder {
    proforma_invoice_header: Option<ProformaInvoiceResponseProformaInvoiceHeader>,
    support_contact: Option<ProformaInvoiceResponseSupportContact>,
    merchant_contact: Option<ProformaInvoiceResponseMerchantContact>,
    contact: Option<ProformaInvoiceResponseContact>,
    items: Option<ProformaInvoiceResponseItems>,
}

impl ProformaInvoiceResponseBuilder {
    pub fn proforma_invoice_header(
        mut self,
        value: ProformaInvoiceResponseProformaInvoiceHeader,
    ) -> Self {
        self.proforma_invoice_header = Some(value);
        self
    }

    pub fn support_contact(mut self, value: ProformaInvoiceResponseSupportContact) -> Self {
        self.support_contact = Some(value);
        self
    }

    pub fn merchant_contact(mut self, value: ProformaInvoiceResponseMerchantContact) -> Self {
        self.merchant_contact = Some(value);
        self
    }

    pub fn contact(mut self, value: ProformaInvoiceResponseContact) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn items(mut self, value: ProformaInvoiceResponseItems) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponse`].
    pub fn build(self) -> Result<ProformaInvoiceResponse, BuildError> {
        Ok(ProformaInvoiceResponse {
            proforma_invoice_header: self.proforma_invoice_header,
            support_contact: self.support_contact,
            merchant_contact: self.merchant_contact,
            contact: self.contact,
            items: self.items,
        })
    }
}
