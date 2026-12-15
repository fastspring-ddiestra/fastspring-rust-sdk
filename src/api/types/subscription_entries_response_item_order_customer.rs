pub use crate::prelude::*;

/// Customer details associated with the order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderCustomer {
    /// Customer's first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Customer's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Customer's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Company name associated with the customer, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Customer's phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Whether the customer is subscribed to updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

impl SubscriptionEntriesResponseItemOrderCustomer {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderCustomerBuilder {
        <SubscriptionEntriesResponseItemOrderCustomerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderCustomerBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
}

impl SubscriptionEntriesResponseItemOrderCustomerBuilder {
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

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderCustomer`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderCustomer, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderCustomer {
            first: self.first,
            last: self.last,
            email: self.email,
            company: self.company,
            phone: self.phone,
            subscribed: self.subscribed,
        })
    }
}
