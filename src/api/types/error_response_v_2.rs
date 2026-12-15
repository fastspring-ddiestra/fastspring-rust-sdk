pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ErrorResponseV2 {
    /// Machine-readable error code
    #[serde(default)]
    pub code: String,
    /// Human-readable error description
    #[serde(default)]
    pub message: String,
}

impl ErrorResponseV2 {
    pub fn builder() -> ErrorResponseV2Builder {
        <ErrorResponseV2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ErrorResponseV2Builder {
    code: Option<String>,
    message: Option<String>,
}

impl ErrorResponseV2Builder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ErrorResponseV2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](ErrorResponseV2Builder::code)
    /// - [`message`](ErrorResponseV2Builder::message)
    pub fn build(self) -> Result<ErrorResponseV2, BuildError> {
        Ok(ErrorResponseV2 {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
