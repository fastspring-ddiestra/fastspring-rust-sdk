pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem
{
    /// Minimum quantity for this tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    /// Unit net price with tax in this tier.
    #[serde(rename = "withTaxUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_net_price: Option<f64>,
    /// Unit net price without tax for this tier.
    #[serde(rename = "withoutTaxUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_net_price: Option<f64>,
    /// Per-unit discount amount without tax.
    #[serde(rename = "withoutTaxUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_discount_amount: Option<f64>,
    /// Per-unit discount amount with tax included.
    #[serde(rename = "withTaxUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_discount_amount: Option<f64>,
    /// Discount percentage for this tier.
    #[serde(rename = "discountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent: Option<f64>,
    /// Discount type (e.g., VOLUME_PERCENT_OFF).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl
    ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem
{
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItemBuilder{
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItemBuilder
{
    min: Option<i64>,
    with_tax_unit_net_price: Option<f64>,
    without_tax_unit_net_price: Option<f64>,
    without_tax_unit_discount_amount: Option<f64>,
    with_tax_unit_discount_amount: Option<f64>,
    discount_percent: Option<f64>,
    r#type: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItemBuilder {
    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    pub fn with_tax_unit_net_price(mut self, value: f64) -> Self {
        self.with_tax_unit_net_price = Some(value);
        self
    }

    pub fn without_tax_unit_net_price(mut self, value: f64) -> Self {
        self.without_tax_unit_net_price = Some(value);
        self
    }

    pub fn without_tax_unit_discount_amount(mut self, value: f64) -> Self {
        self.without_tax_unit_discount_amount = Some(value);
        self
    }

    pub fn with_tax_unit_discount_amount(mut self, value: f64) -> Self {
        self.with_tax_unit_discount_amount = Some(value);
        self
    }

    pub fn discount_percent(mut self, value: f64) -> Self {
        self.discount_percent = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem {
            min: self.min,
            with_tax_unit_net_price: self.with_tax_unit_net_price,
            without_tax_unit_net_price: self.without_tax_unit_net_price,
            without_tax_unit_discount_amount: self.without_tax_unit_discount_amount,
            with_tax_unit_discount_amount: self.with_tax_unit_discount_amount,
            discount_percent: self.discount_percent,
            r#type: self.r#type,
        })
    }
}
