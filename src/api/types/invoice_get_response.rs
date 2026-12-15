pub use crate::prelude::*;

/// Full response returned when retrieving an existing invoice by ID.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceGetResponse {
    /// Unique identifier for the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifier of the acquisition transaction.
    #[serde(rename = "acquisitionTransactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_transaction_id: Option<String>,
    /// ID of the return transaction, if applicable.
    #[serde(rename = "acquisitionReturnTransactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_return_transaction_id: Option<String>,
    /// Bank instructions for manual payment (if any).
    #[serde(rename = "bankPaymentInstruction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_payment_instruction: Option<String>,
    /// Company that owns the invoice.
    #[serde(rename = "companyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Timestamp of when the invoice was created. **Known API bug:** the API returns a malformed value with no seconds field and no time zone (for example `2026-11-17T15:37:882`, minutes followed by milliseconds), so it is typed as a plain string instead of `date-time`.
    #[serde(rename = "createdOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_on: Option<String>,
    /// ISO 4217 currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Optional reference code from the customer.
    #[serde(rename = "customerReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Due date for the invoice. **Known API bug:** the API returns a malformed value with no seconds field and no time zone (for example `2026-12-17T00:00:000`, minutes followed by milliseconds), so it is typed as a plain string instead of `date-time`.
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// EGUI number for tax compliance (if applicable).
    #[serde(rename = "eguiNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub egui_number: Option<String>,
    /// List of items in the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<InvoiceItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InvoiceStatus>,
    /// Language code used for the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The type of order, if specified.
    #[serde(rename = "invoiceOrderType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_order_type: Option<String>,
    /// Secure token for viewing the invoice.
    #[serde(rename = "invoiceSecret")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_secret: Option<String>,
    #[serde(rename = "invoiceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_type: Option<InvoiceType>,
    /// Net terms in days, if defined.
    #[serde(rename = "netTermsDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_terms_days: Option<i64>,
    /// Indicates the invoice's approval mechanism.
    #[serde(rename = "orderApprovalType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_approval_type: Option<String>,
    /// Indicates if the order is resumable.
    #[serde(rename = "orderIsResumable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_is_resumable: Option<bool>,
    /// Human-readable reference for the order.
    #[serde(rename = "orderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_reference: Option<String>,
    /// Date payment was received according to rfc3339 https://www.rfc-editor.org/rfc/rfc3339#section-5.6.
    #[serde(rename = "paymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_date: Option<DateTime<FixedOffset>>,
    #[serde(rename = "paymentReceiverAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_receiver_address: Option<Address>,
    #[serde(rename = "paymentReceiver")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_receiver: Option<Contact>,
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
    /// List of any refunds applied to the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunds: Option<Vec<String>>,
    /// Date a reminder was sent (if applicable).
    #[serde(rename = "reminderDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder_date: Option<DateTime<FixedOffset>>,
    /// Total shipping cost.
    #[serde(rename = "shippingTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub shipping_total: Option<f64>,
    /// Subtotal before tax and discounts.
    #[serde(rename = "subTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub sub_total: Option<f64>,
    /// FastSpring site identifier.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Main URL for the site.
    #[serde(rename = "siteMainUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_main_url: Option<String>,
    /// Support email address for the store.
    #[serde(rename = "siteSupportEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_support_email: Option<String>,
    /// Tax exemption ID (if applicable).
    #[serde(rename = "taxExemptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exemption_id: Option<String>,
    /// Tax rate applied to the invoice.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_rate: Option<f64>,
    /// Type of tax applied to the invoice.
    #[serde(rename = "taxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type: Option<String>,
    /// Final amount due for the order.
    #[serde(rename = "totalOrderValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_order_value: Option<f64>,
    /// Total discount amount.
    #[serde(rename = "totalDiscountValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_discount_value: Option<f64>,
    /// Total price before any discounting.
    #[serde(rename = "totalListPriceValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_list_price_value: Option<f64>,
    /// Total tax amount applied.
    #[serde(rename = "totalTaxValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_tax_value: Option<f64>,
    /// Timestamp for when the invoice was last updated.
    #[serde(rename = "updatedOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_on: Option<DateTime<FixedOffset>>,
    /// Version of the invoice schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Freeform notes for the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Stringified JSON metadata tags attached to the invoice. Returned in GET responses if set at creation.
    #[serde(rename = "tagsJson")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_json: Option<String>,
}

impl InvoiceGetResponse {
    pub fn builder() -> InvoiceGetResponseBuilder {
        <InvoiceGetResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceGetResponseBuilder {
    id: Option<String>,
    acquisition_transaction_id: Option<String>,
    acquisition_return_transaction_id: Option<String>,
    bank_payment_instruction: Option<String>,
    company_name: Option<String>,
    created_on: Option<String>,
    currency: Option<String>,
    customer_reference: Option<String>,
    due_date: Option<String>,
    egui_number: Option<String>,
    items: Option<Vec<InvoiceItem>>,
    status: Option<InvoiceStatus>,
    language: Option<String>,
    invoice_order_type: Option<String>,
    invoice_secret: Option<String>,
    invoice_type: Option<InvoiceType>,
    net_terms_days: Option<i64>,
    order_approval_type: Option<String>,
    order_is_resumable: Option<bool>,
    order_reference: Option<String>,
    payment_date: Option<DateTime<FixedOffset>>,
    payment_receiver_address: Option<Address>,
    payment_receiver: Option<Contact>,
    purchaser: Option<Contact>,
    purchaser_address: Option<Address>,
    purchaser_organization: Option<Organization>,
    receiver: Option<Contact>,
    receiver_address: Option<Address>,
    receiver_organization: Option<Organization>,
    refunds: Option<Vec<String>>,
    reminder_date: Option<DateTime<FixedOffset>>,
    shipping_total: Option<f64>,
    sub_total: Option<f64>,
    site_id: Option<String>,
    site_main_url: Option<String>,
    site_support_email: Option<String>,
    tax_exemption_id: Option<String>,
    tax_rate: Option<f64>,
    tax_type: Option<String>,
    total_order_value: Option<f64>,
    total_discount_value: Option<f64>,
    total_list_price_value: Option<f64>,
    total_tax_value: Option<f64>,
    updated_on: Option<DateTime<FixedOffset>>,
    version: Option<String>,
    notes: Option<String>,
    tags_json: Option<String>,
}

impl InvoiceGetResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn acquisition_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.acquisition_transaction_id = Some(value.into());
        self
    }

    pub fn acquisition_return_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.acquisition_return_transaction_id = Some(value.into());
        self
    }

    pub fn bank_payment_instruction(mut self, value: impl Into<String>) -> Self {
        self.bank_payment_instruction = Some(value.into());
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

    pub fn customer_reference(mut self, value: impl Into<String>) -> Self {
        self.customer_reference = Some(value.into());
        self
    }

    pub fn due_date(mut self, value: impl Into<String>) -> Self {
        self.due_date = Some(value.into());
        self
    }

    pub fn egui_number(mut self, value: impl Into<String>) -> Self {
        self.egui_number = Some(value.into());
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

    pub fn invoice_order_type(mut self, value: impl Into<String>) -> Self {
        self.invoice_order_type = Some(value.into());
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

    pub fn net_terms_days(mut self, value: i64) -> Self {
        self.net_terms_days = Some(value);
        self
    }

    pub fn order_approval_type(mut self, value: impl Into<String>) -> Self {
        self.order_approval_type = Some(value.into());
        self
    }

    pub fn order_is_resumable(mut self, value: bool) -> Self {
        self.order_is_resumable = Some(value);
        self
    }

    pub fn order_reference(mut self, value: impl Into<String>) -> Self {
        self.order_reference = Some(value.into());
        self
    }

    pub fn payment_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.payment_date = Some(value);
        self
    }

    pub fn payment_receiver_address(mut self, value: Address) -> Self {
        self.payment_receiver_address = Some(value);
        self
    }

    pub fn payment_receiver(mut self, value: Contact) -> Self {
        self.payment_receiver = Some(value);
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

    pub fn refunds(mut self, value: Vec<String>) -> Self {
        self.refunds = Some(value);
        self
    }

    pub fn reminder_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.reminder_date = Some(value);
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

    pub fn site_main_url(mut self, value: impl Into<String>) -> Self {
        self.site_main_url = Some(value.into());
        self
    }

    pub fn site_support_email(mut self, value: impl Into<String>) -> Self {
        self.site_support_email = Some(value.into());
        self
    }

    pub fn tax_exemption_id(mut self, value: impl Into<String>) -> Self {
        self.tax_exemption_id = Some(value.into());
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

    pub fn total_list_price_value(mut self, value: f64) -> Self {
        self.total_list_price_value = Some(value);
        self
    }

    pub fn total_tax_value(mut self, value: f64) -> Self {
        self.total_tax_value = Some(value);
        self
    }

    pub fn updated_on(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_on = Some(value);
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

    pub fn tags_json(mut self, value: impl Into<String>) -> Self {
        self.tags_json = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceGetResponse`].
    pub fn build(self) -> Result<InvoiceGetResponse, BuildError> {
        Ok(InvoiceGetResponse {
            id: self.id,
            acquisition_transaction_id: self.acquisition_transaction_id,
            acquisition_return_transaction_id: self.acquisition_return_transaction_id,
            bank_payment_instruction: self.bank_payment_instruction,
            company_name: self.company_name,
            created_on: self.created_on,
            currency: self.currency,
            customer_reference: self.customer_reference,
            due_date: self.due_date,
            egui_number: self.egui_number,
            items: self.items,
            status: self.status,
            language: self.language,
            invoice_order_type: self.invoice_order_type,
            invoice_secret: self.invoice_secret,
            invoice_type: self.invoice_type,
            net_terms_days: self.net_terms_days,
            order_approval_type: self.order_approval_type,
            order_is_resumable: self.order_is_resumable,
            order_reference: self.order_reference,
            payment_date: self.payment_date,
            payment_receiver_address: self.payment_receiver_address,
            payment_receiver: self.payment_receiver,
            purchaser: self.purchaser,
            purchaser_address: self.purchaser_address,
            purchaser_organization: self.purchaser_organization,
            receiver: self.receiver,
            receiver_address: self.receiver_address,
            receiver_organization: self.receiver_organization,
            refunds: self.refunds,
            reminder_date: self.reminder_date,
            shipping_total: self.shipping_total,
            sub_total: self.sub_total,
            site_id: self.site_id,
            site_main_url: self.site_main_url,
            site_support_email: self.site_support_email,
            tax_exemption_id: self.tax_exemption_id,
            tax_rate: self.tax_rate,
            tax_type: self.tax_type,
            total_order_value: self.total_order_value,
            total_discount_value: self.total_discount_value,
            total_list_price_value: self.total_list_price_value,
            total_tax_value: self.total_tax_value,
            updated_on: self.updated_on,
            version: self.version,
            notes: self.notes,
            tags_json: self.tags_json,
        })
    }
}
