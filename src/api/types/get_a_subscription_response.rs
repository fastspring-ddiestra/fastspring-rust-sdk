pub use crate::prelude::*;

/// Response schema containing detailed subscription information.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetASubscriptionResponse {
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifier for the subscription, same as `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Indicates if the subscription is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Current state of the subscription (e.g., trial, active, canceled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Indicates if the buyer can pause the subscription.
    #[serde(rename = "isSubscriptionEligibleForPauseByBuyer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subscription_eligible_for_pause_by_buyer: Option<bool>,
    /// Indicates if a pause is scheduled for the subscription.
    #[serde(rename = "isPauseScheduled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_pause_scheduled: Option<bool>,
    /// Timestamp of the last change to the subscription in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
    /// Value of the last change timestamp in milliseconds.
    #[serde(rename = "changedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_value: Option<i64>,
    /// Value of the last change timestamp in seconds.
    #[serde(rename = "changedInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_in_seconds: Option<i64>,
    /// Human-readable display of the last change date.
    #[serde(rename = "changedDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display: Option<String>,
    /// Indicates if the subscription is live or in test mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Reason for payment decline, if applicable.
    #[serde(rename = "declineReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decline_reason: Option<String>,
    /// The payment method associated with the subscription.
    #[serde(rename = "paymentMethod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
    /// Expiry date of the payment method in MM/YY format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<String>,
    /// Last four digits of the payment card.
    #[serde(rename = "cardEnding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_ending: Option<String>,
    /// Type of payment card used (e.g., VISA, Mastercard).
    #[serde(rename = "cardType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_type: Option<String>,
    /// Currency used for subscription billing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Account ID associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Product path of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// SKU of the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Display name of the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Quantity of the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Indicates if the subscription is ad-hoc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adhoc: Option<bool>,
    /// Indicates if the subscription is set to auto-renew.
    #[serde(rename = "autoRenew")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renew: Option<bool>,
    /// Price of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Human-readable display of the subscription price.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Subscription price in the payout currency.
    #[serde(rename = "priceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_in_payout_currency: Option<f64>,
    /// Human-readable display of the subscription price in payout currency.
    #[serde(rename = "priceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_in_payout_currency_display: Option<String>,
    /// Discount amount applied to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Human-readable display of the discount amount.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount amount in the payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Human-readable display of the discount in payout currency.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Subtotal amount of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Human-readable display of the subscription subtotal.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Human-readable display of the subtotal in payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Custom attributes associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, String>>,
    /// Add-ons associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<GetASubscriptionResponseAddonsItem>>,
    /// The next charge date for the subscription (epoch time in milliseconds), or `null` when no further charge is scheduled.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
}

impl GetASubscriptionResponse {
    pub fn builder() -> GetASubscriptionResponseBuilder {
        <GetASubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetASubscriptionResponseBuilder {
    id: Option<String>,
    subscription: Option<String>,
    active: Option<bool>,
    state: Option<String>,
    is_subscription_eligible_for_pause_by_buyer: Option<bool>,
    is_pause_scheduled: Option<bool>,
    changed: Option<i64>,
    changed_value: Option<i64>,
    changed_in_seconds: Option<i64>,
    changed_display: Option<String>,
    live: Option<bool>,
    decline_reason: Option<String>,
    payment_method: Option<String>,
    expiry: Option<String>,
    card_ending: Option<String>,
    card_type: Option<String>,
    currency: Option<String>,
    account: Option<String>,
    product: Option<String>,
    sku: Option<String>,
    display: Option<String>,
    quantity: Option<i64>,
    adhoc: Option<bool>,
    auto_renew: Option<bool>,
    price: Option<f64>,
    price_display: Option<String>,
    price_in_payout_currency: Option<f64>,
    price_in_payout_currency_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    attributes: Option<HashMap<String, String>>,
    addons: Option<Vec<GetASubscriptionResponseAddonsItem>>,
    next_charge_date: Option<i64>,
}

impl GetASubscriptionResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn is_subscription_eligible_for_pause_by_buyer(mut self, value: bool) -> Self {
        self.is_subscription_eligible_for_pause_by_buyer = Some(value);
        self
    }

    pub fn is_pause_scheduled(mut self, value: bool) -> Self {
        self.is_pause_scheduled = Some(value);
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

    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }

    pub fn decline_reason(mut self, value: impl Into<String>) -> Self {
        self.decline_reason = Some(value.into());
        self
    }

    pub fn payment_method(mut self, value: impl Into<String>) -> Self {
        self.payment_method = Some(value.into());
        self
    }

    pub fn expiry(mut self, value: impl Into<String>) -> Self {
        self.expiry = Some(value.into());
        self
    }

    pub fn card_ending(mut self, value: impl Into<String>) -> Self {
        self.card_ending = Some(value.into());
        self
    }

    pub fn card_type(mut self, value: impl Into<String>) -> Self {
        self.card_type = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn adhoc(mut self, value: bool) -> Self {
        self.adhoc = Some(value);
        self
    }

    pub fn auto_renew(mut self, value: bool) -> Self {
        self.auto_renew = Some(value);
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn price_display(mut self, value: impl Into<String>) -> Self {
        self.price_display = Some(value.into());
        self
    }

    pub fn price_in_payout_currency(mut self, value: f64) -> Self {
        self.price_in_payout_currency = Some(value);
        self
    }

    pub fn price_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.price_in_payout_currency_display = Some(value.into());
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

    pub fn attributes(mut self, value: HashMap<String, String>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn addons(mut self, value: Vec<GetASubscriptionResponseAddonsItem>) -> Self {
        self.addons = Some(value);
        self
    }

    pub fn next_charge_date(mut self, value: i64) -> Self {
        self.next_charge_date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetASubscriptionResponse`].
    pub fn build(self) -> Result<GetASubscriptionResponse, BuildError> {
        Ok(GetASubscriptionResponse {
            id: self.id,
            subscription: self.subscription,
            active: self.active,
            state: self.state,
            is_subscription_eligible_for_pause_by_buyer: self
                .is_subscription_eligible_for_pause_by_buyer,
            is_pause_scheduled: self.is_pause_scheduled,
            changed: self.changed,
            changed_value: self.changed_value,
            changed_in_seconds: self.changed_in_seconds,
            changed_display: self.changed_display,
            live: self.live,
            decline_reason: self.decline_reason,
            payment_method: self.payment_method,
            expiry: self.expiry,
            card_ending: self.card_ending,
            card_type: self.card_type,
            currency: self.currency,
            account: self.account,
            product: self.product,
            sku: self.sku,
            display: self.display,
            quantity: self.quantity,
            adhoc: self.adhoc,
            auto_renew: self.auto_renew,
            price: self.price,
            price_display: self.price_display,
            price_in_payout_currency: self.price_in_payout_currency,
            price_in_payout_currency_display: self.price_in_payout_currency_display,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            attributes: self.attributes,
            addons: self.addons,
            next_charge_date: self.next_charge_date,
        })
    }
}
