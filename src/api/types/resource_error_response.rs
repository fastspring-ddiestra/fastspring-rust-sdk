pub use crate::prelude::*;

/// Error body returned by the account, order, product and subscription resources.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResourceErrorResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default)]
    pub action: String,
    pub result: ResourceErrorResponseResult,
    /// Map of field name to error message.
    #[serde(default)]
    pub error: HashMap<String, String>,
}

impl ResourceErrorResponse {
    pub fn builder() -> ResourceErrorResponseBuilder {
        <ResourceErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResourceErrorResponseBuilder {
    id: Option<String>,
    account: Option<String>,
    action: Option<String>,
    result: Option<ResourceErrorResponseResult>,
    error: Option<HashMap<String, String>>,
}

impl ResourceErrorResponseBuilder {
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

    pub fn result(mut self, value: ResourceErrorResponseResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn error(mut self, value: HashMap<String, String>) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResourceErrorResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](ResourceErrorResponseBuilder::action)
    /// - [`result`](ResourceErrorResponseBuilder::result)
    /// - [`error`](ResourceErrorResponseBuilder::error)
    pub fn build(self) -> Result<ResourceErrorResponse, BuildError> {
        Ok(ResourceErrorResponse {
            id: self.id,
            account: self.account,
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            result: self
                .result
                .ok_or_else(|| BuildError::missing_field("result"))?,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
