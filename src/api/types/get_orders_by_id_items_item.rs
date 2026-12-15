pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetOrdersByIdItemsItem {
    /// Unique identifier for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product ordered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Display name of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Stock keeping unit (SKU) identifier if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// URL link to the product image.
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Abbreviated or short display name for the product.
    #[serde(rename = "shortDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_display: Option<String>,
    /// Subtotal amount for this product in the base currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display for subtotal.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount in payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted display for subtotal in payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Discount amount for the product in base currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Formatted display for the discount amount.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount amount in payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Formatted display for the discount amount in payout currency.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Indicates if the item is an add-on product.
    #[serde(rename = "isAddon")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_addon: Option<bool>,
    /// Details about the fulfillment of the item. Properties vary by fulfillment type (e.g. license keys, file downloads).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillments: Option<HashMap<String, serde_json::Value>>,
    /// Driver information for cross-sell or upsell features.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<GetOrdersByIdItemsItemDriver>,
    /// Details on withholdings applicable to the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withholdings: Option<GetOrdersByIdItemsItemWithholdings>,
    /// Prorated change amount for the item in base currency.
    #[serde(rename = "proratedItemChangeAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_change_amount: Option<f64>,
    /// Formatted display for prorated change amount.
    #[serde(rename = "proratedItemChangeAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_change_amount_display: Option<String>,
    /// Prorated change amount in payout currency.
    #[serde(rename = "proratedItemChangeAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_change_amount_in_payout_currency: Option<f64>,
    /// Formatted display for prorated change amount in payout currency.
    #[serde(rename = "proratedItemChangeAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_change_amount_in_payout_currency_display: Option<String>,
    /// Prorated charge amount in base currency.
    #[serde(rename = "proratedItemProratedCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_prorated_charge: Option<f64>,
    /// Formatted display for prorated charge amount.
    #[serde(rename = "proratedItemProratedChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_prorated_charge_display: Option<String>,
    /// Prorated charge amount in payout currency.
    #[serde(rename = "proratedItemProratedChargeInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_prorated_charge_in_payout_currency: Option<f64>,
    /// Formatted display for prorated charge amount in payout currency.
    #[serde(rename = "proratedItemProratedChargeInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_prorated_charge_in_payout_currency_display: Option<String>,
    /// Prorated credit amount in base currency.
    #[serde(rename = "proratedItemCreditAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit_amount: Option<f64>,
    /// Formatted display for prorated credit amount.
    #[serde(rename = "proratedItemCreditAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_amount_display: Option<String>,
    /// Prorated credit amount in payout currency.
    #[serde(rename = "proratedItemCreditAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit_amount_in_payout_currency: Option<f64>,
    /// Formatted display for prorated credit amount in payout currency.
    #[serde(rename = "proratedItemCreditAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_amount_in_payout_currency_display: Option<String>,
    /// Prorated tax amount in base currency.
    #[serde(rename = "proratedItemTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax_amount: Option<f64>,
    /// Formatted display for prorated tax amount.
    #[serde(rename = "proratedItemTaxAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_amount_display: Option<String>,
    /// Prorated tax amount in payout currency.
    #[serde(rename = "proratedItemTaxAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax_amount_in_payout_currency: Option<f64>,
    /// Formatted display for prorated tax amount in payout currency.
    #[serde(rename = "proratedItemTaxAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_amount_in_payout_currency_display: Option<String>,
    /// Total prorated amount in base currency.
    #[serde(rename = "proratedItemTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total: Option<f64>,
    /// Formatted display for prorated total amount.
    #[serde(rename = "proratedItemTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_display: Option<String>,
    /// Total prorated amount in payout currency.
    #[serde(rename = "proratedItemTotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total_in_payout_currency: Option<f64>,
    /// Formatted display for prorated total amount in payout currency.
    #[serde(rename = "proratedItemTotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_in_payout_currency_display: Option<String>,
}

impl GetOrdersByIdItemsItem {
    pub fn builder() -> GetOrdersByIdItemsItemBuilder {
        <GetOrdersByIdItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdItemsItemBuilder {
    product: Option<String>,
    quantity: Option<i64>,
    display: Option<String>,
    sku: Option<String>,
    image_url: Option<String>,
    short_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    is_addon: Option<bool>,
    fulfillments: Option<HashMap<String, serde_json::Value>>,
    driver: Option<GetOrdersByIdItemsItemDriver>,
    withholdings: Option<GetOrdersByIdItemsItemWithholdings>,
    prorated_item_change_amount: Option<f64>,
    prorated_item_change_amount_display: Option<String>,
    prorated_item_change_amount_in_payout_currency: Option<f64>,
    prorated_item_change_amount_in_payout_currency_display: Option<String>,
    prorated_item_prorated_charge: Option<f64>,
    prorated_item_prorated_charge_display: Option<String>,
    prorated_item_prorated_charge_in_payout_currency: Option<f64>,
    prorated_item_prorated_charge_in_payout_currency_display: Option<String>,
    prorated_item_credit_amount: Option<f64>,
    prorated_item_credit_amount_display: Option<String>,
    prorated_item_credit_amount_in_payout_currency: Option<f64>,
    prorated_item_credit_amount_in_payout_currency_display: Option<String>,
    prorated_item_tax_amount: Option<f64>,
    prorated_item_tax_amount_display: Option<String>,
    prorated_item_tax_amount_in_payout_currency: Option<f64>,
    prorated_item_tax_amount_in_payout_currency_display: Option<String>,
    prorated_item_total: Option<f64>,
    prorated_item_total_display: Option<String>,
    prorated_item_total_in_payout_currency: Option<f64>,
    prorated_item_total_in_payout_currency_display: Option<String>,
}

impl GetOrdersByIdItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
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

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn short_display(mut self, value: impl Into<String>) -> Self {
        self.short_display = Some(value.into());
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

    pub fn discount(mut self, value: f64) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn discount_display(mut self, value: impl Into<String>) -> Self {
        self.discount_display = Some(value.into());
        self
    }

    pub fn discount_in_payout_currency(mut self, value: f64) -> Self {
        self.discount_in_payout_currency = Some(value);
        self
    }

    pub fn discount_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.discount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn is_addon(mut self, value: bool) -> Self {
        self.is_addon = Some(value);
        self
    }

    pub fn fulfillments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.fulfillments = Some(value);
        self
    }

    pub fn driver(mut self, value: GetOrdersByIdItemsItemDriver) -> Self {
        self.driver = Some(value);
        self
    }

    pub fn withholdings(mut self, value: GetOrdersByIdItemsItemWithholdings) -> Self {
        self.withholdings = Some(value);
        self
    }

    pub fn prorated_item_change_amount(mut self, value: f64) -> Self {
        self.prorated_item_change_amount = Some(value);
        self
    }

    pub fn prorated_item_change_amount_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_change_amount_display = Some(value.into());
        self
    }

    pub fn prorated_item_change_amount_in_payout_currency(mut self, value: f64) -> Self {
        self.prorated_item_change_amount_in_payout_currency = Some(value);
        self
    }

    pub fn prorated_item_change_amount_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.prorated_item_change_amount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn prorated_item_prorated_charge(mut self, value: f64) -> Self {
        self.prorated_item_prorated_charge = Some(value);
        self
    }

    pub fn prorated_item_prorated_charge_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_prorated_charge_display = Some(value.into());
        self
    }

    pub fn prorated_item_prorated_charge_in_payout_currency(mut self, value: f64) -> Self {
        self.prorated_item_prorated_charge_in_payout_currency = Some(value);
        self
    }

    pub fn prorated_item_prorated_charge_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.prorated_item_prorated_charge_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn prorated_item_credit_amount(mut self, value: f64) -> Self {
        self.prorated_item_credit_amount = Some(value);
        self
    }

    pub fn prorated_item_credit_amount_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_credit_amount_display = Some(value.into());
        self
    }

    pub fn prorated_item_credit_amount_in_payout_currency(mut self, value: f64) -> Self {
        self.prorated_item_credit_amount_in_payout_currency = Some(value);
        self
    }

    pub fn prorated_item_credit_amount_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.prorated_item_credit_amount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn prorated_item_tax_amount(mut self, value: f64) -> Self {
        self.prorated_item_tax_amount = Some(value);
        self
    }

    pub fn prorated_item_tax_amount_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_tax_amount_display = Some(value.into());
        self
    }

    pub fn prorated_item_tax_amount_in_payout_currency(mut self, value: f64) -> Self {
        self.prorated_item_tax_amount_in_payout_currency = Some(value);
        self
    }

    pub fn prorated_item_tax_amount_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.prorated_item_tax_amount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn prorated_item_total(mut self, value: f64) -> Self {
        self.prorated_item_total = Some(value);
        self
    }

    pub fn prorated_item_total_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_total_display = Some(value.into());
        self
    }

    pub fn prorated_item_total_in_payout_currency(mut self, value: f64) -> Self {
        self.prorated_item_total_in_payout_currency = Some(value);
        self
    }

    pub fn prorated_item_total_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.prorated_item_total_in_payout_currency_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdItemsItem`].
    pub fn build(self) -> Result<GetOrdersByIdItemsItem, BuildError> {
        Ok(GetOrdersByIdItemsItem {
            product: self.product,
            quantity: self.quantity,
            display: self.display,
            sku: self.sku,
            image_url: self.image_url,
            short_display: self.short_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            is_addon: self.is_addon,
            fulfillments: self.fulfillments,
            driver: self.driver,
            withholdings: self.withholdings,
            prorated_item_change_amount: self.prorated_item_change_amount,
            prorated_item_change_amount_display: self.prorated_item_change_amount_display,
            prorated_item_change_amount_in_payout_currency: self
                .prorated_item_change_amount_in_payout_currency,
            prorated_item_change_amount_in_payout_currency_display: self
                .prorated_item_change_amount_in_payout_currency_display,
            prorated_item_prorated_charge: self.prorated_item_prorated_charge,
            prorated_item_prorated_charge_display: self.prorated_item_prorated_charge_display,
            prorated_item_prorated_charge_in_payout_currency: self
                .prorated_item_prorated_charge_in_payout_currency,
            prorated_item_prorated_charge_in_payout_currency_display: self
                .prorated_item_prorated_charge_in_payout_currency_display,
            prorated_item_credit_amount: self.prorated_item_credit_amount,
            prorated_item_credit_amount_display: self.prorated_item_credit_amount_display,
            prorated_item_credit_amount_in_payout_currency: self
                .prorated_item_credit_amount_in_payout_currency,
            prorated_item_credit_amount_in_payout_currency_display: self
                .prorated_item_credit_amount_in_payout_currency_display,
            prorated_item_tax_amount: self.prorated_item_tax_amount,
            prorated_item_tax_amount_display: self.prorated_item_tax_amount_display,
            prorated_item_tax_amount_in_payout_currency: self
                .prorated_item_tax_amount_in_payout_currency,
            prorated_item_tax_amount_in_payout_currency_display: self
                .prorated_item_tax_amount_in_payout_currency_display,
            prorated_item_total: self.prorated_item_total,
            prorated_item_total_display: self.prorated_item_total_display,
            prorated_item_total_in_payout_currency: self.prorated_item_total_in_payout_currency,
            prorated_item_total_in_payout_currency_display: self
                .prorated_item_total_in_payout_currency_display,
        })
    }
}
