pub use crate::prelude::*;

/// Recipient (contact) information for the quote.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateQuoteRequestRecipient {
    /// Recipient's company name, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Recipient's email address.
    #[serde(default)]
    pub email: String,
    /// Recipient's first name.
    #[serde(default)]
    pub first: String,
    /// Recipient's last name.
    #[serde(default)]
    pub last: String,
    /// Phone number of the contact, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

impl CreateQuoteRequestRecipient {
    pub fn builder() -> CreateQuoteRequestRecipientBuilder {
        <CreateQuoteRequestRecipientBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteRequestRecipientBuilder {
    company: Option<String>,
    email: Option<String>,
    first: Option<String>,
    last: Option<String>,
    phone: Option<String>,
}

impl CreateQuoteRequestRecipientBuilder {
    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first(mut self, value: impl Into<String>) -> Self {
        self.first = Some(value.into());
        self
    }

    pub fn last(mut self, value: impl Into<String>) -> Self {
        self.last = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteRequestRecipient`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](CreateQuoteRequestRecipientBuilder::email)
    /// - [`first`](CreateQuoteRequestRecipientBuilder::first)
    /// - [`last`](CreateQuoteRequestRecipientBuilder::last)
    pub fn build(self) -> Result<CreateQuoteRequestRecipient, BuildError> {
        Ok(CreateQuoteRequestRecipient {
            company: self.company,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            first: self
                .first
                .ok_or_else(|| BuildError::missing_field("first"))?,
            last: self.last.ok_or_else(|| BuildError::missing_field("last"))?,
            phone: self.phone,
        })
    }
}
