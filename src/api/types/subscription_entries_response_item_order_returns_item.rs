pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionEntriesResponseItemOrderReturnsItem {
    /// Return identifier for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<String>,
    /// Amount returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// Amount returned displayed in currency format.
    #[serde(rename = "amountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_display: Option<String>,
    /// Amount returned in payout currency.
    #[serde(rename = "amountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount_in_payout_currency: Option<f64>,
    /// Display format of the amount in payout currency.
    #[serde(rename = "amountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_in_payout_currency_display: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderReturnsItem {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderReturnsItemBuilder {
        <SubscriptionEntriesResponseItemOrderReturnsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderReturnsItemBuilder {
    r#return: Option<String>,
    amount: Option<f64>,
    amount_display: Option<String>,
    amount_in_payout_currency: Option<f64>,
    amount_in_payout_currency_display: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderReturnsItemBuilder {
    pub fn r#return(mut self, value: impl Into<String>) -> Self {
        self.r#return = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn amount_display(mut self, value: impl Into<String>) -> Self {
        self.amount_display = Some(value.into());
        self
    }

    pub fn amount_in_payout_currency(mut self, value: f64) -> Self {
        self.amount_in_payout_currency = Some(value);
        self
    }

    pub fn amount_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.amount_in_payout_currency_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderReturnsItem`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderReturnsItem, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderReturnsItem {
            r#return: self.r#return,
            amount: self.amount,
            amount_display: self.amount_display,
            amount_in_payout_currency: self.amount_in_payout_currency,
            amount_in_payout_currency_display: self.amount_in_payout_currency_display,
        })
    }
}
