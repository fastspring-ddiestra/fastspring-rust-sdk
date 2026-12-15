pub use crate::prelude::*;

/// Details of fulfillment for the offer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemFulfillments {
    /// Fulfillment data for a specific item.
    #[serde(rename = "sub-auto-addon_file_0")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_auto_addon_file0: Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0>,
}

impl GetProductsByPthProductsItemFulfillments {
    pub fn builder() -> GetProductsByPthProductsItemFulfillmentsBuilder {
        <GetProductsByPthProductsItemFulfillmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemFulfillmentsBuilder {
    sub_auto_addon_file0: Option<GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0>,
}

impl GetProductsByPthProductsItemFulfillmentsBuilder {
    pub fn sub_auto_addon_file0(
        mut self,
        value: GetProductsByPthProductsItemFulfillmentsSubAutoAddonFile0,
    ) -> Self {
        self.sub_auto_addon_file0 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemFulfillments`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemFulfillments, BuildError> {
        Ok(GetProductsByPthProductsItemFulfillments {
            sub_auto_addon_file0: self.sub_auto_addon_file0,
        })
    }
}
