pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItem {
    /// Unique identifier for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Indicates if the quote was created by the buyer.
    #[serde(rename = "buyerGenerated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_generated: Option<bool>,
    /// Determines whether notes should be copied to the invoice.
    #[serde(rename = "copyNotesToInvoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_notes_to_invoice: Option<bool>,
    /// Coupon code applied to the quote, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// Timestamp when the quote was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created: Option<DateTime<FixedOffset>>,
    /// Information about the user who created this quote.
    #[serde(rename = "createdBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<ListAllQuotesResponseEmbeddedQuotesItemCreatedBy>,
    /// Currency code used in the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Discount amount in base currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Formatted display of the discount in base currency.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount amount in the payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Formatted display of the discount in the payout currency.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Timestamp when the quote expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expires: Option<DateTime<FixedOffset>>,
    /// Number of days until the quote expires.
    #[serde(rename = "expirationDateDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date_days: Option<i64>,
    /// Defines when the quote is fulfilled (e.g., ON_PAYMENT).
    #[serde(rename = "fulfillmentTerm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment_term: Option<ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm>,
    /// Array of items included in the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItem>>,
    /// Name or label for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Additional notes for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Number of days for net payment terms.
    #[serde(rename = "netTermsDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_terms_days: Option<i64>,
    /// URL to view or manage the quote.
    #[serde(rename = "quoteUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_url: Option<String>,
    /// Recipient information for the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<ListAllQuotesResponseEmbeddedQuotesItemRecipient>,
    /// Address of the quote recipient.
    #[serde(rename = "recipientAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_address: Option<ListAllQuotesResponseEmbeddedQuotesItemRecipientAddress>,
    /// Identifier of the site associated with this quote.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Current status of the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListAllQuotesResponseEmbeddedQuotesItemStatus>,
    /// Array of objects describing status transitions.
    #[serde(rename = "statusHistory")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_history: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem>>,
    /// Subtotal in base currency before discounts and tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display of the subtotal.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted display of the subtotal in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Array of tag objects associated with the quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemTagsItem>>,
    /// Total tax amount in base currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Tax rate applied, if any.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_rate: Option<f64>,
    /// Type of tax applied (e.g., TAX, VAT).
    #[serde(rename = "taxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type: Option<String>,
    /// Final total in base currency, after discounts/tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Formatted display of the total amount.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Total in the payout currency.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// Formatted display of the total in payout currency.
    #[serde(rename = "totalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_payout_currency_display: Option<String>,
    /// Timestamp when the quote was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated: Option<DateTime<FixedOffset>>,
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
    /// Reference to an associated order, if any.
    #[serde(rename = "orderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_reference: Option<String>,
    /// Indicates whether the quote uses gross tax.
    #[serde(rename = "isGrossTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_gross_tax: Option<bool>,
    /// Invoice ID associated with this quote, if any.
    #[serde(rename = "invoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemBuilder {
    id: Option<String>,
    buyer_generated: Option<bool>,
    copy_notes_to_invoice: Option<bool>,
    coupon: Option<String>,
    created: Option<DateTime<FixedOffset>>,
    created_by: Option<ListAllQuotesResponseEmbeddedQuotesItemCreatedBy>,
    currency: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    expires: Option<DateTime<FixedOffset>>,
    expiration_date_days: Option<i64>,
    fulfillment_term: Option<ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm>,
    items: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItem>>,
    name: Option<String>,
    notes: Option<String>,
    net_terms_days: Option<i64>,
    quote_url: Option<String>,
    recipient: Option<ListAllQuotesResponseEmbeddedQuotesItemRecipient>,
    recipient_address: Option<ListAllQuotesResponseEmbeddedQuotesItemRecipientAddress>,
    site_id: Option<String>,
    status: Option<ListAllQuotesResponseEmbeddedQuotesItemStatus>,
    status_history: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem>>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    tags: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemTagsItem>>,
    tax: Option<f64>,
    tax_rate: Option<f64>,
    tax_type: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    total_in_payout_currency: Option<f64>,
    total_in_payout_currency_display: Option<String>,
    updated: Option<DateTime<FixedOffset>>,
    tax_id: Option<String>,
    source: Option<String>,
    source_ip: Option<String>,
    order_reference: Option<String>,
    is_gross_tax: Option<bool>,
    invoice_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn buyer_generated(mut self, value: bool) -> Self {
        self.buyer_generated = Some(value);
        self
    }

    pub fn copy_notes_to_invoice(mut self, value: bool) -> Self {
        self.copy_notes_to_invoice = Some(value);
        self
    }

    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn created(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created = Some(value);
        self
    }

    pub fn created_by(mut self, value: ListAllQuotesResponseEmbeddedQuotesItemCreatedBy) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn discount(mut self, value: f64) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn discount_display(mut self, value: impl Into<String>) -> Self {
        self.discount_display = Some(value.into());
        self
    }

    pub fn discount_in_payout_currency(mut self, value: f64) -> Self {
        self.discount_in_payout_currency = Some(value);
        self
    }

    pub fn discount_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.discount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn expires(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires = Some(value);
        self
    }

    pub fn expiration_date_days(mut self, value: i64) -> Self {
        self.expiration_date_days = Some(value);
        self
    }

    pub fn fulfillment_term(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemFulfillmentTerm,
    ) -> Self {
        self.fulfillment_term = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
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

    pub fn quote_url(mut self, value: impl Into<String>) -> Self {
        self.quote_url = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: ListAllQuotesResponseEmbeddedQuotesItemRecipient) -> Self {
        self.recipient = Some(value);
        self
    }

    pub fn recipient_address(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemRecipientAddress,
    ) -> Self {
        self.recipient_address = Some(value);
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: ListAllQuotesResponseEmbeddedQuotesItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_history(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem>,
    ) -> Self {
        self.status_history = Some(value);
        self
    }

    pub fn subtotal(mut self, value: f64) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_display = Some(value.into());
        self
    }

    pub fn subtotal_in_payout_currency(mut self, value: f64) -> Self {
        self.subtotal_in_payout_currency = Some(value);
        self
    }

    pub fn subtotal_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<ListAllQuotesResponseEmbeddedQuotesItemTagsItem>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn tax(mut self, value: f64) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn tax_rate(mut self, value: f64) -> Self {
        self.tax_rate = Some(value);
        self
    }

    pub fn tax_type(mut self, value: impl Into<String>) -> Self {
        self.tax_type = Some(value.into());
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn total_display(mut self, value: impl Into<String>) -> Self {
        self.total_display = Some(value.into());
        self
    }

    pub fn total_in_payout_currency(mut self, value: f64) -> Self {
        self.total_in_payout_currency = Some(value);
        self
    }

    pub fn total_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.total_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn updated(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated = Some(value);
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

    pub fn order_reference(mut self, value: impl Into<String>) -> Self {
        self.order_reference = Some(value.into());
        self
    }

    pub fn is_gross_tax(mut self, value: bool) -> Self {
        self.is_gross_tax = Some(value);
        self
    }

    pub fn invoice_id(mut self, value: impl Into<String>) -> Self {
        self.invoice_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItem`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbeddedQuotesItem, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItem {
            id: self.id,
            buyer_generated: self.buyer_generated,
            copy_notes_to_invoice: self.copy_notes_to_invoice,
            coupon: self.coupon,
            created: self.created,
            created_by: self.created_by,
            currency: self.currency,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            expires: self.expires,
            expiration_date_days: self.expiration_date_days,
            fulfillment_term: self.fulfillment_term,
            items: self.items,
            name: self.name,
            notes: self.notes,
            net_terms_days: self.net_terms_days,
            quote_url: self.quote_url,
            recipient: self.recipient,
            recipient_address: self.recipient_address,
            site_id: self.site_id,
            status: self.status,
            status_history: self.status_history,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            tags: self.tags,
            tax: self.tax,
            tax_rate: self.tax_rate,
            tax_type: self.tax_type,
            total: self.total,
            total_display: self.total_display,
            total_in_payout_currency: self.total_in_payout_currency,
            total_in_payout_currency_display: self.total_in_payout_currency_display,
            updated: self.updated,
            tax_id: self.tax_id,
            source: self.source,
            source_ip: self.source_ip,
            order_reference: self.order_reference,
            is_gross_tax: self.is_gross_tax,
            invoice_id: self.invoice_id,
        })
    }
}
