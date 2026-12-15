pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsRequestReturnsItemItemsItem {
    /// Unique product path ID of the item.
    #[serde(default)]
    pub product: String,
    /// Amount for partial refunds. Decimal values are accepted for most currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
}

impl PostReturnsRequestReturnsItemItemsItem {
    pub fn builder() -> PostReturnsRequestReturnsItemItemsItemBuilder {
        <PostReturnsRequestReturnsItemItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsRequestReturnsItemItemsItemBuilder {
    product: Option<String>,
    amount: Option<f64>,
}

impl PostReturnsRequestReturnsItemItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsRequestReturnsItemItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product`](PostReturnsRequestReturnsItemItemsItemBuilder::product)
    pub fn build(self) -> Result<PostReturnsRequestReturnsItemItemsItem, BuildError> {
        Ok(PostReturnsRequestReturnsItemItemsItem {
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            amount: self.amount,
        })
    }
}
