pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateQuoteRequest {
    /// Array of items included in the quote.
    #[serde(default)]
    pub items: Vec<CreateQuoteRequestItemsItem>,
    /// The name or label associated with the quote.
    #[serde(default)]
    pub name: String,
    /// Recipient (contact) information for the quote.
    #[serde(default)]
    pub recipient: CreateQuoteRequestRecipient,
    /// Address of the quote recipient.
    #[serde(rename = "recipientAddress")]
    #[serde(default)]
    pub recipient_address: CreateQuoteRequestRecipientAddress,
    /// Coupon code applied to the quote, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// Currency code used in the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Number of days until the quote expires.
    #[serde(rename = "expirationDateDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date_days: Option<i64>,
    /// Defines when the quote is fulfilled (e.g., ON_PAYMENT).
    #[serde(rename = "fulfillmentTerm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment_term: Option<CreateQuoteRequestFulfillmentTerm>,
    /// Additional notes for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Number of days for net payment terms.
    #[serde(rename = "netTermsDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_terms_days: Option<i64>,
    /// Array of tag objects attached to the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<CreateQuoteRequestTagsItem>>,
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
}

impl CreateQuoteRequest {
    pub fn builder() -> CreateQuoteRequestBuilder {
        <CreateQuoteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteRequestBuilder {
    items: Option<Vec<CreateQuoteRequestItemsItem>>,
    name: Option<String>,
    recipient: Option<CreateQuoteRequestRecipient>,
    recipient_address: Option<CreateQuoteRequestRecipientAddress>,
    coupon: Option<String>,
    currency: Option<String>,
    expiration_date_days: Option<i64>,
    fulfillment_term: Option<CreateQuoteRequestFulfillmentTerm>,
    notes: Option<String>,
    net_terms_days: Option<i64>,
    tags: Option<Vec<CreateQuoteRequestTagsItem>>,
    tax_id: Option<String>,
    source: Option<String>,
    source_ip: Option<String>,
}

impl CreateQuoteRequestBuilder {
    pub fn items(mut self, value: Vec<CreateQuoteRequestItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: CreateQuoteRequestRecipient) -> Self {
        self.recipient = Some(value);
        self
    }

    pub fn recipient_address(mut self, value: CreateQuoteRequestRecipientAddress) -> Self {
        self.recipient_address = Some(value);
        self
    }

    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn expiration_date_days(mut self, value: i64) -> Self {
        self.expiration_date_days = Some(value);
        self
    }

    pub fn fulfillment_term(mut self, value: CreateQuoteRequestFulfillmentTerm) -> Self {
        self.fulfillment_term = Some(value);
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

    pub fn tags(mut self, value: Vec<CreateQuoteRequestTagsItem>) -> Self {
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

    /// Consumes the builder and constructs a [`CreateQuoteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](CreateQuoteRequestBuilder::items)
    /// - [`name`](CreateQuoteRequestBuilder::name)
    /// - [`recipient`](CreateQuoteRequestBuilder::recipient)
    /// - [`recipient_address`](CreateQuoteRequestBuilder::recipient_address)
    pub fn build(self) -> Result<CreateQuoteRequest, BuildError> {
        Ok(CreateQuoteRequest {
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
            currency: self.currency,
            expiration_date_days: self.expiration_date_days,
            fulfillment_term: self.fulfillment_term,
            notes: self.notes,
            net_terms_days: self.net_terms_days,
            tags: self.tags,
            tax_id: self.tax_id,
            source: self.source,
            source_ip: self.source_ip,
        })
    }
}
