pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountError400Error {
    /// A message describing the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

impl GetOneAccountError400Error {
    pub fn builder() -> GetOneAccountError400ErrorBuilder {
        <GetOneAccountError400ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountError400ErrorBuilder {
    account: Option<String>,
}

impl GetOneAccountError400ErrorBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccountError400Error`].
    pub fn build(self) -> Result<GetOneAccountError400Error, BuildError> {
        Ok(GetOneAccountError400Error {
            account: self.account,
        })
    }
}
