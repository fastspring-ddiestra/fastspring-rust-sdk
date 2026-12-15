pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CouponsRetrieveQueryRequest {
    /// When `true`, expands product path identifiers to full product objects in the `products` array of the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<bool>,
}

impl CouponsRetrieveQueryRequest {
    pub fn builder() -> CouponsRetrieveQueryRequestBuilder {
        <CouponsRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponsRetrieveQueryRequestBuilder {
    expand: Option<bool>,
}

impl CouponsRetrieveQueryRequestBuilder {
    pub fn expand(mut self, value: bool) -> Self {
        self.expand = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CouponsRetrieveQueryRequest`].
    pub fn build(self) -> Result<CouponsRetrieveQueryRequest, BuildError> {
        Ok(CouponsRetrieveQueryRequest {
            expand: self.expand,
        })
    }
}
