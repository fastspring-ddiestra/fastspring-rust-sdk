pub use crate::prelude::*;

/// Item definition for the quote.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateQuoteRequestItemsItem {
    /// Product identifier or name.
    #[serde(default)]
    pub product: String,
    /// Quantity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// List price per unit in base currency.
    #[serde(rename = "unitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_list_price: Option<f64>,
    /// Custom key-value pairs to attach to this quote item. Use to carry per-item metadata (such as license type, seat count, or customer reference) into downstream fulfillment and order workflows.
    /// Send as a JSON object with string values. Arrays, numbers, and booleans are rejected. A JSON-encoded string is accepted for backward compatibility, but new integrations should send an object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, Option<String>>>,
}

impl CreateQuoteRequestItemsItem {
    pub fn builder() -> CreateQuoteRequestItemsItemBuilder {
        <CreateQuoteRequestItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteRequestItemsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    unit_list_price: Option<f64>,
    attributes: Option<HashMap<String, Option<String>>>,
}

impl CreateQuoteRequestItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn unit_list_price(mut self, value: f64) -> Self {
        self.unit_list_price = Some(value);
        self
    }

    pub fn attributes(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.attributes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteRequestItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product`](CreateQuoteRequestItemsItemBuilder::product)
    pub fn build(self) -> Result<CreateQuoteRequestItemsItem, BuildError> {
        Ok(CreateQuoteRequestItemsItem {
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            quantity: self.quantity,
            unit_list_price: self.unit_list_price,
            attributes: self.attributes,
        })
    }
}
