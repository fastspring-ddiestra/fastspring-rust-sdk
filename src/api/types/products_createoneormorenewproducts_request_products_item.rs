pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateoneormorenewproductsRequestProductsItem {
    /// The product path ID.
    #[serde(default)]
    pub product: String,
    /// Display information for the product in different languages.
    #[serde(default)]
    pub display: CreateoneormorenewproductsRequestProductsItemDisplay,
    /// Pricing details for the product.
    #[serde(default)]
    pub pricing: CreateoneormorenewproductsRequestProductsItemPricing,
    /// A term used to highlight the product's special status or importance, such as its ranking or recognition (e.g., "Best Value", "Editor's Choice").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<CreateoneormorenewproductsRequestProductsItemBadge>,
    /// The rank or position of the product in a display or list, representing its relative importance or display priority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<CreateoneormorenewproductsRequestProductsItemDescription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment: Option<CreateoneormorenewproductsRequestProductsItemFulfillment>,
    /// URL to the product image, which will be displayed on the product page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The format of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<CreateoneormorenewproductsRequestProductsItemFormat>,
    /// Stock Keeping Unit, a unique identifier for the product in the inventory system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Additional custom attributes for the product, represented as key-value pairs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<CreateoneormorenewproductsRequestProductsItemAttributes>,
}

impl CreateoneormorenewproductsRequestProductsItem {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemBuilder {
        <CreateoneormorenewproductsRequestProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemBuilder {
    product: Option<String>,
    display: Option<CreateoneormorenewproductsRequestProductsItemDisplay>,
    pricing: Option<CreateoneormorenewproductsRequestProductsItemPricing>,
    badge: Option<CreateoneormorenewproductsRequestProductsItemBadge>,
    rank: Option<i64>,
    description: Option<CreateoneormorenewproductsRequestProductsItemDescription>,
    fulfillment: Option<CreateoneormorenewproductsRequestProductsItemFulfillment>,
    image: Option<String>,
    format: Option<CreateoneormorenewproductsRequestProductsItemFormat>,
    sku: Option<String>,
    attributes: Option<CreateoneormorenewproductsRequestProductsItemAttributes>,
}

impl CreateoneormorenewproductsRequestProductsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn display(mut self, value: CreateoneormorenewproductsRequestProductsItemDisplay) -> Self {
        self.display = Some(value);
        self
    }

    pub fn pricing(mut self, value: CreateoneormorenewproductsRequestProductsItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    pub fn badge(mut self, value: CreateoneormorenewproductsRequestProductsItemBadge) -> Self {
        self.badge = Some(value);
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn description(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemDescription,
    ) -> Self {
        self.description = Some(value);
        self
    }

    pub fn fulfillment(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemFulfillment,
    ) -> Self {
        self.fulfillment = Some(value);
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn format(mut self, value: CreateoneormorenewproductsRequestProductsItemFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn attributes(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemAttributes,
    ) -> Self {
        self.attributes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product`](CreateoneormorenewproductsRequestProductsItemBuilder::product)
    /// - [`display`](CreateoneormorenewproductsRequestProductsItemBuilder::display)
    /// - [`pricing`](CreateoneormorenewproductsRequestProductsItemBuilder::pricing)
    pub fn build(self) -> Result<CreateoneormorenewproductsRequestProductsItem, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItem {
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            display: self
                .display
                .ok_or_else(|| BuildError::missing_field("display"))?,
            pricing: self
                .pricing
                .ok_or_else(|| BuildError::missing_field("pricing"))?,
            badge: self.badge,
            rank: self.rank,
            description: self.description,
            fulfillment: self.fulfillment,
            image: self.image,
            format: self.format,
            sku: self.sku,
            attributes: self.attributes,
        })
    }
}
