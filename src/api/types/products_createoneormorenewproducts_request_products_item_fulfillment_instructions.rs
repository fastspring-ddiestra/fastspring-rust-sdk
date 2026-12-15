pub use crate::prelude::*;

/// Post-order instructions for the fulfillment, in different languages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions {
    /// Fulfillment instructions in English, such as shipping or handling information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
    /// Fulfillment instructions in Spanish.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub es: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemFulfillmentInstructionsBuilder
    {
        <CreateoneormorenewproductsRequestProductsItemFulfillmentInstructionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemFulfillmentInstructionsBuilder {
    en: Option<String>,
    es: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemFulfillmentInstructionsBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    pub fn es(mut self, value: impl Into<String>) -> Self {
        self.es = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions, BuildError>
    {
        Ok(
            CreateoneormorenewproductsRequestProductsItemFulfillmentInstructions {
                en: self.en,
                es: self.es,
            },
        )
    }
}
