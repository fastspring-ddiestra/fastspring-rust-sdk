pub use crate::prelude::*;

/// Fulfillment data for a specific item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0 {
    /// Fulfillment item name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment: Option<String>,
    /// The type of fulfillment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Specifies if and when the fulfillment action will be applicable in a particular order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applicability:
        Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability>,
    /// Fulfillment file name. The extension must match file specified in URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// External URL for the product file to be retrieved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The size of the product file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// Behavior setting for the fulfillment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior: Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior>,
    /// Previous fulfillments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<Vec<String>>,
}

impl GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0 {
    pub fn builder() -> GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Builder {
        <GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Builder {
    fulfillment: Option<String>,
    name: Option<String>,
    applicability: Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability>,
    display: Option<String>,
    url: Option<String>,
    size: Option<String>,
    behavior: Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior>,
    previous: Option<Vec<String>>,
}

impl GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Builder {
    pub fn fulfillment(mut self, value: impl Into<String>) -> Self {
        self.fulfillment = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn applicability(
        mut self,
        value: GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Applicability,
    ) -> Self {
        self.applicability = Some(value);
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn size(mut self, value: impl Into<String>) -> Self {
        self.size = Some(value.into());
        self
    }

    pub fn behavior(
        mut self,
        value: GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0Behavior,
    ) -> Self {
        self.behavior = Some(value);
        self
    }

    pub fn previous(mut self, value: Vec<String>) -> Self {
        self.previous = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0`].
    pub fn build(
        self,
    ) -> Result<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0, BuildError> {
        Ok(GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0 {
            fulfillment: self.fulfillment,
            name: self.name,
            applicability: self.applicability,
            display: self.display,
            url: self.url,
            size: self.size,
            behavior: self.behavior,
            previous: self.previous,
        })
    }
}
