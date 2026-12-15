pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueAsyncResponse {
    /// Unique identifier for the asynchronous job generating the revenue report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name assigned to the revenue report job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Current status of the asynchronous report generation (e.g., PROCESSING, COMPLETED, FAILED).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<PostRevenueAsyncResponseRequest>,
}

impl PostRevenueAsyncResponse {
    pub fn builder() -> PostRevenueAsyncResponseBuilder {
        <PostRevenueAsyncResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueAsyncResponseBuilder {
    id: Option<String>,
    name: Option<String>,
    status: Option<String>,
    request: Option<PostRevenueAsyncResponseRequest>,
}

impl PostRevenueAsyncResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn request(mut self, value: PostRevenueAsyncResponseRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueAsyncResponse`].
    pub fn build(self) -> Result<PostRevenueAsyncResponse, BuildError> {
        Ok(PostRevenueAsyncResponse {
            id: self.id,
            name: self.name,
            status: self.status,
            request: self.request,
        })
    }
}
