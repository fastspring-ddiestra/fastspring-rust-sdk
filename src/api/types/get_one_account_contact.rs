pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountContact {
    /// The first name of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// The last name of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// The email address of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The company of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// The telephone number of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// A boolean indicating whether an account includes a subscription or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

impl GetOneAccountContact {
    pub fn builder() -> GetOneAccountContactBuilder {
        <GetOneAccountContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountContactBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
}

impl GetOneAccountContactBuilder {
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

    /// Consumes the builder and constructs a [`GetOneAccountContact`].
    pub fn build(self) -> Result<GetOneAccountContact, BuildError> {
        Ok(GetOneAccountContact {
            first: self.first,
            last: self.last,
            email: self.email,
            company: self.company,
            phone: self.phone,
            subscribed: self.subscribed,
        })
    }
}
