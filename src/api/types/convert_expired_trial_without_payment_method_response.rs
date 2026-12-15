pub use crate::prelude::*;

/// Response schema for reactivating a trial subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConvertExpiredTrialWithoutPaymentMethodResponse {
    /// Unique identifier for the reactivation session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The currency used for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Timestamp (in milliseconds) when the session expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<i64>,
    /// Unique identifier for the order, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Unique identifier for the buyer's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Subtotal amount for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// List of items associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem>>,
}

impl ConvertExpiredTrialWithoutPaymentMethodResponse {
    pub fn builder() -> ConvertExpiredTrialWithoutPaymentMethodResponseBuilder {
        <ConvertExpiredTrialWithoutPaymentMethodResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertExpiredTrialWithoutPaymentMethodResponseBuilder {
    id: Option<String>,
    currency: Option<String>,
    expires: Option<i64>,
    order: Option<String>,
    account: Option<String>,
    subtotal: Option<f64>,
    items: Option<Vec<ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem>>,
}

impl ConvertExpiredTrialWithoutPaymentMethodResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn expires(mut self, value: i64) -> Self {
        self.expires = Some(value);
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn subtotal(mut self, value: f64) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn items(
        mut self,
        value: Vec<ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem>,
    ) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvertExpiredTrialWithoutPaymentMethodResponse`].
    pub fn build(self) -> Result<ConvertExpiredTrialWithoutPaymentMethodResponse, BuildError> {
        Ok(ConvertExpiredTrialWithoutPaymentMethodResponse {
            id: self.id,
            currency: self.currency,
            expires: self.expires,
            order: self.order,
            account: self.account,
            subtotal: self.subtotal,
            items: self.items,
        })
    }
}
