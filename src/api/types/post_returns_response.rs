pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<Vec<PostReturnsResponseReturnsItem>>,
}

impl PostReturnsResponse {
    pub fn builder() -> PostReturnsResponseBuilder {
        <PostReturnsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseBuilder {
    returns: Option<Vec<PostReturnsResponseReturnsItem>>,
}

impl PostReturnsResponseBuilder {
    pub fn returns(mut self, value: Vec<PostReturnsResponseReturnsItem>) -> Self {
        self.returns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsResponse`].
    pub fn build(self) -> Result<PostReturnsResponse, BuildError> {
        Ok(PostReturnsResponse {
            returns: self.returns,
        })
    }
}
