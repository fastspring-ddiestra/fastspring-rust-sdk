pub use crate::prelude::*;

/// Pricing details for the US region.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductPriceSuccessResponseProductsItemPricingUs {
    /// The currency used for the price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The price of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// The price display format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Discounts applied based on quantity.
    #[serde(rename = "quantityDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_discount: Option<HashMap<String, DiscountAppliedToProduct>>,
    /// Reason for the discount, keyed by language code (for example `{"en": "Seasonal Promotion"}`). When the product has no discount, the API returns the literal string `"null"` instead of an object.
    #[serde(rename = "discountReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_reason: Option<GetProductPriceSuccessResponseProductsItemPricingUsDiscountReason>,
    /// The number of periods the discount is valid for. When the product has no discount, the API returns the literal string `"null"` instead of a number.
    #[serde(rename = "discountPeriodCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_period_count:
        Option<GetProductPriceSuccessResponseProductsItemPricingUsDiscountPeriodCount>,
    /// Availability period for the pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<GetProductPriceSuccessResponseProductsItemPricingUsAvailable>,
    /// The setup fee for the product.
    #[serde(rename = "setupFeePrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub setup_fee_price: Option<f64>,
    /// The display format for the setup fee.
    #[serde(rename = "setupFeePriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_fee_price_display: Option<String>,
    /// Reason for the setup fee.
    #[serde(rename = "setupFeeReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_fee_reason: Option<GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUs {
    pub fn builder() -> GetProductPriceSuccessResponseProductsItemPricingUsBuilder {
        <GetProductPriceSuccessResponseProductsItemPricingUsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductPriceSuccessResponseProductsItemPricingUsBuilder {
    currency: Option<String>,
    price: Option<f64>,
    display: Option<String>,
    quantity_discount: Option<HashMap<String, DiscountAppliedToProduct>>,
    discount_reason: Option<GetProductPriceSuccessResponseProductsItemPricingUsDiscountReason>,
    discount_period_count:
        Option<GetProductPriceSuccessResponseProductsItemPricingUsDiscountPeriodCount>,
    available: Option<GetProductPriceSuccessResponseProductsItemPricingUsAvailable>,
    setup_fee_price: Option<f64>,
    setup_fee_price_display: Option<String>,
    setup_fee_reason: Option<GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason>,
}

impl GetProductPriceSuccessResponseProductsItemPricingUsBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn quantity_discount(mut self, value: HashMap<String, DiscountAppliedToProduct>) -> Self {
        self.quantity_discount = Some(value);
        self
    }

    pub fn discount_reason(
        mut self,
        value: GetProductPriceSuccessResponseProductsItemPricingUsDiscountReason,
    ) -> Self {
        self.discount_reason = Some(value);
        self
    }

    pub fn discount_period_count(
        mut self,
        value: GetProductPriceSuccessResponseProductsItemPricingUsDiscountPeriodCount,
    ) -> Self {
        self.discount_period_count = Some(value);
        self
    }

    pub fn available(
        mut self,
        value: GetProductPriceSuccessResponseProductsItemPricingUsAvailable,
    ) -> Self {
        self.available = Some(value);
        self
    }

    pub fn setup_fee_price(mut self, value: f64) -> Self {
        self.setup_fee_price = Some(value);
        self
    }

    pub fn setup_fee_price_display(mut self, value: impl Into<String>) -> Self {
        self.setup_fee_price_display = Some(value.into());
        self
    }

    pub fn setup_fee_reason(
        mut self,
        value: GetProductPriceSuccessResponseProductsItemPricingUsSetupFeeReason,
    ) -> Self {
        self.setup_fee_reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductPriceSuccessResponseProductsItemPricingUs`].
    pub fn build(self) -> Result<GetProductPriceSuccessResponseProductsItemPricingUs, BuildError> {
        Ok(GetProductPriceSuccessResponseProductsItemPricingUs {
            currency: self.currency,
            price: self.price,
            display: self.display,
            quantity_discount: self.quantity_discount,
            discount_reason: self.discount_reason,
            discount_period_count: self.discount_period_count,
            available: self.available,
            setup_fee_price: self.setup_fee_price,
            setup_fee_price_display: self.setup_fee_price_display,
            setup_fee_reason: self.setup_fee_reason,
        })
    }
}
