pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateQuoteRequest {
    /// Currency code used in the quote.
    #[serde(default)]
    pub currency: String,
    /// Number of days until the quote expires.
    #[serde(rename = "expirationDateDays")]
    #[serde(default)]
    pub expiration_date_days: i64,
    /// Defines when the quote is fulfilled (e.g., ON_PAYMENT).
    #[serde(rename = "fulfillmentTerm")]
    pub fulfillment_term: UpdateQuoteRequestFulfillmentTerm,
    /// Array of items included in the quote.
    /// **Note:** `PUT /quotes/{quote_id}` replaces the entire `items` array. Resend each item's complete `attributes` object on every update, or any attributes not included will be removed.
    #[serde(default)]
    pub items: Vec<UpdateQuoteRequestItemsItem>,
    /// The name or label associated with the quote.
    #[serde(default)]
    pub name: String,
    /// Recipient (contact) information for the quote.
    #[serde(default)]
    pub recipient: UpdateQuoteRequestRecipient,
    /// Address of the quote recipient.
    #[serde(rename = "recipientAddress")]
    #[serde(default)]
    pub recipient_address: UpdateQuoteRequestRecipientAddress,
    /// Coupon code applied to the quote, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// Additional notes for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Number of days for net payment terms.
    #[serde(rename = "netTermsDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_terms_days: Option<i64>,
    /// Current status of the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UpdateQuoteRequestStatus>,
    /// Array of tag objects attached to the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<UpdateQuoteRequestTagsItem>>,
    /// Tax ID associated with the quote, if any.
    #[serde(rename = "taxId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Source from which the quote was generated (e.g., MANAGER).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// IP address from which the quote was created or updated.
    #[serde(rename = "sourceIP")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ip: Option<String>,
    /// Identifier for the invoice associated with this quote, if any.
    #[serde(rename = "invoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
}

impl UpdateQuoteRequest {
    pub fn builder() -> UpdateQuoteRequestBuilder {
        <UpdateQuoteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateQuoteRequestBuilder {
    currency: Option<String>,
    expiration_date_days: Option<i64>,
    fulfillment_term: Option<UpdateQuoteRequestFulfillmentTerm>,
    items: Option<Vec<UpdateQuoteRequestItemsItem>>,
    name: Option<String>,
    recipient: Option<UpdateQuoteRequestRecipient>,
    recipient_address: Option<UpdateQuoteRequestRecipientAddress>,
    coupon: Option<String>,
    notes: Option<String>,
    net_terms_days: Option<i64>,
    status: Option<UpdateQuoteRequestStatus>,
    tags: Option<Vec<UpdateQuoteRequestTagsItem>>,
    tax_id: Option<String>,
    source: Option<String>,
    source_ip: Option<String>,
    invoice_id: Option<String>,
}

impl UpdateQuoteRequestBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn expiration_date_days(mut self, value: i64) -> Self {
        self.expiration_date_days = Some(value);
        self
    }

    pub fn fulfillment_term(mut self, value: UpdateQuoteRequestFulfillmentTerm) -> Self {
        self.fulfillment_term = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<UpdateQuoteRequestItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: UpdateQuoteRequestRecipient) -> Self {
        self.recipient = Some(value);
        self
    }

    pub fn recipient_address(mut self, value: UpdateQuoteRequestRecipientAddress) -> Self {
        self.recipient_address = Some(value);
        self
    }

    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn net_terms_days(mut self, value: i64) -> Self {
        self.net_terms_days = Some(value);
        self
    }

    pub fn status(mut self, value: UpdateQuoteRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<UpdateQuoteRequestTagsItem>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn tax_id(mut self, value: impl Into<String>) -> Self {
        self.tax_id = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn source_ip(mut self, value: impl Into<String>) -> Self {
        self.source_ip = Some(value.into());
        self
    }

    pub fn invoice_id(mut self, value: impl Into<String>) -> Self {
        self.invoice_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateQuoteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currency`](UpdateQuoteRequestBuilder::currency)
    /// - [`expiration_date_days`](UpdateQuoteRequestBuilder::expiration_date_days)
    /// - [`fulfillment_term`](UpdateQuoteRequestBuilder::fulfillment_term)
    /// - [`items`](UpdateQuoteRequestBuilder::items)
    /// - [`name`](UpdateQuoteRequestBuilder::name)
    /// - [`recipient`](UpdateQuoteRequestBuilder::recipient)
    /// - [`recipient_address`](UpdateQuoteRequestBuilder::recipient_address)
    pub fn build(self) -> Result<UpdateQuoteRequest, BuildError> {
        Ok(UpdateQuoteRequest {
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            expiration_date_days: self
                .expiration_date_days
                .ok_or_else(|| BuildError::missing_field("expiration_date_days"))?,
            fulfillment_term: self
                .fulfillment_term
                .ok_or_else(|| BuildError::missing_field("fulfillment_term"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
            recipient_address: self
                .recipient_address
                .ok_or_else(|| BuildError::missing_field("recipient_address"))?,
            coupon: self.coupon,
            notes: self.notes,
            net_terms_days: self.net_terms_days,
            status: self.status,
            tags: self.tags,
            tax_id: self.tax_id,
            source: self.source,
            source_ip: self.source_ip,
            invoice_id: self.invoice_id,
        })
    }
}
