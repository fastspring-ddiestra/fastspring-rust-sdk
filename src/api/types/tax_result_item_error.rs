pub use crate::prelude::*;

/// Error payload when previewing the item failed. Present only on items that could not be evaluated.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaxResultItemError {
    /// Human-readable error message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl TaxResultItemError {
    pub fn builder() -> TaxResultItemErrorBuilder {
        <TaxResultItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxResultItemErrorBuilder {
    message: Option<String>,
}

impl TaxResultItemErrorBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaxResultItemError`].
    pub fn build(self) -> Result<TaxResultItemError, BuildError> {
        Ok(TaxResultItemError {
            message: self.message,
        })
    }
}
