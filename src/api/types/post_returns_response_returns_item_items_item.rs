pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsResponseReturnsItemItemsItem {
    /// Product identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub quantity: Option<f64>,
    /// Display name of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// SKU of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Type of refund.
    #[serde(rename = "refundType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_type: Option<String>,
    /// Subtotal amount for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display of the subtotal amount.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount in payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted display of the subtotal amount in payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Attributes associated with the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, String>>,
    /// Withholdings applied to the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withholdings: Option<PostReturnsResponseReturnsItemItemsItemWithholdings>,
}

impl PostReturnsResponseReturnsItemItemsItem {
    pub fn builder() -> PostReturnsResponseReturnsItemItemsItemBuilder {
        <PostReturnsResponseReturnsItemItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseReturnsItemItemsItemBuilder {
    product: Option<String>,
    quantity: Option<f64>,
    display: Option<String>,
    sku: Option<String>,
    refund_type: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    attributes: Option<HashMap<String, String>>,
    withholdings: Option<PostReturnsResponseReturnsItemItemsItemWithholdings>,
}

impl PostReturnsResponseReturnsItemItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn refund_type(mut self, value: impl Into<String>) -> Self {
        self.refund_type = Some(value.into());
        self
    }

    pub fn subtotal(mut self, value: f64) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_display = Some(value.into());
        self
    }

    pub fn subtotal_in_payout_currency(mut self, value: f64) -> Self {
        self.subtotal_in_payout_currency = Some(value);
        self
    }

    pub fn subtotal_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn attributes(mut self, value: HashMap<String, String>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn withholdings(
        mut self,
        value: PostReturnsResponseReturnsItemItemsItemWithholdings,
    ) -> Self {
        self.withholdings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsResponseReturnsItemItemsItem`].
    pub fn build(self) -> Result<PostReturnsResponseReturnsItemItemsItem, BuildError> {
        Ok(PostReturnsResponseReturnsItemItemsItem {
            product: self.product,
            quantity: self.quantity,
            display: self.display,
            sku: self.sku,
            refund_type: self.refund_type,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            attributes: self.attributes,
            withholdings: self.withholdings,
        })
    }
}
