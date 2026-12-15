pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetASubscriptionResponseAddonsItem {
    /// Product path of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// SKU of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Display name of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Quantity of the add-on product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Price of the add-on product.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Human-readable display of the add-on price.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
}

impl GetASubscriptionResponseAddonsItem {
    pub fn builder() -> GetASubscriptionResponseAddonsItemBuilder {
        <GetASubscriptionResponseAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetASubscriptionResponseAddonsItemBuilder {
    product: Option<String>,
    sku: Option<String>,
    display: Option<String>,
    quantity: Option<i64>,
    price: Option<f64>,
    price_display: Option<String>,
}

impl GetASubscriptionResponseAddonsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn price_display(mut self, value: impl Into<String>) -> Self {
        self.price_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetASubscriptionResponseAddonsItem`].
    pub fn build(self) -> Result<GetASubscriptionResponseAddonsItem, BuildError> {
        Ok(GetASubscriptionResponseAddonsItem {
            product: self.product,
            sku: self.sku,
            display: self.display,
            quantity: self.quantity,
            price: self.price,
            price_display: self.price_display,
        })
    }
}
