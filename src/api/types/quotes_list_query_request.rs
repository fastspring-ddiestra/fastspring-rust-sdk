pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuotesListQueryRequest {
    /// Email address of the user who created the quote.
    #[serde(rename = "createdEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_email: Option<String>,
    /// If set to `true`, only the quote ID is returned in the response.
    #[serde(rename = "onlyQuoteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_quote_id: Option<bool>,
    /// Filter results by specific status values.
    #[serde(default)]
    pub statuses: Vec<Option<ListQuotesRequestStatusesItem>>,
}

impl QuotesListQueryRequest {
    pub fn builder() -> QuotesListQueryRequestBuilder {
        <QuotesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuotesListQueryRequestBuilder {
    created_email: Option<String>,
    only_quote_id: Option<bool>,
    statuses: Option<Vec<Option<ListQuotesRequestStatusesItem>>>,
}

impl QuotesListQueryRequestBuilder {
    pub fn created_email(mut self, value: impl Into<String>) -> Self {
        self.created_email = Some(value.into());
        self
    }

    pub fn only_quote_id(mut self, value: bool) -> Self {
        self.only_quote_id = Some(value);
        self
    }

    pub fn statuses(mut self, value: Vec<Option<ListQuotesRequestStatusesItem>>) -> Self {
        self.statuses = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuotesListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`statuses`](QuotesListQueryRequestBuilder::statuses)
    pub fn build(self) -> Result<QuotesListQueryRequest, BuildError> {
        Ok(QuotesListQueryRequest {
            created_email: self.created_email,
            only_quote_id: self.only_quote_id,
            statuses: self
                .statuses
                .ok_or_else(|| BuildError::missing_field("statuses"))?,
        })
    }
}
