pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPthProductsItem {
    /// The product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The parent product, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Unique reference ID for the product in the app.
    #[serde(rename = "productAppReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_app_reference: Option<String>,
    /// Display information for the product in different languages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<GetProductsByPthProductsItemDisplay>,
    /// Description details for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<GetProductsByPthProductsItemDescription>,
    /// URL to the product image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Stock Keeping Unit, a unique identifier for the product in the inventory system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Product badge label for display (e.g., Popular, Best Value)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    /// Sort rank for product ordering within a group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    /// Custom key-value attributes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, String>>,
    /// Quantity-based discount tiers. Keys are quantity thresholds.
    #[serde(rename = "quantityDiscounts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_discounts: Option<HashMap<String, Option<f64>>>,
    /// Indicates whether a product is shown in the public catalog (public) or hidden from buyers (private).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<GetProductsByPthProductsItemVisibility>,
    /// Indicates whether this product can be included in seller-generated quotes (true) or not (false).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotable: Option<bool>,
    /// List of offers associated with the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<GetProductsByPthProductsItemOffersItem>>,
    /// Details of fulfillment for the offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillments: Option<GetProductsByPthProductsItemFulfillments>,
    /// The format of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<GetProductsByPthProductsItemFormat>,
    /// Tax code for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxcode: Option<String>,
    /// A description of the tax code.
    #[serde(rename = "taxcodeDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxcode_description: Option<String>,
    /// Pricing details for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<GetProductsByPthProductsItemPricing>,
}

impl GetProductsByPthProductsItem {
    pub fn builder() -> GetProductsByPthProductsItemBuilder {
        <GetProductsByPthProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemBuilder {
    product: Option<String>,
    parent: Option<String>,
    product_app_reference: Option<String>,
    display: Option<GetProductsByPthProductsItemDisplay>,
    description: Option<GetProductsByPthProductsItemDescription>,
    image: Option<String>,
    sku: Option<String>,
    badge: Option<String>,
    rank: Option<i64>,
    attributes: Option<HashMap<String, String>>,
    quantity_discounts: Option<HashMap<String, Option<f64>>>,
    visibility: Option<GetProductsByPthProductsItemVisibility>,
    quotable: Option<bool>,
    offers: Option<Vec<GetProductsByPthProductsItemOffersItem>>,
    fulfillments: Option<GetProductsByPthProductsItemFulfillments>,
    format: Option<GetProductsByPthProductsItemFormat>,
    taxcode: Option<String>,
    taxcode_description: Option<String>,
    pricing: Option<GetProductsByPthProductsItemPricing>,
}

impl GetProductsByPthProductsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn parent(mut self, value: impl Into<String>) -> Self {
        self.parent = Some(value.into());
        self
    }

    pub fn product_app_reference(mut self, value: impl Into<String>) -> Self {
        self.product_app_reference = Some(value.into());
        self
    }

    pub fn display(mut self, value: GetProductsByPthProductsItemDisplay) -> Self {
        self.display = Some(value);
        self
    }

    pub fn description(mut self, value: GetProductsByPthProductsItemDescription) -> Self {
        self.description = Some(value);
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn badge(mut self, value: impl Into<String>) -> Self {
        self.badge = Some(value.into());
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn attributes(mut self, value: HashMap<String, String>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn quantity_discounts(mut self, value: HashMap<String, Option<f64>>) -> Self {
        self.quantity_discounts = Some(value);
        self
    }

    pub fn visibility(mut self, value: GetProductsByPthProductsItemVisibility) -> Self {
        self.visibility = Some(value);
        self
    }

    pub fn quotable(mut self, value: bool) -> Self {
        self.quotable = Some(value);
        self
    }

    pub fn offers(mut self, value: Vec<GetProductsByPthProductsItemOffersItem>) -> Self {
        self.offers = Some(value);
        self
    }

    pub fn fulfillments(mut self, value: GetProductsByPthProductsItemFulfillments) -> Self {
        self.fulfillments = Some(value);
        self
    }

    pub fn format(mut self, value: GetProductsByPthProductsItemFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn taxcode(mut self, value: impl Into<String>) -> Self {
        self.taxcode = Some(value.into());
        self
    }

    pub fn taxcode_description(mut self, value: impl Into<String>) -> Self {
        self.taxcode_description = Some(value.into());
        self
    }

    pub fn pricing(mut self, value: GetProductsByPthProductsItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItem`].
    pub fn build(self) -> Result<GetProductsByPthProductsItem, BuildError> {
        Ok(GetProductsByPthProductsItem {
            product: self.product,
            parent: self.parent,
            product_app_reference: self.product_app_reference,
            display: self.display,
            description: self.description,
            image: self.image,
            sku: self.sku,
            badge: self.badge,
            rank: self.rank,
            attributes: self.attributes,
            quantity_discounts: self.quantity_discounts,
            visibility: self.visibility,
            quotable: self.quotable,
            offers: self.offers,
            fulfillments: self.fulfillments,
            format: self.format,
            taxcode: self.taxcode,
            taxcode_description: self.taxcode_description,
            pricing: self.pricing,
        })
    }
}
