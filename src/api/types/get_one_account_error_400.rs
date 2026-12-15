pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountError400 {
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The outcome of the API request, indicating an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<GetOneAccountError400Error>,
}

impl GetOneAccountError400 {
    pub fn builder() -> GetOneAccountError400Builder {
        <GetOneAccountError400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountError400Builder {
    id: Option<String>,
    account: Option<String>,
    action: Option<String>,
    result: Option<String>,
    error: Option<GetOneAccountError400Error>,
}

impl GetOneAccountError400Builder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: GetOneAccountError400Error) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccountError400`].
    pub fn build(self) -> Result<GetOneAccountError400, BuildError> {
        Ok(GetOneAccountError400 {
            id: self.id,
            account: self.account,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
