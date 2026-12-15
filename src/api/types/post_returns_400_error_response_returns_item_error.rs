pub use crate::prelude::*;

/// Map of error codes (or field names) to human-readable messages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostReturns400ErrorResponseReturnsItemError {
    /// Error message related to the order return request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

impl PostReturns400ErrorResponseReturnsItemError {
    pub fn builder() -> PostReturns400ErrorResponseReturnsItemErrorBuilder {
        <PostReturns400ErrorResponseReturnsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturns400ErrorResponseReturnsItemErrorBuilder {
    product: Option<String>,
}

impl PostReturns400ErrorResponseReturnsItemErrorBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PostReturns400ErrorResponseReturnsItemError`].
    pub fn build(self) -> Result<PostReturns400ErrorResponseReturnsItemError, BuildError> {
        Ok(PostReturns400ErrorResponseReturnsItemError {
            product: self.product,
        })
    }
}
