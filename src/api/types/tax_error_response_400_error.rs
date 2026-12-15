pub use crate::prelude::*;

/// Error details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaxErrorResponse400Error {
    /// Human-readable message describing the validation error. The message may include an index indicating which group failed validation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl TaxErrorResponse400Error {
    pub fn builder() -> TaxErrorResponse400ErrorBuilder {
        <TaxErrorResponse400ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxErrorResponse400ErrorBuilder {
    message: Option<String>,
}

impl TaxErrorResponse400ErrorBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaxErrorResponse400Error`].
    pub fn build(self) -> Result<TaxErrorResponse400Error, BuildError> {
        Ok(TaxErrorResponse400Error {
            message: self.message,
        })
    }
}
