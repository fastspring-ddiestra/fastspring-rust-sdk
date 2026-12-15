pub use crate::prelude::*;

/// Information about the user who created this quote.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemCreatedBy {
    /// Company name of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Email address of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// First name of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Last name of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Phone number of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Unique user ID associated with the creator, if available.
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemCreatedBy {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemCreatedByBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemCreatedByBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemCreatedByBuilder {
    company: Option<String>,
    email: Option<String>,
    first: Option<String>,
    last: Option<String>,
    phone: Option<String>,
    user_id: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemCreatedByBuilder {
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

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemCreatedBy`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbeddedQuotesItemCreatedBy, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemCreatedBy {
            company: self.company,
            email: self.email,
            first: self.first,
            last: self.last,
            phone: self.phone,
            user_id: self.user_id,
        })
    }
}
