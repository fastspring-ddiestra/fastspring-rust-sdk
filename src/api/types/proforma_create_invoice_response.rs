pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaCreateInvoiceResponse {
    /// Details of the generated proforma invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice: Option<ProformaCreateInvoiceResponseInvoice>,
    /// Header details of the proforma invoice.
    #[serde(rename = "proformaInvoiceHeader")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proforma_invoice_header: Option<ProformaCreateInvoiceResponseProformaInvoiceHeader>,
    /// Support contact details.
    #[serde(rename = "supportContact")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_contact: Option<ProformaCreateInvoiceResponseSupportContact>,
    /// Merchant contact details.
    #[serde(rename = "merchantContact")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_contact: Option<ProformaCreateInvoiceResponseMerchantContact>,
    /// Co-term data if applicable.
    #[serde(rename = "coTerm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term: Option<ProformaCreateInvoiceResponseCoTerm>,
    /// Customer contact details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<ProformaCreateInvoiceResponseContact>,
    /// Details of the items in the proforma invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<ProformaCreateInvoiceResponseItems>,
}

impl ProformaCreateInvoiceResponse {
    pub fn builder() -> ProformaCreateInvoiceResponseBuilder {
        <ProformaCreateInvoiceResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseBuilder {
    invoice: Option<ProformaCreateInvoiceResponseInvoice>,
    proforma_invoice_header: Option<ProformaCreateInvoiceResponseProformaInvoiceHeader>,
    support_contact: Option<ProformaCreateInvoiceResponseSupportContact>,
    merchant_contact: Option<ProformaCreateInvoiceResponseMerchantContact>,
    co_term: Option<ProformaCreateInvoiceResponseCoTerm>,
    contact: Option<ProformaCreateInvoiceResponseContact>,
    items: Option<ProformaCreateInvoiceResponseItems>,
}

impl ProformaCreateInvoiceResponseBuilder {
    pub fn invoice(mut self, value: ProformaCreateInvoiceResponseInvoice) -> Self {
        self.invoice = Some(value);
        self
    }

    pub fn proforma_invoice_header(
        mut self,
        value: ProformaCreateInvoiceResponseProformaInvoiceHeader,
    ) -> Self {
        self.proforma_invoice_header = Some(value);
        self
    }

    pub fn support_contact(mut self, value: ProformaCreateInvoiceResponseSupportContact) -> Self {
        self.support_contact = Some(value);
        self
    }

    pub fn merchant_contact(mut self, value: ProformaCreateInvoiceResponseMerchantContact) -> Self {
        self.merchant_contact = Some(value);
        self
    }

    pub fn co_term(mut self, value: ProformaCreateInvoiceResponseCoTerm) -> Self {
        self.co_term = Some(value);
        self
    }

    pub fn contact(mut self, value: ProformaCreateInvoiceResponseContact) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn items(mut self, value: ProformaCreateInvoiceResponseItems) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponse`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponse, BuildError> {
        Ok(ProformaCreateInvoiceResponse {
            invoice: self.invoice,
            proforma_invoice_header: self.proforma_invoice_header,
            support_contact: self.support_contact,
            merchant_contact: self.merchant_contact,
            co_term: self.co_term,
            contact: self.contact,
            items: self.items,
        })
    }
}
