pub use crate::prelude::*;

/// Recipient details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseRecipient {
    /// Recipient's first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Recipient's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Recipient's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Company name associated with the recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Recipient's phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Whether the recipient is subscribed to updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Account identifier associated with the recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Address details of the recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<SubscriptionEntriesResponseRecipientAddress>,
}

impl SubscriptionEntriesResponseRecipient {
    pub fn builder() -> SubscriptionEntriesResponseRecipientBuilder {
        <SubscriptionEntriesResponseRecipientBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseRecipientBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
    account: Option<String>,
    address: Option<SubscriptionEntriesResponseRecipientAddress>,
}

impl SubscriptionEntriesResponseRecipientBuilder {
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

    pub fn address(mut self, value: SubscriptionEntriesResponseRecipientAddress) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseRecipient`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseRecipient, BuildError> {
        Ok(SubscriptionEntriesResponseRecipient {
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
