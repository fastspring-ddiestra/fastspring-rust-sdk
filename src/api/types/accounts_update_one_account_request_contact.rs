pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOneAccountRequestContact {
    /// The first name of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// The last name of the designated account contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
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

impl UpdateOneAccountRequestContact {
    pub fn builder() -> UpdateOneAccountRequestContactBuilder {
        <UpdateOneAccountRequestContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOneAccountRequestContactBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
}

impl UpdateOneAccountRequestContactBuilder {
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

    /// Consumes the builder and constructs a [`UpdateOneAccountRequestContact`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](UpdateOneAccountRequestContactBuilder::email)
    pub fn build(self) -> Result<UpdateOneAccountRequestContact, BuildError> {
        Ok(UpdateOneAccountRequestContact {
            first: self.first,
            last: self.last,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            company: self.company,
            phone: self.phone,
        })
    }
}
