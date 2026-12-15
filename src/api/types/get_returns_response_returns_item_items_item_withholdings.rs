pub use crate::prelude::*;

/// Withholdings applied to the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetReturnsResponseReturnsItemItemsItemWithholdings {
    /// Indicates if tax is withheld for the item.
    #[serde(rename = "taxWithholdings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_withholdings: Option<bool>,
}

impl GetReturnsResponseReturnsItemItemsItemWithholdings {
    pub fn builder() -> GetReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
        <GetReturnsResponseReturnsItemItemsItemWithholdingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
    tax_withholdings: Option<bool>,
}

impl GetReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
    pub fn tax_withholdings(mut self, value: bool) -> Self {
        self.tax_withholdings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetReturnsResponseReturnsItemItemsItemWithholdings`].
    pub fn build(self) -> Result<GetReturnsResponseReturnsItemItemsItemWithholdings, BuildError> {
        Ok(GetReturnsResponseReturnsItemItemsItemWithholdings {
            tax_withholdings: self.tax_withholdings,
        })
    }
}
