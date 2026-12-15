pub use crate::prelude::*;

/// Header details of the proforma invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaInvoiceResponseProformaInvoiceHeader {
    /// Currency in which the proforma invoice was generated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Timezone of the invoice generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Language of the proforma invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Message regarding the validity of the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Creation date of the proforma invoice in epoch milliseconds.
    #[serde(rename = "proFormaInvoiceCreationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_creation_date: Option<i64>,
    /// Creation date of the proforma invoice in human-readable format.
    #[serde(rename = "proFormaInvoiceCreationDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_creation_date_display: Option<String>,
    /// Creation date of the proforma invoice in ISO 8601 format.
    #[serde(rename = "proFormaInvoiceCreationDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_creation_date_display_iso8601: Option<String>,
    /// Expiration date of the proforma invoice in epoch milliseconds.
    #[serde(rename = "proFormaInvoiceExpirationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_expiration_date: Option<i64>,
    /// Expiration date of the proforma invoice in human-readable format.
    #[serde(rename = "proFormaInvoiceExpirationDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_expiration_date_display: Option<String>,
    /// Expiration date of the proforma invoice in ISO 8601 format.
    #[serde(rename = "proFormaInvoiceExpirationDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_forma_invoice_expiration_date_display_iso8601: Option<String>,
}

impl ProformaInvoiceResponseProformaInvoiceHeader {
    pub fn builder() -> ProformaInvoiceResponseProformaInvoiceHeaderBuilder {
        <ProformaInvoiceResponseProformaInvoiceHeaderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseProformaInvoiceHeaderBuilder {
    currency: Option<String>,
    timezone: Option<String>,
    language: Option<String>,
    message: Option<String>,
    pro_forma_invoice_creation_date: Option<i64>,
    pro_forma_invoice_creation_date_display: Option<String>,
    pro_forma_invoice_creation_date_display_iso8601: Option<String>,
    pro_forma_invoice_expiration_date: Option<i64>,
    pro_forma_invoice_expiration_date_display: Option<String>,
    pro_forma_invoice_expiration_date_display_iso8601: Option<String>,
}

impl ProformaInvoiceResponseProformaInvoiceHeaderBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn pro_forma_invoice_creation_date(mut self, value: i64) -> Self {
        self.pro_forma_invoice_creation_date = Some(value);
        self
    }

    pub fn pro_forma_invoice_creation_date_display(mut self, value: impl Into<String>) -> Self {
        self.pro_forma_invoice_creation_date_display = Some(value.into());
        self
    }

    pub fn pro_forma_invoice_creation_date_display_iso8601(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.pro_forma_invoice_creation_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn pro_forma_invoice_expiration_date(mut self, value: i64) -> Self {
        self.pro_forma_invoice_expiration_date = Some(value);
        self
    }

    pub fn pro_forma_invoice_expiration_date_display(mut self, value: impl Into<String>) -> Self {
        self.pro_forma_invoice_expiration_date_display = Some(value.into());
        self
    }

    pub fn pro_forma_invoice_expiration_date_display_iso8601(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.pro_forma_invoice_expiration_date_display_iso8601 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseProformaInvoiceHeader`].
    pub fn build(self) -> Result<ProformaInvoiceResponseProformaInvoiceHeader, BuildError> {
        Ok(ProformaInvoiceResponseProformaInvoiceHeader {
            currency: self.currency,
            timezone: self.timezone,
            language: self.language,
            message: self.message,
            pro_forma_invoice_creation_date: self.pro_forma_invoice_creation_date,
            pro_forma_invoice_creation_date_display: self.pro_forma_invoice_creation_date_display,
            pro_forma_invoice_creation_date_display_iso8601: self
                .pro_forma_invoice_creation_date_display_iso8601,
            pro_forma_invoice_expiration_date: self.pro_forma_invoice_expiration_date,
            pro_forma_invoice_expiration_date_display: self
                .pro_forma_invoice_expiration_date_display,
            pro_forma_invoice_expiration_date_display_iso8601: self
                .pro_forma_invoice_expiration_date_display_iso8601,
        })
    }
}
