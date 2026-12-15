pub use crate::prelude::*;

/// Withholdings applied to the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostReturnsResponseReturnsItemItemsItemWithholdings {
    /// Indicates if tax is withheld for the item.
    #[serde(rename = "taxWithholdings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_withholdings: Option<bool>,
}

impl PostReturnsResponseReturnsItemItemsItemWithholdings {
    pub fn builder() -> PostReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
        <PostReturnsResponseReturnsItemItemsItemWithholdingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
    tax_withholdings: Option<bool>,
}

impl PostReturnsResponseReturnsItemItemsItemWithholdingsBuilder {
    pub fn tax_withholdings(mut self, value: bool) -> Self {
        self.tax_withholdings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsResponseReturnsItemItemsItemWithholdings`].
    pub fn build(self) -> Result<PostReturnsResponseReturnsItemItemsItemWithholdings, BuildError> {
        Ok(PostReturnsResponseReturnsItemItemsItemWithholdings {
            tax_withholdings: self.tax_withholdings,
        })
    }
}
