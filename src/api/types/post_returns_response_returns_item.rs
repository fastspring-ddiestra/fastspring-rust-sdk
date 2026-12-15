pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsResponseReturnsItem {
    /// Unique identifier to reference a specific return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<String>,
    /// Quote identifier associated with the return, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// Reference code for the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Indicates whether the return process has been completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<bool>,
    /// Timestamp indicating when the return was last changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub changed: Option<f64>,
    /// Value representing when the return was changed.
    #[serde(rename = "changedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub changed_value: Option<f64>,
    /// Timestamp in seconds indicating when the return was changed.
    #[serde(rename = "changedInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub changed_in_seconds: Option<f64>,
    /// Formatted display date for when the return was changed.
    #[serde(rename = "changedDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display: Option<String>,
    /// ISO8601 formatted date for when the return was changed.
    #[serde(rename = "changedDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_iso8601: Option<String>,
    /// Indicates if the return is live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Identifier for the account associated with the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Currency of the return amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Currency in which the payout is made.
    #[serde(rename = "payoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_currency: Option<String>,
    /// Total return amount.
    #[serde(rename = "totalReturn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_return: Option<f64>,
    /// Formatted display of the total return amount.
    #[serde(rename = "totalReturnDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_return_display: Option<String>,
    /// Total return amount in payout currency.
    #[serde(rename = "totalReturnInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_return_in_payout_currency: Option<f64>,
    /// Formatted display of the total return amount in payout currency.
    #[serde(rename = "totalReturnInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_return_in_payout_currency_display: Option<String>,
    /// Tax amount on the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Formatted display of the tax amount on the return.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Tax amount in payout currency.
    #[serde(rename = "taxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_in_payout_currency: Option<f64>,
    /// Formatted display of the tax amount in payout currency.
    #[serde(rename = "taxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_in_payout_currency_display: Option<String>,
    /// Subtotal amount of the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display of the subtotal amount.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount in payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted display of the subtotal amount in payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Total refund amount in payout currency.
    #[serde(rename = "totalRefundInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_refund_in_payout_currency: Option<f64>,
    /// Payment details associated with the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<PostReturnsResponseReturnsItemPayment>,
    /// Reason for the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Additional notes regarding the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Type of the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Type of performer handling the refund.
    #[serde(rename = "refundPerformerType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_performer_type: Option<String>,
    /// Source component of the refund.
    #[serde(rename = "refundSourceComponent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_source_component: Option<String>,
    /// Original order details associated with the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original: Option<PostReturnsResponseReturnsItemOriginal>,
    /// Customer details associated with the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<PostReturnsResponseReturnsItemCustomer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PostReturnsResponseReturnsItemItemsItem>>,
    /// Identifier of the performer handling the refund.
    #[serde(rename = "refundPerformer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_performer: Option<String>,
    /// Action taken for the refund.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Result of the refund action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl PostReturnsResponseReturnsItem {
    pub fn builder() -> PostReturnsResponseReturnsItemBuilder {
        <PostReturnsResponseReturnsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseReturnsItemBuilder {
    r#return: Option<String>,
    quote: Option<String>,
    reference: Option<String>,
    completed: Option<bool>,
    changed: Option<f64>,
    changed_value: Option<f64>,
    changed_in_seconds: Option<f64>,
    changed_display: Option<String>,
    changed_display_iso8601: Option<String>,
    live: Option<bool>,
    account: Option<String>,
    currency: Option<String>,
    payout_currency: Option<String>,
    total_return: Option<f64>,
    total_return_display: Option<String>,
    total_return_in_payout_currency: Option<f64>,
    total_return_in_payout_currency_display: Option<String>,
    tax: Option<f64>,
    tax_display: Option<String>,
    tax_in_payout_currency: Option<f64>,
    tax_in_payout_currency_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    total_refund_in_payout_currency: Option<f64>,
    payment: Option<PostReturnsResponseReturnsItemPayment>,
    reason: Option<String>,
    note: Option<String>,
    r#type: Option<String>,
    refund_performer_type: Option<String>,
    refund_source_component: Option<String>,
    original: Option<PostReturnsResponseReturnsItemOriginal>,
    customer: Option<PostReturnsResponseReturnsItemCustomer>,
    items: Option<Vec<PostReturnsResponseReturnsItemItemsItem>>,
    refund_performer: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl PostReturnsResponseReturnsItemBuilder {
    pub fn r#return(mut self, value: impl Into<String>) -> Self {
        self.r#return = Some(value.into());
        self
    }

    pub fn quote(mut self, value: impl Into<String>) -> Self {
        self.quote = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn completed(mut self, value: bool) -> Self {
        self.completed = Some(value);
        self
    }

    pub fn changed(mut self, value: f64) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn changed_value(mut self, value: f64) -> Self {
        self.changed_value = Some(value);
        self
    }

    pub fn changed_in_seconds(mut self, value: f64) -> Self {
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

    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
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

    pub fn total_return(mut self, value: f64) -> Self {
        self.total_return = Some(value);
        self
    }

    pub fn total_return_display(mut self, value: impl Into<String>) -> Self {
        self.total_return_display = Some(value.into());
        self
    }

    pub fn total_return_in_payout_currency(mut self, value: f64) -> Self {
        self.total_return_in_payout_currency = Some(value);
        self
    }

    pub fn total_return_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.total_return_in_payout_currency_display = Some(value.into());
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

    pub fn total_refund_in_payout_currency(mut self, value: f64) -> Self {
        self.total_refund_in_payout_currency = Some(value);
        self
    }

    pub fn payment(mut self, value: PostReturnsResponseReturnsItemPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn refund_performer_type(mut self, value: impl Into<String>) -> Self {
        self.refund_performer_type = Some(value.into());
        self
    }

    pub fn refund_source_component(mut self, value: impl Into<String>) -> Self {
        self.refund_source_component = Some(value.into());
        self
    }

    pub fn original(mut self, value: PostReturnsResponseReturnsItemOriginal) -> Self {
        self.original = Some(value);
        self
    }

    pub fn customer(mut self, value: PostReturnsResponseReturnsItemCustomer) -> Self {
        self.customer = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<PostReturnsResponseReturnsItemItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn refund_performer(mut self, value: impl Into<String>) -> Self {
        self.refund_performer = Some(value.into());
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

    /// Consumes the builder and constructs a [`PostReturnsResponseReturnsItem`].
    pub fn build(self) -> Result<PostReturnsResponseReturnsItem, BuildError> {
        Ok(PostReturnsResponseReturnsItem {
            r#return: self.r#return,
            quote: self.quote,
            reference: self.reference,
            completed: self.completed,
            changed: self.changed,
            changed_value: self.changed_value,
            changed_in_seconds: self.changed_in_seconds,
            changed_display: self.changed_display,
            changed_display_iso8601: self.changed_display_iso8601,
            live: self.live,
            account: self.account,
            currency: self.currency,
            payout_currency: self.payout_currency,
            total_return: self.total_return,
            total_return_display: self.total_return_display,
            total_return_in_payout_currency: self.total_return_in_payout_currency,
            total_return_in_payout_currency_display: self.total_return_in_payout_currency_display,
            tax: self.tax,
            tax_display: self.tax_display,
            tax_in_payout_currency: self.tax_in_payout_currency,
            tax_in_payout_currency_display: self.tax_in_payout_currency_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            total_refund_in_payout_currency: self.total_refund_in_payout_currency,
            payment: self.payment,
            reason: self.reason,
            note: self.note,
            r#type: self.r#type,
            refund_performer_type: self.refund_performer_type,
            refund_source_component: self.refund_source_component,
            original: self.original,
            customer: self.customer,
            items: self.items,
            refund_performer: self.refund_performer,
            action: self.action,
            result: self.result,
        })
    }
}
