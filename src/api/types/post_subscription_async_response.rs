pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostSubscriptionAsyncResponse {
    /// Unique identifier for the asynchronous job generating the subscription report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name assigned to the subscription report job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Current status of the asynchronous report generation (e.g., PROCESSING, COMPLETED, FAILED).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<PostSubscriptionAsyncResponseRequest>,
}

impl PostSubscriptionAsyncResponse {
    pub fn builder() -> PostSubscriptionAsyncResponseBuilder {
        <PostSubscriptionAsyncResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostSubscriptionAsyncResponseBuilder {
    id: Option<String>,
    name: Option<String>,
    status: Option<String>,
    request: Option<PostSubscriptionAsyncResponseRequest>,
}

impl PostSubscriptionAsyncResponseBuilder {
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

    pub fn request(mut self, value: PostSubscriptionAsyncResponseRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostSubscriptionAsyncResponse`].
    pub fn build(self) -> Result<PostSubscriptionAsyncResponse, BuildError> {
        Ok(PostSubscriptionAsyncResponse {
            id: self.id,
            name: self.name,
            status: self.status,
            request: self.request,
        })
    }
}
