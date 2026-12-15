pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersError {
    /// The product identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The action performed on the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<CreateorupdateProductOffersErrorError>,
}

impl CreateorupdateProductOffersError {
    pub fn builder() -> CreateorupdateProductOffersErrorBuilder {
        <CreateorupdateProductOffersErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersErrorBuilder {
    product: Option<String>,
    action: Option<String>,
    result: Option<String>,
    error: Option<CreateorupdateProductOffersErrorError>,
}

impl CreateorupdateProductOffersErrorBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: CreateorupdateProductOffersErrorError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersError`].
    pub fn build(self) -> Result<CreateorupdateProductOffersError, BuildError> {
        Ok(CreateorupdateProductOffersError {
            product: self.product,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
