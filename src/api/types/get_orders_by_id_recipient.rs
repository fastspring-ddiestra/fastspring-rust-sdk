pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdRecipient {
    /// Recipient first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Recipient last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Recipient email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Recipient associated company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Recipient phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Indicates if customer is subscribed to updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// FastSpring-generated customer account ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<GetOrdersByIdRecipientAddress>,
}

impl GetOrdersByIdRecipient {
    pub fn builder() -> GetOrdersByIdRecipientBuilder {
        <GetOrdersByIdRecipientBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdRecipientBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
    account: Option<String>,
    address: Option<GetOrdersByIdRecipientAddress>,
}

impl GetOrdersByIdRecipientBuilder {
    pub fn first(mut self, value: impl Into<String>) -> Self {
        self.first = Some(value.into());
        self
    }

    pub fn last(mut self, value: impl Into<String>) -> Self {
        self.last = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn address(mut self, value: GetOrdersByIdRecipientAddress) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdRecipient`].
    pub fn build(self) -> Result<GetOrdersByIdRecipient, BuildError> {
        Ok(GetOrdersByIdRecipient {
            first: self.first,
            last: self.last,
            email: self.email,
            company: self.company,
            phone: self.phone,
            subscribed: self.subscribed,
            account: self.account,
            address: self.address,
        })
    }
}
