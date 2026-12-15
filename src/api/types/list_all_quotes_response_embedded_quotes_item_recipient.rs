pub use crate::prelude::*;

/// Recipient information for the quote.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemRecipient {
    /// Recipient's company name, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Recipient's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Recipient's first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Recipient's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Recipient's phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Unique user ID for the recipient, if any.
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemRecipient {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemRecipientBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemRecipientBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemRecipientBuilder {
    company: Option<String>,
    email: Option<String>,
    first: Option<String>,
    last: Option<String>,
    phone: Option<String>,
    user_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemRecipientBuilder {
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

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemRecipient`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbeddedQuotesItemRecipient, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemRecipient {
            company: self.company,
            email: self.email,
            first: self.first,
            last: self.last,
            phone: self.phone,
            user_id: self.user_id,
        })
    }
}
