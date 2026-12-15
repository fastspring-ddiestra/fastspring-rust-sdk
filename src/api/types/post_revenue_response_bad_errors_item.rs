pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueResponseBadErrorsItem {
    /// A code representing the specific error condition.
    #[serde(rename = "errorCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// The name of the field or property involved in the error, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// A description of this specific error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The value that was rejected or caused the error, if any.
    #[serde(rename = "rejectedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected_value: Option<String>,
}

impl PostRevenueResponseBadErrorsItem {
    pub fn builder() -> PostRevenueResponseBadErrorsItemBuilder {
        <PostRevenueResponseBadErrorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueResponseBadErrorsItemBuilder {
    error_code: Option<String>,
    field: Option<String>,
    message: Option<String>,
    rejected_value: Option<String>,
}

impl PostRevenueResponseBadErrorsItemBuilder {
    pub fn error_code(mut self, value: impl Into<String>) -> Self {
        self.error_code = Some(value.into());
        self
    }

    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn rejected_value(mut self, value: impl Into<String>) -> Self {
        self.rejected_value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueResponseBadErrorsItem`].
    pub fn build(self) -> Result<PostRevenueResponseBadErrorsItem, BuildError> {
        Ok(PostRevenueResponseBadErrorsItem {
            error_code: self.error_code,
            field: self.field,
            message: self.message,
            rejected_value: self.rejected_value,
        })
    }
}
