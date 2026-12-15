pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetOrdersById {
    /// Unique order ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Unique ID, same as order ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// External reference number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Purchase order number used as a reference for the buyer.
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
    /// Timestamp in milliseconds of last change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
    /// Unix timestamp in milliseconds for the changed value.
    #[serde(rename = "changedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_value: Option<i64>,
    /// Unix timestamp in seconds indicating the last change.
    #[serde(rename = "changedInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_in_seconds: Option<i64>,
    /// Human-readable date format.
    #[serde(rename = "changedDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display: Option<String>,
    /// Date in ISO 8601 format.
    #[serde(rename = "changedDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_iso8601: Option<String>,
    /// Date in a format commonly used in emails.
    #[serde(rename = "changedDisplayEmailEnhancements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements: Option<String>,
    /// Date and time in a format commonly used in emails.
    #[serde(rename = "changedDisplayEmailEnhancementsWithTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements_with_time: Option<String>,
    /// Two-letter language code (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">ISO 639</a>) of the order language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Indicates if the order is a live order or a test order; 'true' indicates a live order and 'false' indicates a test order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Three-letter currency code (<a href="https://en.wikipedia.org/wiki/ISO_4217">ISO 4217</a>) used in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Currency used for payouts.
    #[serde(rename = "payoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_currency: Option<String>,
    /// Sales estimate or proposal associated with the order. If no quote is applicable, this property returns a 'null' value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// URL of the associated invoice.
    #[serde(rename = "invoiceUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_url: Option<String>,
    /// Payment method used (e.g., creditcard, paypal, amazon, wire)
    #[serde(rename = "paymentMethodType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_type: Option<String>,
    /// Date the order was last modified
    #[serde(rename = "changedDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub changed_date: Option<DateTime<FixedOffset>>,
    /// Human-readable changed date
    #[serde(rename = "changedDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_date_display: Option<String>,
    /// Changed date as epoch milliseconds
    #[serde(rename = "changedDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_date_value: Option<i64>,
    /// Last four digits of payment card. Contains payment info.
    #[serde(rename = "lastFourDigits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_four_digits: Option<String>,
    /// Email associated with payment method (e.g., PayPal email). Contains PII.
    #[serde(rename = "paymentMethodEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_email: Option<String>,
    /// Formatted total discount for display
    #[serde(rename = "discountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_total_display: Option<String>,
    /// FastSpring-generated customer site or storefront ID.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// FastSpring-generated customer account ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Total amount of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Display format of the total amount.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Total amount of the order in the payout currency.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// Display format of the total amount in the payout currency.
    #[serde(rename = "totalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_payout_currency_display: Option<String>,
    /// Tax amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Display format of the tax amount.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Tax amount of the order in the payout currency.
    #[serde(rename = "taxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_in_payout_currency: Option<f64>,
    /// Display format of the tax amount in the payout currency.
    #[serde(rename = "taxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_in_payout_currency_display: Option<String>,
    /// Subtotal amount of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Display format of the subtotal amount.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount of the order in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Display format of the subtotal amount in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Total amount of all discounts associated with the order. This displays in the currency associated with the subscription instance.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Total amount of all discounts associated with the order, formatted for display in the associated currency.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Total amount of all discounts associated with the order, in your disbursement currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Total amount of all discounts associated with the order, formatted for display in your FastSpring disbursements currency.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Discount amount, including tax.
    #[serde(rename = "discountWithTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_with_tax: Option<f64>,
    /// Discount amount including tax, formatted for display in the transaction's currency.
    #[serde(rename = "discountWithTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_with_tax_display: Option<String>,
    /// Discount amount including tax, in the currency of your FastSpring disbursements.
    #[serde(rename = "discountWithTaxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_with_tax_in_payout_currency: Option<f64>,
    /// Discount amount including tax, formatted for display in the currency of your FastSpring disbursements.
    #[serde(rename = "discountWithTaxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_with_tax_in_payout_currency_display: Option<String>,
    /// The description information sent to the payment account for display on the customer's statement.
    #[serde(rename = "billDescriptor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_descriptor: Option<String>,
    /// Details about the transaction's payment method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<GetOrdersByIdPayment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<GetOrdersByIdCustomer>,
    /// Address information associated with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<GetOrdersByIdAddress>,
    /// Customer and gift recipient information. This differs from customer and address information on gift purchases.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<GetOrdersByIdRecipientsItem>>,
    /// Internal order notes. You can add notes within the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<GetOrdersByIdNotesItem>>,
    /// List of items in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<GetOrdersByIdItemsItem>>,
    /// The action performed by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl GetOrdersById {
    pub fn builder() -> GetOrdersByIdBuilder {
        <GetOrdersByIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdBuilder {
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
    payment_method_type: Option<String>,
    changed_date: Option<DateTime<FixedOffset>>,
    changed_date_display: Option<String>,
    changed_date_value: Option<i64>,
    last_four_digits: Option<String>,
    payment_method_email: Option<String>,
    discount_total_display: Option<String>,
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
    payment: Option<GetOrdersByIdPayment>,
    customer: Option<GetOrdersByIdCustomer>,
    address: Option<GetOrdersByIdAddress>,
    recipients: Option<Vec<GetOrdersByIdRecipientsItem>>,
    notes: Option<Vec<GetOrdersByIdNotesItem>>,
    items: Option<Vec<GetOrdersByIdItemsItem>>,
    action: Option<String>,
    result: Option<String>,
}

impl GetOrdersByIdBuilder {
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

    pub fn payment_method_type(mut self, value: impl Into<String>) -> Self {
        self.payment_method_type = Some(value.into());
        self
    }

    pub fn changed_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.changed_date = Some(value);
        self
    }

    pub fn changed_date_display(mut self, value: impl Into<String>) -> Self {
        self.changed_date_display = Some(value.into());
        self
    }

    pub fn changed_date_value(mut self, value: i64) -> Self {
        self.changed_date_value = Some(value);
        self
    }

    pub fn last_four_digits(mut self, value: impl Into<String>) -> Self {
        self.last_four_digits = Some(value.into());
        self
    }

    pub fn payment_method_email(mut self, value: impl Into<String>) -> Self {
        self.payment_method_email = Some(value.into());
        self
    }

    pub fn discount_total_display(mut self, value: impl Into<String>) -> Self {
        self.discount_total_display = Some(value.into());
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

    pub fn payment(mut self, value: GetOrdersByIdPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn customer(mut self, value: GetOrdersByIdCustomer) -> Self {
        self.customer = Some(value);
        self
    }

    pub fn address(mut self, value: GetOrdersByIdAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn recipients(mut self, value: Vec<GetOrdersByIdRecipientsItem>) -> Self {
        self.recipients = Some(value);
        self
    }

    pub fn notes(mut self, value: Vec<GetOrdersByIdNotesItem>) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<GetOrdersByIdItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersById`].
    pub fn build(self) -> Result<GetOrdersById, BuildError> {
        Ok(GetOrdersById {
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
            payment_method_type: self.payment_method_type,
            changed_date: self.changed_date,
            changed_date_display: self.changed_date_display,
            changed_date_value: self.changed_date_value,
            last_four_digits: self.last_four_digits,
            payment_method_email: self.payment_method_email,
            discount_total_display: self.discount_total_display,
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
            action: self.action,
            result: self.result,
        })
    }
}
