pub use crate::prelude::*;

/// Details about the order associated with the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionEntriesResponseItemOrder {
    /// Unique identifier for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Another identifier for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Order reference number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Reference for the buyer, if provided.
    #[serde(rename = "buyerReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_reference: Option<String>,
    /// IP address of the buyer.
    #[serde(rename = "ipAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Indicates if the order is completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<bool>,
    /// Timestamp of the last change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
    /// Value of the timestamp of the last change.
    #[serde(rename = "changedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_value: Option<i64>,
    /// Timestamp in seconds of the last change.
    #[serde(rename = "changedInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_in_seconds: Option<i64>,
    /// Human-readable display of the change date.
    #[serde(rename = "changedDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display: Option<String>,
    /// ISO 8601 format of the change date.
    #[serde(rename = "changedDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_iso8601: Option<String>,
    /// Email-enhanced display of the change date.
    #[serde(rename = "changedDisplayEmailEnhancements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements: Option<String>,
    /// Enhanced display of the change date with time.
    #[serde(rename = "changedDisplayEmailEnhancementsWithTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements_with_time: Option<String>,
    /// Language code for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Indicates if the order is live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Currency used in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Payout currency used in the order.
    #[serde(rename = "payoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_currency: Option<String>,
    /// Quote identifier for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// URL to the invoice of the order.
    #[serde(rename = "invoiceUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_url: Option<String>,
    /// Identifier for the site associated with the order.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Identifier for the account associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Total amount for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Display of the total amount in currency format.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Total amount in payout currency.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// Display of the total in payout currency format.
    #[serde(rename = "totalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_payout_currency_display: Option<String>,
    /// Tax applied to the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Tax amount in currency format.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Tax in payout currency.
    #[serde(rename = "taxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_in_payout_currency: Option<f64>,
    /// Display of tax in payout currency format.
    #[serde(rename = "taxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_in_payout_currency_display: Option<String>,
    /// Subtotal of the order before tax and discounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Subtotal in currency format.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal in payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Display of the subtotal in payout currency format.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Discount applied to the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Display of the discount in currency format.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount in payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Display of the discount in payout currency format.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Discount including tax.
    #[serde(rename = "discountWithTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_with_tax: Option<f64>,
    /// Display of the discount with tax in currency format.
    #[serde(rename = "discountWithTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_with_tax_display: Option<String>,
    /// Discount with tax in payout currency.
    #[serde(rename = "discountWithTaxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_with_tax_in_payout_currency: Option<f64>,
    /// Display of discount with tax in payout currency.
    #[serde(rename = "discountWithTaxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_with_tax_in_payout_currency_display: Option<String>,
    /// Descriptor shown on billing statements.
    #[serde(rename = "billDescriptor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_descriptor: Option<String>,
    /// Payment details for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<SubscriptionEntriesResponseItemOrderPayment>,
    /// Customer details associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<SubscriptionEntriesResponseItemOrderCustomer>,
    /// Billing address of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<SubscriptionEntriesResponseItemOrderAddress>,
    /// List of recipients associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<SubscriptionEntriesResponseItemOrderRecipientsItem>>,
    /// Notes or comments associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<String>>,
    /// List of items in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<SubscriptionEntriesResponseItemOrderItemsItem>>,
    /// List of returns associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<Vec<SubscriptionEntriesResponseItemOrderReturnsItem>>,
}

impl SubscriptionEntriesResponseItemOrder {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderBuilder {
        <SubscriptionEntriesResponseItemOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderBuilder {
    order: Option<String>,
    id: Option<String>,
    reference: Option<String>,
    buyer_reference: Option<String>,
    ip_address: Option<String>,
    completed: Option<bool>,
    changed: Option<i64>,
    changed_value: Option<i64>,
    changed_in_seconds: Option<i64>,
    changed_display: Option<String>,
    changed_display_iso8601: Option<String>,
    changed_display_email_enhancements: Option<String>,
    changed_display_email_enhancements_with_time: Option<String>,
    language: Option<String>,
    live: Option<bool>,
    currency: Option<String>,
    payout_currency: Option<String>,
    quote: Option<String>,
    invoice_url: Option<String>,
    site_id: Option<String>,
    account: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    total_in_payout_currency: Option<f64>,
    total_in_payout_currency_display: Option<String>,
    tax: Option<f64>,
    tax_display: Option<String>,
    tax_in_payout_currency: Option<f64>,
    tax_in_payout_currency_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    discount_with_tax: Option<f64>,
    discount_with_tax_display: Option<String>,
    discount_with_tax_in_payout_currency: Option<f64>,
    discount_with_tax_in_payout_currency_display: Option<String>,
    bill_descriptor: Option<String>,
    payment: Option<SubscriptionEntriesResponseItemOrderPayment>,
    customer: Option<SubscriptionEntriesResponseItemOrderCustomer>,
    address: Option<SubscriptionEntriesResponseItemOrderAddress>,
    recipients: Option<Vec<SubscriptionEntriesResponseItemOrderRecipientsItem>>,
    notes: Option<Vec<String>>,
    items: Option<Vec<SubscriptionEntriesResponseItemOrderItemsItem>>,
    returns: Option<Vec<SubscriptionEntriesResponseItemOrderReturnsItem>>,
}

impl SubscriptionEntriesResponseItemOrderBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn buyer_reference(mut self, value: impl Into<String>) -> Self {
        self.buyer_reference = Some(value.into());
        self
    }

    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    pub fn completed(mut self, value: bool) -> Self {
        self.completed = Some(value);
        self
    }

    pub fn changed(mut self, value: i64) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn changed_value(mut self, value: i64) -> Self {
        self.changed_value = Some(value);
        self
    }

    pub fn changed_in_seconds(mut self, value: i64) -> Self {
        self.changed_in_seconds = Some(value);
        self
    }

    pub fn changed_display(mut self, value: impl Into<String>) -> Self {
        self.changed_display = Some(value.into());
        self
    }

    pub fn changed_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.changed_display_iso8601 = Some(value.into());
        self
    }

    pub fn changed_display_email_enhancements(mut self, value: impl Into<String>) -> Self {
        self.changed_display_email_enhancements = Some(value.into());
        self
    }

    pub fn changed_display_email_enhancements_with_time(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.changed_display_email_enhancements_with_time = Some(value.into());
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn payout_currency(mut self, value: impl Into<String>) -> Self {
        self.payout_currency = Some(value.into());
        self
    }

    pub fn quote(mut self, value: impl Into<String>) -> Self {
        self.quote = Some(value.into());
        self
    }

    pub fn invoice_url(mut self, value: impl Into<String>) -> Self {
        self.invoice_url = Some(value.into());
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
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

    pub fn tax(mut self, value: f64) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn tax_display(mut self, value: impl Into<String>) -> Self {
        self.tax_display = Some(value.into());
        self
    }

    pub fn tax_in_payout_currency(mut self, value: f64) -> Self {
        self.tax_in_payout_currency = Some(value);
        self
    }

    pub fn tax_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.tax_in_payout_currency_display = Some(value.into());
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

    pub fn discount_with_tax(mut self, value: f64) -> Self {
        self.discount_with_tax = Some(value);
        self
    }

    pub fn discount_with_tax_display(mut self, value: impl Into<String>) -> Self {
        self.discount_with_tax_display = Some(value.into());
        self
    }

    pub fn discount_with_tax_in_payout_currency(mut self, value: f64) -> Self {
        self.discount_with_tax_in_payout_currency = Some(value);
        self
    }

    pub fn discount_with_tax_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.discount_with_tax_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn bill_descriptor(mut self, value: impl Into<String>) -> Self {
        self.bill_descriptor = Some(value.into());
        self
    }

    pub fn payment(mut self, value: SubscriptionEntriesResponseItemOrderPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn customer(mut self, value: SubscriptionEntriesResponseItemOrderCustomer) -> Self {
        self.customer = Some(value);
        self
    }

    pub fn address(mut self, value: SubscriptionEntriesResponseItemOrderAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn recipients(
        mut self,
        value: Vec<SubscriptionEntriesResponseItemOrderRecipientsItem>,
    ) -> Self {
        self.recipients = Some(value);
        self
    }

    pub fn notes(mut self, value: Vec<String>) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<SubscriptionEntriesResponseItemOrderItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn returns(mut self, value: Vec<SubscriptionEntriesResponseItemOrderReturnsItem>) -> Self {
        self.returns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrder`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrder, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrder {
            order: self.order,
            id: self.id,
            reference: self.reference,
            buyer_reference: self.buyer_reference,
            ip_address: self.ip_address,
            completed: self.completed,
            changed: self.changed,
            changed_value: self.changed_value,
            changed_in_seconds: self.changed_in_seconds,
            changed_display: self.changed_display,
            changed_display_iso8601: self.changed_display_iso8601,
            changed_display_email_enhancements: self.changed_display_email_enhancements,
            changed_display_email_enhancements_with_time: self
                .changed_display_email_enhancements_with_time,
            language: self.language,
            live: self.live,
            currency: self.currency,
            payout_currency: self.payout_currency,
            quote: self.quote,
            invoice_url: self.invoice_url,
            site_id: self.site_id,
            account: self.account,
            total: self.total,
            total_display: self.total_display,
            total_in_payout_currency: self.total_in_payout_currency,
            total_in_payout_currency_display: self.total_in_payout_currency_display,
            tax: self.tax,
            tax_display: self.tax_display,
            tax_in_payout_currency: self.tax_in_payout_currency,
            tax_in_payout_currency_display: self.tax_in_payout_currency_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            discount_with_tax: self.discount_with_tax,
            discount_with_tax_display: self.discount_with_tax_display,
            discount_with_tax_in_payout_currency: self.discount_with_tax_in_payout_currency,
            discount_with_tax_in_payout_currency_display: self
                .discount_with_tax_in_payout_currency_display,
            bill_descriptor: self.bill_descriptor,
            payment: self.payment,
            customer: self.customer,
            address: self.address,
            recipients: self.recipients,
            notes: self.notes,
            items: self.items,
            returns: self.returns,
        })
    }
}
