pub use crate::prelude::*;

/// Error payload returned when the request body is invalid (e.g., missing required group fields).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaxErrorResponse400 {
    /// Action identifier for the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Outcome of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Error details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TaxErrorResponse400Error>,
}

impl TaxErrorResponse400 {
    pub fn builder() -> TaxErrorResponse400Builder {
        <TaxErrorResponse400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxErrorResponse400Builder {
    action: Option<String>,
    result: Option<String>,
    error: Option<TaxErrorResponse400Error>,
}

impl TaxErrorResponse400Builder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: TaxErrorResponse400Error) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxErrorResponse400`].
    pub fn build(self) -> Result<TaxErrorResponse400, BuildError> {
        Ok(TaxErrorResponse400 {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
