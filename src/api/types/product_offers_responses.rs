pub use crate::prelude::*;

/// Result of creating or updating the offers of one product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductOffersResponses {
    /// The product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl ProductOffersResponses {
    pub fn builder() -> ProductOffersResponsesBuilder {
        <ProductOffersResponsesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductOffersResponsesBuilder {
    product: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl ProductOffersResponsesBuilder {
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

    /// Consumes the builder and constructs a [`ProductOffersResponses`].
    pub fn build(self) -> Result<ProductOffersResponses, BuildError> {
        Ok(ProductOffersResponses {
            product: self.product,
            action: self.action,
            result: self.result,
        })
    }
}
