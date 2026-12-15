pub use crate::prelude::*;

/// Details on withholdings applicable to the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdItemsItemWithholdings {
    /// Indicates if tax withholdings apply.
    #[serde(rename = "taxWithholdings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_withholdings: Option<bool>,
}

impl GetOrdersByIdItemsItemWithholdings {
    pub fn builder() -> GetOrdersByIdItemsItemWithholdingsBuilder {
        <GetOrdersByIdItemsItemWithholdingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdItemsItemWithholdingsBuilder {
    tax_withholdings: Option<bool>,
}

impl GetOrdersByIdItemsItemWithholdingsBuilder {
    pub fn tax_withholdings(mut self, value: bool) -> Self {
        self.tax_withholdings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdItemsItemWithholdings`].
    pub fn build(self) -> Result<GetOrdersByIdItemsItemWithholdings, BuildError> {
        Ok(GetOrdersByIdItemsItemWithholdings {
            tax_withholdings: self.tax_withholdings,
        })
    }
}
