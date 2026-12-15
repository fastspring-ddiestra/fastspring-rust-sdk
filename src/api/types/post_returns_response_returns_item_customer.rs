pub use crate::prelude::*;

/// Customer details associated with the return.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostReturnsResponseReturnsItemCustomer {
    /// Customer's first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Customer's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Customer's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Customer's company name, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Customer's phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Indicates if the customer is subscribed to marketing emails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

impl PostReturnsResponseReturnsItemCustomer {
    pub fn builder() -> PostReturnsResponseReturnsItemCustomerBuilder {
        <PostReturnsResponseReturnsItemCustomerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseReturnsItemCustomerBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
}

impl PostReturnsResponseReturnsItemCustomerBuilder {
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

    /// Consumes the builder and constructs a [`PostReturnsResponseReturnsItemCustomer`].
    pub fn build(self) -> Result<PostReturnsResponseReturnsItemCustomer, BuildError> {
        Ok(PostReturnsResponseReturnsItemCustomer {
            first: self.first,
            last: self.last,
            email: self.email,
            company: self.company,
            phone: self.phone,
            subscribed: self.subscribed,
        })
    }
}
