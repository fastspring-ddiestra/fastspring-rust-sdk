pub use crate::prelude::*;

/// A term used to highlight the product's special status or importance, such as its ranking or recognition (e.g., "Best Value", "Editor's Choice").
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemBadge {
    /// A label or designation for the product in English to spotlight its special status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemBadge {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemBadgeBuilder {
        <CreateoneormorenewproductsRequestProductsItemBadgeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemBadgeBuilder {
    en: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemBadgeBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemBadge`].
    pub fn build(self) -> Result<CreateoneormorenewproductsRequestProductsItemBadge, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemBadge { en: self.en })
    }
}
