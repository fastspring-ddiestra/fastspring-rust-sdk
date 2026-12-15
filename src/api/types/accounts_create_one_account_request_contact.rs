pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOneAccountRequestContact {
    /// The first name of the designated account contact.
    #[serde(default)]
    pub first: String,
    /// The last name of the designated account contact.
    #[serde(default)]
    pub last: String,
    /// The email address of the designated account contact.
    #[serde(default)]
    pub email: String,
    /// The company of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// The telephone number of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

impl CreateOneAccountRequestContact {
    pub fn builder() -> CreateOneAccountRequestContactBuilder {
        <CreateOneAccountRequestContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOneAccountRequestContactBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
}

impl CreateOneAccountRequestContactBuilder {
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

    /// Consumes the builder and constructs a [`CreateOneAccountRequestContact`].
    /// This method will fail if any of the following fields are not set:
    /// - [`first`](CreateOneAccountRequestContactBuilder::first)
    /// - [`last`](CreateOneAccountRequestContactBuilder::last)
    /// - [`email`](CreateOneAccountRequestContactBuilder::email)
    pub fn build(self) -> Result<CreateOneAccountRequestContact, BuildError> {
        Ok(CreateOneAccountRequestContact {
            first: self
                .first
                .ok_or_else(|| BuildError::missing_field("first"))?,
            last: self.last.ok_or_else(|| BuildError::missing_field("last"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            company: self.company,
            phone: self.phone,
        })
    }
}
