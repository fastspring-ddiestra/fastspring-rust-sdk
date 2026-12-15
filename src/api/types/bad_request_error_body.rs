pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BadRequestErrorBody {
    /// The action attempted by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates an error occurred during the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Detailed error messages for the invalid fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BadRequestErrorBodyError>,
}

impl BadRequestErrorBody {
    pub fn builder() -> BadRequestErrorBodyBuilder {
        <BadRequestErrorBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BadRequestErrorBodyBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<BadRequestErrorBodyError>,
}

impl BadRequestErrorBodyBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: BadRequestErrorBodyError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BadRequestErrorBody`].
    pub fn build(self) -> Result<BadRequestErrorBody, BuildError> {
        Ok(BadRequestErrorBody {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
