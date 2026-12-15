pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem {
    /// Unique identifier to reference a specific product, also known as the product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

impl ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem {
    pub fn builder() -> ConvertExpiredTrialWithoutPaymentMethodResponseItemsItemBuilder {
        <ConvertExpiredTrialWithoutPaymentMethodResponseItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertExpiredTrialWithoutPaymentMethodResponseItemsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
}

impl ConvertExpiredTrialWithoutPaymentMethodResponseItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem`].
    pub fn build(
        self,
    ) -> Result<ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem, BuildError> {
        Ok(ConvertExpiredTrialWithoutPaymentMethodResponseItemsItem {
            product: self.product,
            quantity: self.quantity,
        })
    }
}
