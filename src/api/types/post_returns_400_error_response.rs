pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostReturns400ErrorResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<Vec<PostReturns400ErrorResponseReturnsItem>>,
}

impl PostReturns400ErrorResponse {
    pub fn builder() -> PostReturns400ErrorResponseBuilder {
        <PostReturns400ErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturns400ErrorResponseBuilder {
    returns: Option<Vec<PostReturns400ErrorResponseReturnsItem>>,
}

impl PostReturns400ErrorResponseBuilder {
    pub fn returns(mut self, value: Vec<PostReturns400ErrorResponseReturnsItem>) -> Self {
        self.returns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturns400ErrorResponse`].
    pub fn build(self) -> Result<PostReturns400ErrorResponse, BuildError> {
        Ok(PostReturns400ErrorResponse {
            returns: self.returns,
        })
    }
}
