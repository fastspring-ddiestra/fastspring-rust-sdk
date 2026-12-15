pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllAccounts {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The page number of results returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The limit of how many objects were returned per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next page number of results returned.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<i64>,
    /// The total number of accounts returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Either a list of account ID strings (when the call was made with no filter parameters) or a list of full account objects (when the call was made with a filter such as `email`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<GetAllAccountsAccountsItem>>,
}

impl GetAllAccounts {
    pub fn builder() -> GetAllAccountsBuilder {
        <GetAllAccountsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllAccountsBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    total: Option<i64>,
    accounts: Option<Vec<GetAllAccountsAccountsItem>>,
}

impl GetAllAccountsBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn next_page(mut self, value: i64) -> Self {
        self.next_page = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn accounts(mut self, value: Vec<GetAllAccountsAccountsItem>) -> Self {
        self.accounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllAccounts`].
    pub fn build(self) -> Result<GetAllAccounts, BuildError> {
        Ok(GetAllAccounts {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            total: self.total,
            accounts: self.accounts,
        })
    }
}
