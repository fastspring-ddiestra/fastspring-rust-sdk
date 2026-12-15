pub use crate::prelude::*;

/// Details about the transaction's payment method.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdPayment {
    /// Payment method used for the order, such as "paypal", "amazon", "applepay", "creditcard", "kakaopay", "test", "bank", "alipay", "purchase-order", or "free".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Appears when payment.type = creditcard. Type of credit or debit card used for the order, such as "visa", "mastercard", "amex", "discover", "jcb", "carteblanche", "dinersclub", or "unionpay".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creditcard: Option<String>,
    /// Appears when payment.type = bank. Type of bank transfer used to pay for the order, such as "wire", "brazilwire", "ideal", "giropay", "sofort", "ecard", "sepa", or "alipay".
    #[serde(rename = "cardEnding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_ending: Option<String>,
    /// Appears when payment.type = creditcard. Last four digits of the card number used for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank: Option<String>,
}

impl GetOrdersByIdPayment {
    pub fn builder() -> GetOrdersByIdPaymentBuilder {
        <GetOrdersByIdPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdPaymentBuilder {
    r#type: Option<String>,
    creditcard: Option<String>,
    card_ending: Option<String>,
    bank: Option<String>,
}

impl GetOrdersByIdPaymentBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn creditcard(mut self, value: impl Into<String>) -> Self {
        self.creditcard = Some(value.into());
        self
    }

    pub fn card_ending(mut self, value: impl Into<String>) -> Self {
        self.card_ending = Some(value.into());
        self
    }

    pub fn bank(mut self, value: impl Into<String>) -> Self {
        self.bank = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdPayment`].
    pub fn build(self) -> Result<GetOrdersByIdPayment, BuildError> {
        Ok(GetOrdersByIdPayment {
            r#type: self.r#type,
            creditcard: self.creditcard,
            card_ending: self.card_ending,
            bank: self.bank,
        })
    }
}
