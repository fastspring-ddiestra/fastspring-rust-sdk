pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem {
    /// Product path for pricing context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Displayed list price per unit.
    #[serde(rename = "showUnitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_unit_list_price: Option<f64>,
    /// Displayed net price per unit.
    #[serde(rename = "showUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_unit_net_price: Option<f64>,
    /// Displayed extended net price for all units.
    #[serde(rename = "showExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_extended_net_price: Option<f64>,
    /// Displayed extended list price.
    #[serde(rename = "showExtendedListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_extended_list_price: Option<f64>,
    /// Displayed discount amount per unit.
    #[serde(rename = "showUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_unit_discount_amount: Option<f64>,
    /// Displayed total discount across all units.
    #[serde(rename = "showExtendedDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_extended_discount_amount: Option<f64>,
    /// Displayed total extended taxes.
    #[serde(rename = "showExtendedTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_extended_taxes: Option<f64>,
    /// Displayed tax percentage.
    #[serde(rename = "showTaxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub show_tax_percent: Option<f64>,
    /// Per-unit list price if this item is a subscription.
    #[serde(rename = "subscriptionUnitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_unit_list_price: Option<f64>,
    /// Extended net price for the subscription.
    #[serde(rename = "subscriptionExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_extended_net_price: Option<f64>,
    /// Discount amount per subscription unit.
    #[serde(rename = "subscriptionUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_unit_discount_amount: Option<f64>,
    /// Tax mode for the subscription (NET or GROSS).
    #[serde(rename = "subscriptionTaxMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_tax_mode: Option<String>,
    /// Raw list price per unit in base currency.
    #[serde(rename = "unitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_list_price: Option<f64>,
    /// Net price per unit in base currency.
    #[serde(rename = "unitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_net_price: Option<f64>,
    /// Discount amount per unit in base currency.
    #[serde(rename = "unitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount_amount: Option<f64>,
    /// Extended list price for all units.
    #[serde(rename = "extendedListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub extended_list_price: Option<f64>,
    /// Extended net price for all units.
    #[serde(rename = "extendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub extended_net_price: Option<f64>,
    /// Extended total discount across all units.
    #[serde(rename = "extendedDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub extended_discount_amount: Option<f64>,
    /// Per-unit list price with tax included.
    #[serde(rename = "withTaxUnitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_list_price: Option<f64>,
    /// Per-unit net price with tax included.
    #[serde(rename = "withTaxUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_net_price: Option<f64>,
    /// Discount per unit, tax included.
    #[serde(rename = "withTaxUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_discount_amount: Option<f64>,
    /// Extended list price with tax included.
    #[serde(rename = "withTaxExtendedListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_extended_list_price: Option<f64>,
    /// Extended net price with tax included.
    #[serde(rename = "withTaxExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_extended_net_price: Option<f64>,
    /// Extended discount amount with tax included.
    #[serde(rename = "withTaxExtendedDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_extended_discount_amount: Option<f64>,
    /// List price per unit without tax.
    #[serde(rename = "withoutTaxUnitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_list_price: Option<f64>,
    /// Net price per unit without tax.
    #[serde(rename = "withoutTaxUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_net_price: Option<f64>,
    /// Discount per unit without tax.
    #[serde(rename = "withoutTaxUnitDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_discount_amount: Option<f64>,
    /// Extended list price without tax.
    #[serde(rename = "withoutTaxExtendedListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_extended_list_price: Option<f64>,
    /// Extended net price without tax.
    #[serde(rename = "withoutTaxExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_extended_net_price: Option<f64>,
    /// Extended discount amount without tax.
    #[serde(rename = "withoutTaxExtendedDiscountAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_extended_discount_amount: Option<f64>,
    /// Percentage discount applied to this item.
    #[serde(rename = "discountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent: Option<f64>,
    /// Product discount per unit, tax included.
    #[serde(rename = "withTaxUnitProductDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_unit_product_discount: Option<f64>,
    /// Extended product discount with tax.
    #[serde(rename = "withTaxExtendedProductDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_extended_product_discount: Option<f64>,
    /// Product discount per unit without tax.
    #[serde(rename = "withoutTaxUnitProductDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_unit_product_discount: Option<f64>,
    /// Extended product discount without tax.
    #[serde(rename = "withoutTaxExtendedProductDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_extended_product_discount: Option<f64>,
    /// Discount percent specific to the product.
    #[serde(rename = "productDiscountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub product_discount_percent: Option<f64>,
    /// Rounded net unit price without tax.
    #[serde(rename = "roundedWithoutTaxUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub rounded_without_tax_unit_net_price: Option<f64>,
    /// Rounded extended net price without tax.
    #[serde(rename = "roundedWithoutTaxExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub rounded_without_tax_extended_net_price: Option<f64>,
    /// Rounded extended taxes.
    #[serde(rename = "roundedExtendedTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub rounded_extended_taxes: Option<f64>,
    /// Rounded net price with tax included.
    #[serde(rename = "roundedWithTaxExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub rounded_with_tax_extended_net_price: Option<f64>,
    /// Tax per unit.
    #[serde(rename = "unitTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_taxes: Option<f64>,
    /// Extended total taxes.
    #[serde(rename = "extendedTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub extended_taxes: Option<f64>,
    /// Tax percentage.
    #[serde(rename = "taxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_percent: Option<f64>,
    /// Source or original list price.
    #[serde(rename = "sourceListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub source_list_price: Option<f64>,
    /// Currency code used by the source price.
    #[serde(rename = "sourceCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_currency: Option<String>,
    /// Unique identifier for this price line.
    #[serde(rename = "lineNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_number: Option<String>,
    /// Withholding amount in base currency.
    #[serde(rename = "withholdingAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub withholding_amount: Option<f64>,
    /// Withholding amount in USD, if different.
    #[serde(rename = "withholdingAmountUSD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub withholding_amount_usd: Option<f64>,
    /// Array of pricing rules applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem>>,
    /// Final tax mode determined by the plan.
    #[serde(rename = "effectiveTaxMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_tax_mode: Option<String>,
    /// Indicates if date limits were enforced.
    #[serde(rename = "dateLimitsEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_limits_enabled: Option<bool>,
    /// Array of discount tier objects for this plan.
    #[serde(rename = "discountTiers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_tiers: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem>>,
    /// Discounts applied at the plan level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounts: Option<Vec<DiscountApplied>>,
    /// Extended net price (store currency) with tax.
    #[serde(rename = "withTaxStoreCurrencyExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_store_currency_extended_net_price: Option<f64>,
    /// Extended net price in USD with tax.
    #[serde(rename = "withTaxUSDExtendedNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub with_tax_usd_extended_net_price: Option<f64>,
    /// Code representing the tax classification.
    #[serde(rename = "taxCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
    /// Format or category of tax (e.g., "DIGITAL_ONLY").
    #[serde(rename = "taxFormat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_format: Option<String>,
    /// Renewal policy for the pricing plan (e.g., "auto").
    #[serde(rename = "pricingPlanRenew")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing_plan_renew: Option<String>,
    /// Indicates if a custom price was used.
    #[serde(rename = "customPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_price: Option<bool>,
    /// Indicates if the trial period is paid.
    #[serde(rename = "paidTrial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_trial: Option<bool>,
    /// Whether payment is required for the plan.
    #[serde(rename = "paymentRequired")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_required: Option<bool>,
    /// Indicates if reactivation is allowed.
    #[serde(rename = "reactivationEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactivation_enabled: Option<bool>,
    /// Days before a reactivation link expires.
    #[serde(rename = "reactivationExpirationDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactivation_expiration_days: Option<i64>,
    /// Per-unit amount exempted from tax.
    #[serde(rename = "taxExemptedUnitAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_exempted_unit_amount: Option<f64>,
    /// Extended total amount exempted from tax.
    #[serde(rename = "taxExemptedExtendedAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_exempted_extended_amount: Option<f64>,
    /// Net price per unit when not tax-exempt.
    #[serde(rename = "withoutTaxExemptionUnitNetPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_exemption_unit_net_price: Option<f64>,
    /// List price per unit when not tax-exempt.
    #[serde(rename = "withoutTaxExemptionUnitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub without_tax_exemption_unit_list_price: Option<f64>,
    /// Quantity used in pricing calculations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Path for applying the discount, if any.
    #[serde(rename = "discountPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_path: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem {
    pub fn builder(
    ) -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemBuilder {
    path: Option<String>,
    show_unit_list_price: Option<f64>,
    show_unit_net_price: Option<f64>,
    show_extended_net_price: Option<f64>,
    show_extended_list_price: Option<f64>,
    show_unit_discount_amount: Option<f64>,
    show_extended_discount_amount: Option<f64>,
    show_extended_taxes: Option<f64>,
    show_tax_percent: Option<f64>,
    subscription_unit_list_price: Option<f64>,
    subscription_extended_net_price: Option<f64>,
    subscription_unit_discount_amount: Option<f64>,
    subscription_tax_mode: Option<String>,
    unit_list_price: Option<f64>,
    unit_net_price: Option<f64>,
    unit_discount_amount: Option<f64>,
    extended_list_price: Option<f64>,
    extended_net_price: Option<f64>,
    extended_discount_amount: Option<f64>,
    with_tax_unit_list_price: Option<f64>,
    with_tax_unit_net_price: Option<f64>,
    with_tax_unit_discount_amount: Option<f64>,
    with_tax_extended_list_price: Option<f64>,
    with_tax_extended_net_price: Option<f64>,
    with_tax_extended_discount_amount: Option<f64>,
    without_tax_unit_list_price: Option<f64>,
    without_tax_unit_net_price: Option<f64>,
    without_tax_unit_discount_amount: Option<f64>,
    without_tax_extended_list_price: Option<f64>,
    without_tax_extended_net_price: Option<f64>,
    without_tax_extended_discount_amount: Option<f64>,
    discount_percent: Option<f64>,
    with_tax_unit_product_discount: Option<f64>,
    with_tax_extended_product_discount: Option<f64>,
    without_tax_unit_product_discount: Option<f64>,
    without_tax_extended_product_discount: Option<f64>,
    product_discount_percent: Option<f64>,
    rounded_without_tax_unit_net_price: Option<f64>,
    rounded_without_tax_extended_net_price: Option<f64>,
    rounded_extended_taxes: Option<f64>,
    rounded_with_tax_extended_net_price: Option<f64>,
    unit_taxes: Option<f64>,
    extended_taxes: Option<f64>,
    tax_percent: Option<f64>,
    source_list_price: Option<f64>,
    source_currency: Option<String>,
    line_number: Option<String>,
    withholding_amount: Option<f64>,
    withholding_amount_usd: Option<f64>,
    rules: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem>>,
    effective_tax_mode: Option<String>,
    date_limits_enabled: Option<bool>,
    discount_tiers: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem>>,
    discounts: Option<Vec<DiscountApplied>>,
    with_tax_store_currency_extended_net_price: Option<f64>,
    with_tax_usd_extended_net_price: Option<f64>,
    tax_code: Option<String>,
    tax_format: Option<String>,
    pricing_plan_renew: Option<String>,
    custom_price: Option<bool>,
    paid_trial: Option<bool>,
    payment_required: Option<bool>,
    reactivation_enabled: Option<bool>,
    reactivation_expiration_days: Option<i64>,
    tax_exempted_unit_amount: Option<f64>,
    tax_exempted_extended_amount: Option<f64>,
    without_tax_exemption_unit_net_price: Option<f64>,
    without_tax_exemption_unit_list_price: Option<f64>,
    quantity: Option<i64>,
    discount_path: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn show_unit_list_price(mut self, value: f64) -> Self {
        self.show_unit_list_price = Some(value);
        self
    }

    pub fn show_unit_net_price(mut self, value: f64) -> Self {
        self.show_unit_net_price = Some(value);
        self
    }

    pub fn show_extended_net_price(mut self, value: f64) -> Self {
        self.show_extended_net_price = Some(value);
        self
    }

    pub fn show_extended_list_price(mut self, value: f64) -> Self {
        self.show_extended_list_price = Some(value);
        self
    }

    pub fn show_unit_discount_amount(mut self, value: f64) -> Self {
        self.show_unit_discount_amount = Some(value);
        self
    }

    pub fn show_extended_discount_amount(mut self, value: f64) -> Self {
        self.show_extended_discount_amount = Some(value);
        self
    }

    pub fn show_extended_taxes(mut self, value: f64) -> Self {
        self.show_extended_taxes = Some(value);
        self
    }

    pub fn show_tax_percent(mut self, value: f64) -> Self {
        self.show_tax_percent = Some(value);
        self
    }

    pub fn subscription_unit_list_price(mut self, value: f64) -> Self {
        self.subscription_unit_list_price = Some(value);
        self
    }

    pub fn subscription_extended_net_price(mut self, value: f64) -> Self {
        self.subscription_extended_net_price = Some(value);
        self
    }

    pub fn subscription_unit_discount_amount(mut self, value: f64) -> Self {
        self.subscription_unit_discount_amount = Some(value);
        self
    }

    pub fn subscription_tax_mode(mut self, value: impl Into<String>) -> Self {
        self.subscription_tax_mode = Some(value.into());
        self
    }

    pub fn unit_list_price(mut self, value: f64) -> Self {
        self.unit_list_price = Some(value);
        self
    }

    pub fn unit_net_price(mut self, value: f64) -> Self {
        self.unit_net_price = Some(value);
        self
    }

    pub fn unit_discount_amount(mut self, value: f64) -> Self {
        self.unit_discount_amount = Some(value);
        self
    }

    pub fn extended_list_price(mut self, value: f64) -> Self {
        self.extended_list_price = Some(value);
        self
    }

    pub fn extended_net_price(mut self, value: f64) -> Self {
        self.extended_net_price = Some(value);
        self
    }

    pub fn extended_discount_amount(mut self, value: f64) -> Self {
        self.extended_discount_amount = Some(value);
        self
    }

    pub fn with_tax_unit_list_price(mut self, value: f64) -> Self {
        self.with_tax_unit_list_price = Some(value);
        self
    }

    pub fn with_tax_unit_net_price(mut self, value: f64) -> Self {
        self.with_tax_unit_net_price = Some(value);
        self
    }

    pub fn with_tax_unit_discount_amount(mut self, value: f64) -> Self {
        self.with_tax_unit_discount_amount = Some(value);
        self
    }

    pub fn with_tax_extended_list_price(mut self, value: f64) -> Self {
        self.with_tax_extended_list_price = Some(value);
        self
    }

    pub fn with_tax_extended_net_price(mut self, value: f64) -> Self {
        self.with_tax_extended_net_price = Some(value);
        self
    }

    pub fn with_tax_extended_discount_amount(mut self, value: f64) -> Self {
        self.with_tax_extended_discount_amount = Some(value);
        self
    }

    pub fn without_tax_unit_list_price(mut self, value: f64) -> Self {
        self.without_tax_unit_list_price = Some(value);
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

    pub fn without_tax_extended_list_price(mut self, value: f64) -> Self {
        self.without_tax_extended_list_price = Some(value);
        self
    }

    pub fn without_tax_extended_net_price(mut self, value: f64) -> Self {
        self.without_tax_extended_net_price = Some(value);
        self
    }

    pub fn without_tax_extended_discount_amount(mut self, value: f64) -> Self {
        self.without_tax_extended_discount_amount = Some(value);
        self
    }

    pub fn discount_percent(mut self, value: f64) -> Self {
        self.discount_percent = Some(value);
        self
    }

    pub fn with_tax_unit_product_discount(mut self, value: f64) -> Self {
        self.with_tax_unit_product_discount = Some(value);
        self
    }

    pub fn with_tax_extended_product_discount(mut self, value: f64) -> Self {
        self.with_tax_extended_product_discount = Some(value);
        self
    }

    pub fn without_tax_unit_product_discount(mut self, value: f64) -> Self {
        self.without_tax_unit_product_discount = Some(value);
        self
    }

    pub fn without_tax_extended_product_discount(mut self, value: f64) -> Self {
        self.without_tax_extended_product_discount = Some(value);
        self
    }

    pub fn product_discount_percent(mut self, value: f64) -> Self {
        self.product_discount_percent = Some(value);
        self
    }

    pub fn rounded_without_tax_unit_net_price(mut self, value: f64) -> Self {
        self.rounded_without_tax_unit_net_price = Some(value);
        self
    }

    pub fn rounded_without_tax_extended_net_price(mut self, value: f64) -> Self {
        self.rounded_without_tax_extended_net_price = Some(value);
        self
    }

    pub fn rounded_extended_taxes(mut self, value: f64) -> Self {
        self.rounded_extended_taxes = Some(value);
        self
    }

    pub fn rounded_with_tax_extended_net_price(mut self, value: f64) -> Self {
        self.rounded_with_tax_extended_net_price = Some(value);
        self
    }

    pub fn unit_taxes(mut self, value: f64) -> Self {
        self.unit_taxes = Some(value);
        self
    }

    pub fn extended_taxes(mut self, value: f64) -> Self {
        self.extended_taxes = Some(value);
        self
    }

    pub fn tax_percent(mut self, value: f64) -> Self {
        self.tax_percent = Some(value);
        self
    }

    pub fn source_list_price(mut self, value: f64) -> Self {
        self.source_list_price = Some(value);
        self
    }

    pub fn source_currency(mut self, value: impl Into<String>) -> Self {
        self.source_currency = Some(value.into());
        self
    }

    pub fn line_number(mut self, value: impl Into<String>) -> Self {
        self.line_number = Some(value.into());
        self
    }

    pub fn withholding_amount(mut self, value: f64) -> Self {
        self.withholding_amount = Some(value);
        self
    }

    pub fn withholding_amount_usd(mut self, value: f64) -> Self {
        self.withholding_amount_usd = Some(value);
        self
    }

    pub fn rules(
        mut self,
        value: Vec<
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem,
        >,
    ) -> Self {
        self.rules = Some(value);
        self
    }

    pub fn effective_tax_mode(mut self, value: impl Into<String>) -> Self {
        self.effective_tax_mode = Some(value.into());
        self
    }

    pub fn date_limits_enabled(mut self, value: bool) -> Self {
        self.date_limits_enabled = Some(value);
        self
    }

    pub fn discount_tiers(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemDiscountTiersItem>,
    ) -> Self {
        self.discount_tiers = Some(value);
        self
    }

    pub fn discounts(mut self, value: Vec<DiscountApplied>) -> Self {
        self.discounts = Some(value);
        self
    }

    pub fn with_tax_store_currency_extended_net_price(mut self, value: f64) -> Self {
        self.with_tax_store_currency_extended_net_price = Some(value);
        self
    }

    pub fn with_tax_usd_extended_net_price(mut self, value: f64) -> Self {
        self.with_tax_usd_extended_net_price = Some(value);
        self
    }

    pub fn tax_code(mut self, value: impl Into<String>) -> Self {
        self.tax_code = Some(value.into());
        self
    }

    pub fn tax_format(mut self, value: impl Into<String>) -> Self {
        self.tax_format = Some(value.into());
        self
    }

    pub fn pricing_plan_renew(mut self, value: impl Into<String>) -> Self {
        self.pricing_plan_renew = Some(value.into());
        self
    }

    pub fn custom_price(mut self, value: bool) -> Self {
        self.custom_price = Some(value);
        self
    }

    pub fn paid_trial(mut self, value: bool) -> Self {
        self.paid_trial = Some(value);
        self
    }

    pub fn payment_required(mut self, value: bool) -> Self {
        self.payment_required = Some(value);
        self
    }

    pub fn reactivation_enabled(mut self, value: bool) -> Self {
        self.reactivation_enabled = Some(value);
        self
    }

    pub fn reactivation_expiration_days(mut self, value: i64) -> Self {
        self.reactivation_expiration_days = Some(value);
        self
    }

    pub fn tax_exempted_unit_amount(mut self, value: f64) -> Self {
        self.tax_exempted_unit_amount = Some(value);
        self
    }

    pub fn tax_exempted_extended_amount(mut self, value: f64) -> Self {
        self.tax_exempted_extended_amount = Some(value);
        self
    }

    pub fn without_tax_exemption_unit_net_price(mut self, value: f64) -> Self {
        self.without_tax_exemption_unit_net_price = Some(value);
        self
    }

    pub fn without_tax_exemption_unit_list_price(mut self, value: f64) -> Self {
        self.without_tax_exemption_unit_list_price = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn discount_path(mut self, value: impl Into<String>) -> Self {
        self.discount_path = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem`].
    pub fn build(
        self,
    ) -> Result<
        ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem,
        BuildError,
    > {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem {
                path: self.path,
                show_unit_list_price: self.show_unit_list_price,
                show_unit_net_price: self.show_unit_net_price,
                show_extended_net_price: self.show_extended_net_price,
                show_extended_list_price: self.show_extended_list_price,
                show_unit_discount_amount: self.show_unit_discount_amount,
                show_extended_discount_amount: self.show_extended_discount_amount,
                show_extended_taxes: self.show_extended_taxes,
                show_tax_percent: self.show_tax_percent,
                subscription_unit_list_price: self.subscription_unit_list_price,
                subscription_extended_net_price: self.subscription_extended_net_price,
                subscription_unit_discount_amount: self.subscription_unit_discount_amount,
                subscription_tax_mode: self.subscription_tax_mode,
                unit_list_price: self.unit_list_price,
                unit_net_price: self.unit_net_price,
                unit_discount_amount: self.unit_discount_amount,
                extended_list_price: self.extended_list_price,
                extended_net_price: self.extended_net_price,
                extended_discount_amount: self.extended_discount_amount,
                with_tax_unit_list_price: self.with_tax_unit_list_price,
                with_tax_unit_net_price: self.with_tax_unit_net_price,
                with_tax_unit_discount_amount: self.with_tax_unit_discount_amount,
                with_tax_extended_list_price: self.with_tax_extended_list_price,
                with_tax_extended_net_price: self.with_tax_extended_net_price,
                with_tax_extended_discount_amount: self.with_tax_extended_discount_amount,
                without_tax_unit_list_price: self.without_tax_unit_list_price,
                without_tax_unit_net_price: self.without_tax_unit_net_price,
                without_tax_unit_discount_amount: self.without_tax_unit_discount_amount,
                without_tax_extended_list_price: self.without_tax_extended_list_price,
                without_tax_extended_net_price: self.without_tax_extended_net_price,
                without_tax_extended_discount_amount: self.without_tax_extended_discount_amount,
                discount_percent: self.discount_percent,
                with_tax_unit_product_discount: self.with_tax_unit_product_discount,
                with_tax_extended_product_discount: self.with_tax_extended_product_discount,
                without_tax_unit_product_discount: self.without_tax_unit_product_discount,
                without_tax_extended_product_discount: self.without_tax_extended_product_discount,
                product_discount_percent: self.product_discount_percent,
                rounded_without_tax_unit_net_price: self.rounded_without_tax_unit_net_price,
                rounded_without_tax_extended_net_price: self.rounded_without_tax_extended_net_price,
                rounded_extended_taxes: self.rounded_extended_taxes,
                rounded_with_tax_extended_net_price: self.rounded_with_tax_extended_net_price,
                unit_taxes: self.unit_taxes,
                extended_taxes: self.extended_taxes,
                tax_percent: self.tax_percent,
                source_list_price: self.source_list_price,
                source_currency: self.source_currency,
                line_number: self.line_number,
                withholding_amount: self.withholding_amount,
                withholding_amount_usd: self.withholding_amount_usd,
                rules: self.rules,
                effective_tax_mode: self.effective_tax_mode,
                date_limits_enabled: self.date_limits_enabled,
                discount_tiers: self.discount_tiers,
                discounts: self.discounts,
                with_tax_store_currency_extended_net_price: self
                    .with_tax_store_currency_extended_net_price,
                with_tax_usd_extended_net_price: self.with_tax_usd_extended_net_price,
                tax_code: self.tax_code,
                tax_format: self.tax_format,
                pricing_plan_renew: self.pricing_plan_renew,
                custom_price: self.custom_price,
                paid_trial: self.paid_trial,
                payment_required: self.payment_required,
                reactivation_enabled: self.reactivation_enabled,
                reactivation_expiration_days: self.reactivation_expiration_days,
                tax_exempted_unit_amount: self.tax_exempted_unit_amount,
                tax_exempted_extended_amount: self.tax_exempted_extended_amount,
                without_tax_exemption_unit_net_price: self.without_tax_exemption_unit_net_price,
                without_tax_exemption_unit_list_price: self.without_tax_exemption_unit_list_price,
                quantity: self.quantity,
                discount_path: self.discount_path,
            },
        )
    }
}
