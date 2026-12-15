pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionEntriesResponseItemOrderItemsItem {
    /// Product identifier for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Display name of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Stock Keeping Unit (SKU) of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// URL for the product image.
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Shortened display name of the product.
    #[serde(rename = "shortDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_display: Option<String>,
    /// Subtotal price for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Subtotal price displayed in currency format.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal in payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Subtotal in payout currency format.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Additional attributes of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<SubscriptionEntriesResponseItemOrderItemsItemAttributes>,
    /// Discount applied to the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Display format of the discount.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount amount in payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Display of the discount in payout currency format.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Indicates if the item is a subscription.
    #[serde(rename = "isSubscription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subscription: Option<bool>,
    /// Subscription identifier associated with the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Fulfillment details for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillments: Option<SubscriptionEntriesResponseItemOrderItemsItemFulfillments>,
    /// Withholding details for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withholdings: Option<SubscriptionEntriesResponseItemOrderItemsItemWithholdings>,
    /// Prorated change amount for the item.
    #[serde(rename = "proratedItemChangeAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_change_amount: Option<f64>,
    /// Prorated change amount display format.
    #[serde(rename = "proratedItemChangeAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_change_amount_display: Option<String>,
    /// Prorated change amount in payout currency.
    #[serde(rename = "proratedItemChangeAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_change_amount_in_payout_currency: Option<f64>,
    /// Display format of the prorated change amount in payout currency.
    #[serde(rename = "proratedItemChangeAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_change_amount_in_payout_currency_display: Option<String>,
    /// Total prorated charge for the item.
    #[serde(rename = "proratedItemProratedCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_prorated_charge: Option<f64>,
    /// Prorated charge display format.
    #[serde(rename = "proratedItemProratedChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_prorated_charge_display: Option<String>,
    /// Prorated charge in payout currency.
    #[serde(rename = "proratedItemProratedChargeInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_prorated_charge_in_payout_currency: Option<f64>,
    /// Display format of prorated charge in payout currency.
    #[serde(rename = "proratedItemProratedChargeInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_prorated_charge_in_payout_currency_display: Option<String>,
    /// Total credit amount for the item.
    #[serde(rename = "proratedItemCreditAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit_amount: Option<f64>,
    /// Display format of the total credit amount.
    #[serde(rename = "proratedItemCreditAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_amount_display: Option<String>,
    /// Credit amount in payout currency.
    #[serde(rename = "proratedItemCreditAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit_amount_in_payout_currency: Option<f64>,
    /// Display format of the credit amount in payout currency.
    #[serde(rename = "proratedItemCreditAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_amount_in_payout_currency_display: Option<String>,
    /// Tax amount for the prorated item.
    #[serde(rename = "proratedItemTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax_amount: Option<f64>,
    /// Tax amount display format.
    #[serde(rename = "proratedItemTaxAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_amount_display: Option<String>,
    /// Tax amount in payout currency.
    #[serde(rename = "proratedItemTaxAmountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax_amount_in_payout_currency: Option<f64>,
    /// Display format of tax amount in payout currency.
    #[serde(rename = "proratedItemTaxAmountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_amount_in_payout_currency_display: Option<String>,
    /// Total prorated amount for the item.
    #[serde(rename = "proratedItemTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total: Option<f64>,
    /// Total prorated amount display format.
    #[serde(rename = "proratedItemTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_display: Option<String>,
    /// Total prorated amount in payout currency.
    #[serde(rename = "proratedItemTotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total_in_payout_currency: Option<f64>,
    /// Display format of the prorated total in payout currency.
    #[serde(rename = "proratedItemTotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_in_payout_currency_display: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderItemsItem {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderItemsItemBuilder {
        <SubscriptionEntriesResponseItemOrderItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderItemsItemBuilder {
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
    attributes: Option<SubscriptionEntriesResponseItemOrderItemsItemAttributes>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    is_subscription: Option<bool>,
    subscription: Option<String>,
    fulfillments: Option<SubscriptionEntriesResponseItemOrderItemsItemFulfillments>,
    withholdings: Option<SubscriptionEntriesResponseItemOrderItemsItemWithholdings>,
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

impl SubscriptionEntriesResponseItemOrderItemsItemBuilder {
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

    pub fn attributes(
        mut self,
        value: SubscriptionEntriesResponseItemOrderItemsItemAttributes,
    ) -> Self {
        self.attributes = Some(value);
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

    pub fn is_subscription(mut self, value: bool) -> Self {
        self.is_subscription = Some(value);
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn fulfillments(
        mut self,
        value: SubscriptionEntriesResponseItemOrderItemsItemFulfillments,
    ) -> Self {
        self.fulfillments = Some(value);
        self
    }

    pub fn withholdings(
        mut self,
        value: SubscriptionEntriesResponseItemOrderItemsItemWithholdings,
    ) -> Self {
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

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderItemsItem`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderItemsItem, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderItemsItem {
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
            attributes: self.attributes,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            is_subscription: self.is_subscription,
            subscription: self.subscription,
            fulfillments: self.fulfillments,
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
