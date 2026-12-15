pub use crate::prelude::*;

/// Full response returned when retrieving or creating an invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoicePostResponse {
    /// Unique identifier for the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ID of the transaction that created the invoice.
    #[serde(rename = "acquisitionTransactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_transaction_id: Option<String>,
    /// Name of the company or user issuing the invoice.
    #[serde(rename = "companyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Date and time when the invoice was created. **Known API bug:** the create response returns a malformed value with no seconds field and no time zone (for example `2026-11-25T10:55:981`, minutes followed by milliseconds), so it is typed as a plain string instead of `date-time`.
    #[serde(rename = "createdOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_on: Option<String>,
    /// ISO 4217 currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Invoice due date.
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub due_date: Option<DateTime<FixedOffset>>,
    /// List of invoice line items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<InvoiceItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InvoiceStatus>,
    /// Language used for invoice content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Secure token to view the invoice.
    #[serde(rename = "invoiceSecret")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_secret: Option<String>,
    #[serde(rename = "invoiceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_type: Option<InvoiceType>,
    /// External reference for the order.
    #[serde(rename = "orderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_reference: Option<String>,
    #[serde(rename = "paymentReceiver")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_receiver: Option<Contact>,
    #[serde(rename = "paymentReceiverAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_receiver_address: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchaser: Option<Contact>,
    #[serde(rename = "purchaserAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchaser_address: Option<Address>,
    #[serde(rename = "purchaserOrganization")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchaser_organization: Option<Organization>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<Contact>,
    #[serde(rename = "receiverAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_address: Option<Address>,
    #[serde(rename = "receiverOrganization")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_organization: Option<Organization>,
    /// Total shipping cost.
    #[serde(rename = "shippingTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub shipping_total: Option<f64>,
    /// Subtotal amount before tax and discounts.
    #[serde(rename = "subTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub sub_total: Option<f64>,
    /// FastSpring site ID.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Tax rate applied to the invoice.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_rate: Option<f64>,
    /// Type of tax applied.
    #[serde(rename = "taxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type: Option<String>,
    /// Final order value after taxes and discounts.
    #[serde(rename = "totalOrderValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_order_value: Option<f64>,
    /// Total discounts applied to the invoice.
    #[serde(rename = "totalDiscountValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_discount_value: Option<f64>,
    /// Total tax applied to the invoice.
    #[serde(rename = "totalTaxValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_tax_value: Option<f64>,
    /// Invoice version number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Invoice notes for internal or customer reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Web URL to view the invoice.
    #[serde(rename = "paymentInvoiceWebLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_invoice_web_link: Option<String>,
    /// Direct download URL for invoice PDF.
    #[serde(rename = "paymentInvoicePdfLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_invoice_pdf_link: Option<String>,
    /// Payable session link for this invoice. The session remains valid until the expiration date, calculated as the payment due date plus the configured grace period. After expiration, the link is no longer payable, and a new session must be generated.
    #[serde(rename = "paymentInvoiceWebPayLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_invoice_web_pay_link: Option<String>,
    /// Currency used for invoice payment.
    #[serde(rename = "paymentCurrencyCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_currency_code: Option<String>,
    /// Order reference used in payment flow.
    #[serde(rename = "paymentOrderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_order_reference: Option<String>,
    /// Business due date for the invoice. The invoice remains payable via the session until session expiration, which equals the payment due date plus the grace period. **Known API bug:** the API returns a malformed value with no seconds field and no time zone (for example `2026-11-17T00:00:000`, minutes followed by milliseconds), so it is typed as a plain string instead of `date-time`.
    #[serde(rename = "paymentDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_due_date: Option<String>,
    #[serde(rename = "paymentTotals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_totals: Option<InvoiceTotals>,
    /// Stringified JSON metadata tags attached to the invoice at creation. Returned verbatim in the POST response.
    #[serde(rename = "tagsJson")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_json: Option<String>,
}

impl InvoicePostResponse {
    pub fn builder() -> InvoicePostResponseBuilder {
        <InvoicePostResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicePostResponseBuilder {
    id: Option<String>,
    acquisition_transaction_id: Option<String>,
    company_name: Option<String>,
    created_on: Option<String>,
    currency: Option<String>,
    due_date: Option<DateTime<FixedOffset>>,
    items: Option<Vec<InvoiceItem>>,
    status: Option<InvoiceStatus>,
    language: Option<String>,
    invoice_secret: Option<String>,
    invoice_type: Option<InvoiceType>,
    order_reference: Option<String>,
    payment_receiver: Option<Contact>,
    payment_receiver_address: Option<Address>,
    purchaser: Option<Contact>,
    purchaser_address: Option<Address>,
    purchaser_organization: Option<Organization>,
    receiver: Option<Contact>,
    receiver_address: Option<Address>,
    receiver_organization: Option<Organization>,
    shipping_total: Option<f64>,
    sub_total: Option<f64>,
    site_id: Option<String>,
    tax_rate: Option<f64>,
    tax_type: Option<String>,
    total_order_value: Option<f64>,
    total_discount_value: Option<f64>,
    total_tax_value: Option<f64>,
    version: Option<String>,
    notes: Option<String>,
    payment_invoice_web_link: Option<String>,
    payment_invoice_pdf_link: Option<String>,
    payment_invoice_web_pay_link: Option<String>,
    payment_currency_code: Option<String>,
    payment_order_reference: Option<String>,
    payment_due_date: Option<String>,
    payment_totals: Option<InvoiceTotals>,
    tags_json: Option<String>,
}

impl InvoicePostResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn acquisition_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.acquisition_transaction_id = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn created_on(mut self, value: impl Into<String>) -> Self {
        self.created_on = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn due_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_date = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<InvoiceItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn status(mut self, value: InvoiceStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn invoice_secret(mut self, value: impl Into<String>) -> Self {
        self.invoice_secret = Some(value.into());
        self
    }

    pub fn invoice_type(mut self, value: InvoiceType) -> Self {
        self.invoice_type = Some(value);
        self
    }

    pub fn order_reference(mut self, value: impl Into<String>) -> Self {
        self.order_reference = Some(value.into());
        self
    }

    pub fn payment_receiver(mut self, value: Contact) -> Self {
        self.payment_receiver = Some(value);
        self
    }

    pub fn payment_receiver_address(mut self, value: Address) -> Self {
        self.payment_receiver_address = Some(value);
        self
    }

    pub fn purchaser(mut self, value: Contact) -> Self {
        self.purchaser = Some(value);
        self
    }

    pub fn purchaser_address(mut self, value: Address) -> Self {
        self.purchaser_address = Some(value);
        self
    }

    pub fn purchaser_organization(mut self, value: Organization) -> Self {
        self.purchaser_organization = Some(value);
        self
    }

    pub fn receiver(mut self, value: Contact) -> Self {
        self.receiver = Some(value);
        self
    }

    pub fn receiver_address(mut self, value: Address) -> Self {
        self.receiver_address = Some(value);
        self
    }

    pub fn receiver_organization(mut self, value: Organization) -> Self {
        self.receiver_organization = Some(value);
        self
    }

    pub fn shipping_total(mut self, value: f64) -> Self {
        self.shipping_total = Some(value);
        self
    }

    pub fn sub_total(mut self, value: f64) -> Self {
        self.sub_total = Some(value);
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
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

    pub fn total_order_value(mut self, value: f64) -> Self {
        self.total_order_value = Some(value);
        self
    }

    pub fn total_discount_value(mut self, value: f64) -> Self {
        self.total_discount_value = Some(value);
        self
    }

    pub fn total_tax_value(mut self, value: f64) -> Self {
        self.total_tax_value = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn payment_invoice_web_link(mut self, value: impl Into<String>) -> Self {
        self.payment_invoice_web_link = Some(value.into());
        self
    }

    pub fn payment_invoice_pdf_link(mut self, value: impl Into<String>) -> Self {
        self.payment_invoice_pdf_link = Some(value.into());
        self
    }

    pub fn payment_invoice_web_pay_link(mut self, value: impl Into<String>) -> Self {
        self.payment_invoice_web_pay_link = Some(value.into());
        self
    }

    pub fn payment_currency_code(mut self, value: impl Into<String>) -> Self {
        self.payment_currency_code = Some(value.into());
        self
    }

    pub fn payment_order_reference(mut self, value: impl Into<String>) -> Self {
        self.payment_order_reference = Some(value.into());
        self
    }

    pub fn payment_due_date(mut self, value: impl Into<String>) -> Self {
        self.payment_due_date = Some(value.into());
        self
    }

    pub fn payment_totals(mut self, value: InvoiceTotals) -> Self {
        self.payment_totals = Some(value);
        self
    }

    pub fn tags_json(mut self, value: impl Into<String>) -> Self {
        self.tags_json = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicePostResponse`].
    pub fn build(self) -> Result<InvoicePostResponse, BuildError> {
        Ok(InvoicePostResponse {
            id: self.id,
            acquisition_transaction_id: self.acquisition_transaction_id,
            company_name: self.company_name,
            created_on: self.created_on,
            currency: self.currency,
            due_date: self.due_date,
            items: self.items,
            status: self.status,
            language: self.language,
            invoice_secret: self.invoice_secret,
            invoice_type: self.invoice_type,
            order_reference: self.order_reference,
            payment_receiver: self.payment_receiver,
            payment_receiver_address: self.payment_receiver_address,
            purchaser: self.purchaser,
            purchaser_address: self.purchaser_address,
            purchaser_organization: self.purchaser_organization,
            receiver: self.receiver,
            receiver_address: self.receiver_address,
            receiver_organization: self.receiver_organization,
            shipping_total: self.shipping_total,
            sub_total: self.sub_total,
            site_id: self.site_id,
            tax_rate: self.tax_rate,
            tax_type: self.tax_type,
            total_order_value: self.total_order_value,
            total_discount_value: self.total_discount_value,
            total_tax_value: self.total_tax_value,
            version: self.version,
            notes: self.notes,
            payment_invoice_web_link: self.payment_invoice_web_link,
            payment_invoice_pdf_link: self.payment_invoice_pdf_link,
            payment_invoice_web_pay_link: self.payment_invoice_web_pay_link,
            payment_currency_code: self.payment_currency_code,
            payment_order_reference: self.payment_order_reference,
            payment_due_date: self.payment_due_date,
            payment_totals: self.payment_totals,
            tags_json: self.tags_json,
        })
    }
}
