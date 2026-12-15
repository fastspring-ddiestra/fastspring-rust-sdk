pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetReturnsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<Vec<GetReturnsResponseReturnsItem>>,
}

impl GetReturnsResponse {
    pub fn builder() -> GetReturnsResponseBuilder {
        <GetReturnsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetReturnsResponseBuilder {
    returns: Option<Vec<GetReturnsResponseReturnsItem>>,
}

impl GetReturnsResponseBuilder {
    pub fn returns(mut self, value: Vec<GetReturnsResponseReturnsItem>) -> Self {
        self.returns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetReturnsResponse`].
    pub fn build(self) -> Result<GetReturnsResponse, BuildError> {
        Ok(GetReturnsResponse {
            returns: self.returns,
        })
    }
}
