pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InvoiceRequest {
    /// ISO 4217 currency code used for the invoice.
    #[serde(rename = "currencyCode")]
    #[serde(default)]
    pub currency_code: String,
    /// Language/locale code for the invoice.
    #[serde(rename = "languageCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// Whether to auto-convert the currency based on the buyer’s location.
    #[serde(rename = "autoConvertPaymentCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_convert_payment_currency: Option<bool>,
    /// Billing and delivery contact details for the invoice.
    #[serde(default)]
    pub contacts: Vec<InvoiceRequestContactsItem>,
    /// When the invoice is due (ISO 8601 format).
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub due_date: Option<DateTime<FixedOffset>>,
    /// Optional non-structured note for internal or customer use.
    #[serde(rename = "invoiceNote")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_note: Option<String>,
    /// Line items (products/services) included in the invoice.
    #[serde(rename = "invoiceItems")]
    #[serde(default)]
    pub invoice_items: Vec<InvoiceRequestInvoiceItemsItem>,
    /// Payment method to use. Common values include CARD, PAYPAL, WIRE, ACH. Refer to FastSpring dashboard for the full list of supported methods.
    #[serde(rename = "paymentMethod")]
    #[serde(default)]
    pub payment_method: String,
    /// Mode used to create the invoice (test or live).
    pub mode: InvoiceRequestMode,
    /// Stringified JSON object of key-value pairs to attach as metadata to this invoice. Values may be strings or arrays of strings. Must be serialized as a JSON string (not a nested object). Stored on the invoice and returned in both POST and GET responses.
    #[serde(rename = "tagsJson")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_json: Option<String>,
}

impl InvoiceRequest {
    pub fn builder() -> InvoiceRequestBuilder {
        <InvoiceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceRequestBuilder {
    currency_code: Option<String>,
    language_code: Option<String>,
    auto_convert_payment_currency: Option<bool>,
    contacts: Option<Vec<InvoiceRequestContactsItem>>,
    due_date: Option<DateTime<FixedOffset>>,
    invoice_note: Option<String>,
    invoice_items: Option<Vec<InvoiceRequestInvoiceItemsItem>>,
    payment_method: Option<String>,
    mode: Option<InvoiceRequestMode>,
    tags_json: Option<String>,
}

impl InvoiceRequestBuilder {
    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }

    pub fn auto_convert_payment_currency(mut self, value: bool) -> Self {
        self.auto_convert_payment_currency = Some(value);
        self
    }

    pub fn contacts(mut self, value: Vec<InvoiceRequestContactsItem>) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn due_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_date = Some(value);
        self
    }

    pub fn invoice_note(mut self, value: impl Into<String>) -> Self {
        self.invoice_note = Some(value.into());
        self
    }

    pub fn invoice_items(mut self, value: Vec<InvoiceRequestInvoiceItemsItem>) -> Self {
        self.invoice_items = Some(value);
        self
    }

    pub fn payment_method(mut self, value: impl Into<String>) -> Self {
        self.payment_method = Some(value.into());
        self
    }

    pub fn mode(mut self, value: InvoiceRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn tags_json(mut self, value: impl Into<String>) -> Self {
        self.tags_json = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currency_code`](InvoiceRequestBuilder::currency_code)
    /// - [`contacts`](InvoiceRequestBuilder::contacts)
    /// - [`invoice_items`](InvoiceRequestBuilder::invoice_items)
    /// - [`payment_method`](InvoiceRequestBuilder::payment_method)
    /// - [`mode`](InvoiceRequestBuilder::mode)
    pub fn build(self) -> Result<InvoiceRequest, BuildError> {
        Ok(InvoiceRequest {
            currency_code: self
                .currency_code
                .ok_or_else(|| BuildError::missing_field("currency_code"))?,
            language_code: self.language_code,
            auto_convert_payment_currency: self.auto_convert_payment_currency,
            contacts: self
                .contacts
                .ok_or_else(|| BuildError::missing_field("contacts"))?,
            due_date: self.due_date,
            invoice_note: self.invoice_note,
            invoice_items: self
                .invoice_items
                .ok_or_else(|| BuildError::missing_field("invoice_items"))?,
            payment_method: self
                .payment_method
                .ok_or_else(|| BuildError::missing_field("payment_method"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            tags_json: self.tags_json,
        })
    }
}
