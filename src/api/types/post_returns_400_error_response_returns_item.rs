pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostReturns400ErrorResponseReturnsItem {
    /// The action performed on the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Unique identifier for the return attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Map of error codes (or field names) to human-readable messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PostReturns400ErrorResponseReturnsItemError>,
}

impl PostReturns400ErrorResponseReturnsItem {
    pub fn builder() -> PostReturns400ErrorResponseReturnsItemBuilder {
        <PostReturns400ErrorResponseReturnsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturns400ErrorResponseReturnsItemBuilder {
    action: Option<String>,
    r#return: Option<String>,
    result: Option<String>,
    error: Option<PostReturns400ErrorResponseReturnsItemError>,
}

impl PostReturns400ErrorResponseReturnsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn r#return(mut self, value: impl Into<String>) -> Self {
        self.r#return = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: PostReturns400ErrorResponseReturnsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturns400ErrorResponseReturnsItem`].
    pub fn build(self) -> Result<PostReturns400ErrorResponseReturnsItem, BuildError> {
        Ok(PostReturns400ErrorResponseReturnsItem {
            action: self.action,
            r#return: self.r#return,
            result: self.result,
            error: self.error,
        })
    }
}
