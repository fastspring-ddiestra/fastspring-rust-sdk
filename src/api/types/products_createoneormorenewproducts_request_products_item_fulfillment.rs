pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemFulfillment {
    /// Post-order instructions for the fulfillment, in different languages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions>,
}

impl CreateoneormorenewproductsRequestProductsItemFulfillment {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemFulfillmentBuilder {
        <CreateoneormorenewproductsRequestProductsItemFulfillmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemFulfillmentBuilder {
    instructions: Option<CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions>,
}

impl CreateoneormorenewproductsRequestProductsItemFulfillmentBuilder {
    pub fn instructions(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions,
    ) -> Self {
        self.instructions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemFulfillment`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemFulfillment, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemFulfillment {
            instructions: self.instructions,
        })
    }
}
