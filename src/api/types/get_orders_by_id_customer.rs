pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdCustomer {
    /// Customer first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Customer last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Customer email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Customer phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Indicates if customer is subscribed to updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

impl GetOrdersByIdCustomer {
    pub fn builder() -> GetOrdersByIdCustomerBuilder {
        <GetOrdersByIdCustomerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdCustomerBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
}

impl GetOrdersByIdCustomerBuilder {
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

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdCustomer`].
    pub fn build(self) -> Result<GetOrdersByIdCustomer, BuildError> {
        Ok(GetOrdersByIdCustomer {
            first: self.first,
            last: self.last,
            email: self.email,
            phone: self.phone,
            subscribed: self.subscribed,
        })
    }
}
