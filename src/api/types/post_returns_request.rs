pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsRequest {
    #[serde(default)]
    pub returns: Vec<PostReturnsRequestReturnsItem>,
}

impl PostReturnsRequest {
    pub fn builder() -> PostReturnsRequestBuilder {
        <PostReturnsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsRequestBuilder {
    returns: Option<Vec<PostReturnsRequestReturnsItem>>,
}

impl PostReturnsRequestBuilder {
    pub fn returns(mut self, value: Vec<PostReturnsRequestReturnsItem>) -> Self {
        self.returns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`returns`](PostReturnsRequestBuilder::returns)
    pub fn build(self) -> Result<PostReturnsRequest, BuildError> {
        Ok(PostReturnsRequest {
            returns: self
                .returns
                .ok_or_else(|| BuildError::missing_field("returns"))?,
        })
    }
}
