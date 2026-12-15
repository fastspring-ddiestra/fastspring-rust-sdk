pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersErrorError {
    /// The error message indicating the specific problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

impl CreateorupdateProductOffersErrorError {
    pub fn builder() -> CreateorupdateProductOffersErrorErrorBuilder {
        <CreateorupdateProductOffersErrorErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersErrorErrorBuilder {
    product: Option<String>,
}

impl CreateorupdateProductOffersErrorErrorBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersErrorError`].
    pub fn build(self) -> Result<CreateorupdateProductOffersErrorError, BuildError> {
        Ok(CreateorupdateProductOffersErrorError {
            product: self.product,
        })
    }
}
