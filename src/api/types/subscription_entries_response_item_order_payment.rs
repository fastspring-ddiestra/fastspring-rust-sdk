pub use crate::prelude::*;

/// Payment details for the order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderPayment {
    /// Payment type used in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Last four digits of the payment card used.
    #[serde(rename = "cardEnding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_ending: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderPayment {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderPaymentBuilder {
        <SubscriptionEntriesResponseItemOrderPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderPaymentBuilder {
    r#type: Option<String>,
    card_ending: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderPaymentBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn card_ending(mut self, value: impl Into<String>) -> Self {
        self.card_ending = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderPayment`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderPayment, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderPayment {
            r#type: self.r#type,
            card_ending: self.card_ending,
        })
    }
}
