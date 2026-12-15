pub use crate::prelude::*;

/// Payment details associated with the return.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetReturnsResponseReturnsItemPayment {
    /// Type of payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Last four digits of the card used for the payment.
    #[serde(rename = "cardEnding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_ending: Option<String>,
}

impl GetReturnsResponseReturnsItemPayment {
    pub fn builder() -> GetReturnsResponseReturnsItemPaymentBuilder {
        <GetReturnsResponseReturnsItemPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetReturnsResponseReturnsItemPaymentBuilder {
    r#type: Option<String>,
    card_ending: Option<String>,
}

impl GetReturnsResponseReturnsItemPaymentBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn card_ending(mut self, value: impl Into<String>) -> Self {
        self.card_ending = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetReturnsResponseReturnsItemPayment`].
    pub fn build(self) -> Result<GetReturnsResponseReturnsItemPayment, BuildError> {
        Ok(GetReturnsResponseReturnsItemPayment {
            r#type: self.r#type,
            card_ending: self.card_ending,
        })
    }
}
