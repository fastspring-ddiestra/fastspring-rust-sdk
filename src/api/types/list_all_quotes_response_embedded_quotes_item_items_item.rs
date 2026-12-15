pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItem {
    /// Product identifier or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Custom key-value pairs set on this quote item. Returns `null` when no attributes were set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, Option<String>>>,
    /// Indicates if the price is custom.
    #[serde(rename = "customPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_price: Option<bool>,
    /// Display name for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Image filename or URL, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Number of intervals (e.g., for a subscription).
    #[serde(rename = "intervalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<String>,
    /// Billing period for the product (e.g., Monthly).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// Number of days in the billing period.
    #[serde(rename = "periodDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_days: Option<String>,
    /// Quantity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Array of product(s) into which this item can renew.
    #[serde(rename = "renewIntoProducts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_products:
        Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem>>,
    /// Tax details for this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxes: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem>>,
    /// Number of trial days, if applicable.
    #[serde(rename = "trialDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_days: Option<i64>,
    /// Indicates if the item is a subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<bool>,
    /// Trial price per unit, if applicable.
    #[serde(rename = "unitTrialPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_trial_price: Option<f64>,
    /// Trial price without tax, if any.
    #[serde(rename = "trialPriceWithoutTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_price_without_tax: Option<f64>,
    /// Extended price for the trial, if any.
    #[serde(rename = "trialExtendedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_extended_price: Option<f64>,
    /// Extended trial price without tax.
    #[serde(rename = "trialExtendedPriceWithoutTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_extended_price_without_tax: Option<f64>,
    /// Tax per unit during trial.
    #[serde(rename = "trialUnitTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_unit_tax: Option<f64>,
    /// Extended trial tax, if any.
    #[serde(rename = "trialExtendedTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_extended_tax: Option<f64>,
    /// Driver or source reference, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    /// Additional type info.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Discount per unit from a coupon.
    #[serde(rename = "unitCouponDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_coupon_discount: Option<f64>,
    /// Display format of coupon discount per unit.
    #[serde(rename = "unitCouponDiscountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_coupon_discount_display: Option<String>,
    /// Coupon discount in the payout currency.
    #[serde(rename = "unitCouponDiscountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_coupon_discount_in_payout_currency: Option<f64>,
    /// Display format of the coupon discount in payout currency.
    #[serde(rename = "unitCouponDiscountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_coupon_discount_in_payout_currency_display: Option<String>,
    /// Amount of discount per unit in base currency.
    #[serde(rename = "unitDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount: Option<f64>,
    /// Per-unit discount before tax.
    #[serde(rename = "unitDiscountWithoutTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount_without_tax: Option<f64>,
    /// Formatted display of the discount per unit.
    #[serde(rename = "unitDiscountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_discount_display: Option<String>,
    /// Per-unit discount in payout currency.
    #[serde(rename = "unitDiscountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount_in_payout_currency: Option<f64>,
    /// Display format of the discount in payout currency.
    #[serde(rename = "unitDiscountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_discount_in_payout_currency_display: Option<String>,
    /// List price per unit in the base currency.
    #[serde(rename = "unitListPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_list_price: Option<f64>,
    /// Formatted display of the list price per unit in base currency.
    #[serde(rename = "unitListPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_list_price_display: Option<String>,
    /// Per-unit list price in payout currency.
    #[serde(rename = "unitListPriceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_list_price_in_payout_currency: Option<f64>,
    /// Formatted display of the list price in payout currency.
    #[serde(rename = "unitListPriceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_list_price_in_payout_currency_display: Option<String>,
    /// Final price per unit in base currency.
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price: Option<f64>,
    /// Formatted display of the final unit price.
    #[serde(rename = "unitPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_display: Option<String>,
    /// Final price per unit in the payout currency.
    #[serde(rename = "unitPriceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price_in_payout_currency: Option<f64>,
    /// Formatted display of the final unit price in payout currency.
    #[serde(rename = "unitPriceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_in_payout_currency_display: Option<String>,
    /// Final unit price without tax.
    #[serde(rename = "unitPriceWithoutTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price_without_tax: Option<f64>,
    /// Formatted display of the unit price without tax.
    #[serde(rename = "unitPriceWithoutTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_without_tax_display: Option<String>,
    /// Original list price per unit before tax.
    #[serde(rename = "unitListPriceWithoutTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_list_price_without_tax: Option<f64>,
    /// Formatted display of the list price before tax.
    #[serde(rename = "unitListPriceWithoutTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_list_price_without_tax_display: Option<String>,
    /// Gross mode option, if applicable.
    #[serde(rename = "grossModeOption")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_mode_option: Option<String>,
    /// Whether tax is NET or GROSS for this item.
    #[serde(rename = "taxMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_mode: Option<String>,
    /// Detailed breakdown of the item's pricing.
    #[serde(rename = "priceDetail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_detail: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail>,
    /// Determines how quantity changes are handled.
    #[serde(rename = "quantityBehavior")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_behavior: Option<String>,
    /// Default quantity if none is specified.
    #[serde(rename = "quantityDefault")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_default: Option<i64>,
    /// Number of intervals the discount remains valid.
    #[serde(rename = "discountDuration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_duration: Option<i64>,
    /// Cancellation policy (e.g., AFTER_LAST_NOTIFICATION).
    #[serde(rename = "cancellationChoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_choice: Option<String>,
    /// Whether a new subscription term should begin.
    #[serde(rename = "startNewTerm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_new_term: Option<bool>,
    /// Indicates if subscription cancellation is disabled.
    #[serde(rename = "subscriptionCancelDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_cancel_disabled: Option<bool>,
    /// Notification rules for different events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications:
        Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItem>>,
    /// Localized display and summary of the product.
    #[serde(rename = "productDescriptions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_descriptions:
        Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemBuilder {
    product: Option<String>,
    attributes: Option<HashMap<String, Option<String>>>,
    custom_price: Option<bool>,
    display: Option<String>,
    image: Option<String>,
    interval_count: Option<String>,
    period: Option<String>,
    period_days: Option<String>,
    quantity: Option<i64>,
    renew_into_products:
        Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem>>,
    taxes: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem>>,
    trial_days: Option<i64>,
    subscription: Option<bool>,
    unit_trial_price: Option<f64>,
    trial_price_without_tax: Option<f64>,
    trial_extended_price: Option<f64>,
    trial_extended_price_without_tax: Option<f64>,
    trial_unit_tax: Option<f64>,
    trial_extended_tax: Option<f64>,
    driver: Option<String>,
    r#type: Option<String>,
    unit_coupon_discount: Option<f64>,
    unit_coupon_discount_display: Option<String>,
    unit_coupon_discount_in_payout_currency: Option<f64>,
    unit_coupon_discount_in_payout_currency_display: Option<String>,
    unit_discount: Option<f64>,
    unit_discount_without_tax: Option<f64>,
    unit_discount_display: Option<String>,
    unit_discount_in_payout_currency: Option<f64>,
    unit_discount_in_payout_currency_display: Option<String>,
    unit_list_price: Option<f64>,
    unit_list_price_display: Option<String>,
    unit_list_price_in_payout_currency: Option<f64>,
    unit_list_price_in_payout_currency_display: Option<String>,
    unit_price: Option<f64>,
    unit_price_display: Option<String>,
    unit_price_in_payout_currency: Option<f64>,
    unit_price_in_payout_currency_display: Option<String>,
    unit_price_without_tax: Option<f64>,
    unit_price_without_tax_display: Option<String>,
    unit_list_price_without_tax: Option<f64>,
    unit_list_price_without_tax_display: Option<String>,
    gross_mode_option: Option<String>,
    tax_mode: Option<String>,
    price_detail: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail>,
    quantity_behavior: Option<String>,
    quantity_default: Option<i64>,
    discount_duration: Option<i64>,
    cancellation_choice: Option<String>,
    start_new_term: Option<bool>,
    subscription_cancel_disabled: Option<bool>,
    notifications: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItem>>,
    product_descriptions:
        Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn attributes(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn custom_price(mut self, value: bool) -> Self {
        self.custom_price = Some(value);
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn interval_count(mut self, value: impl Into<String>) -> Self {
        self.interval_count = Some(value.into());
        self
    }

    pub fn period(mut self, value: impl Into<String>) -> Self {
        self.period = Some(value.into());
        self
    }

    pub fn period_days(mut self, value: impl Into<String>) -> Self {
        self.period_days = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn renew_into_products(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem>,
    ) -> Self {
        self.renew_into_products = Some(value);
        self
    }

    pub fn taxes(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemTaxesItem>,
    ) -> Self {
        self.taxes = Some(value);
        self
    }

    pub fn trial_days(mut self, value: i64) -> Self {
        self.trial_days = Some(value);
        self
    }

    pub fn subscription(mut self, value: bool) -> Self {
        self.subscription = Some(value);
        self
    }

    pub fn unit_trial_price(mut self, value: f64) -> Self {
        self.unit_trial_price = Some(value);
        self
    }

    pub fn trial_price_without_tax(mut self, value: f64) -> Self {
        self.trial_price_without_tax = Some(value);
        self
    }

    pub fn trial_extended_price(mut self, value: f64) -> Self {
        self.trial_extended_price = Some(value);
        self
    }

    pub fn trial_extended_price_without_tax(mut self, value: f64) -> Self {
        self.trial_extended_price_without_tax = Some(value);
        self
    }

    pub fn trial_unit_tax(mut self, value: f64) -> Self {
        self.trial_unit_tax = Some(value);
        self
    }

    pub fn trial_extended_tax(mut self, value: f64) -> Self {
        self.trial_extended_tax = Some(value);
        self
    }

    pub fn driver(mut self, value: impl Into<String>) -> Self {
        self.driver = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn unit_coupon_discount(mut self, value: f64) -> Self {
        self.unit_coupon_discount = Some(value);
        self
    }

    pub fn unit_coupon_discount_display(mut self, value: impl Into<String>) -> Self {
        self.unit_coupon_discount_display = Some(value.into());
        self
    }

    pub fn unit_coupon_discount_in_payout_currency(mut self, value: f64) -> Self {
        self.unit_coupon_discount_in_payout_currency = Some(value);
        self
    }

    pub fn unit_coupon_discount_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.unit_coupon_discount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn unit_discount(mut self, value: f64) -> Self {
        self.unit_discount = Some(value);
        self
    }

    pub fn unit_discount_without_tax(mut self, value: f64) -> Self {
        self.unit_discount_without_tax = Some(value);
        self
    }

    pub fn unit_discount_display(mut self, value: impl Into<String>) -> Self {
        self.unit_discount_display = Some(value.into());
        self
    }

    pub fn unit_discount_in_payout_currency(mut self, value: f64) -> Self {
        self.unit_discount_in_payout_currency = Some(value);
        self
    }

    pub fn unit_discount_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.unit_discount_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn unit_list_price(mut self, value: f64) -> Self {
        self.unit_list_price = Some(value);
        self
    }

    pub fn unit_list_price_display(mut self, value: impl Into<String>) -> Self {
        self.unit_list_price_display = Some(value.into());
        self
    }

    pub fn unit_list_price_in_payout_currency(mut self, value: f64) -> Self {
        self.unit_list_price_in_payout_currency = Some(value);
        self
    }

    pub fn unit_list_price_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.unit_list_price_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn unit_price(mut self, value: f64) -> Self {
        self.unit_price = Some(value);
        self
    }

    pub fn unit_price_display(mut self, value: impl Into<String>) -> Self {
        self.unit_price_display = Some(value.into());
        self
    }

    pub fn unit_price_in_payout_currency(mut self, value: f64) -> Self {
        self.unit_price_in_payout_currency = Some(value);
        self
    }

    pub fn unit_price_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.unit_price_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn unit_price_without_tax(mut self, value: f64) -> Self {
        self.unit_price_without_tax = Some(value);
        self
    }

    pub fn unit_price_without_tax_display(mut self, value: impl Into<String>) -> Self {
        self.unit_price_without_tax_display = Some(value.into());
        self
    }

    pub fn unit_list_price_without_tax(mut self, value: f64) -> Self {
        self.unit_list_price_without_tax = Some(value);
        self
    }

    pub fn unit_list_price_without_tax_display(mut self, value: impl Into<String>) -> Self {
        self.unit_list_price_without_tax_display = Some(value.into());
        self
    }

    pub fn gross_mode_option(mut self, value: impl Into<String>) -> Self {
        self.gross_mode_option = Some(value.into());
        self
    }

    pub fn tax_mode(mut self, value: impl Into<String>) -> Self {
        self.tax_mode = Some(value.into());
        self
    }

    pub fn price_detail(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail,
    ) -> Self {
        self.price_detail = Some(value);
        self
    }

    pub fn quantity_behavior(mut self, value: impl Into<String>) -> Self {
        self.quantity_behavior = Some(value.into());
        self
    }

    pub fn quantity_default(mut self, value: i64) -> Self {
        self.quantity_default = Some(value);
        self
    }

    pub fn discount_duration(mut self, value: i64) -> Self {
        self.discount_duration = Some(value);
        self
    }

    pub fn cancellation_choice(mut self, value: impl Into<String>) -> Self {
        self.cancellation_choice = Some(value.into());
        self
    }

    pub fn start_new_term(mut self, value: bool) -> Self {
        self.start_new_term = Some(value);
        self
    }

    pub fn subscription_cancel_disabled(mut self, value: bool) -> Self {
        self.subscription_cancel_disabled = Some(value);
        self
    }

    pub fn notifications(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItem>,
    ) -> Self {
        self.notifications = Some(value);
        self
    }

    pub fn product_descriptions(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions,
    ) -> Self {
        self.product_descriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItem`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItem, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemItemsItem {
            product: self.product,
            attributes: self.attributes,
            custom_price: self.custom_price,
            display: self.display,
            image: self.image,
            interval_count: self.interval_count,
            period: self.period,
            period_days: self.period_days,
            quantity: self.quantity,
            renew_into_products: self.renew_into_products,
            taxes: self.taxes,
            trial_days: self.trial_days,
            subscription: self.subscription,
            unit_trial_price: self.unit_trial_price,
            trial_price_without_tax: self.trial_price_without_tax,
            trial_extended_price: self.trial_extended_price,
            trial_extended_price_without_tax: self.trial_extended_price_without_tax,
            trial_unit_tax: self.trial_unit_tax,
            trial_extended_tax: self.trial_extended_tax,
            driver: self.driver,
            r#type: self.r#type,
            unit_coupon_discount: self.unit_coupon_discount,
            unit_coupon_discount_display: self.unit_coupon_discount_display,
            unit_coupon_discount_in_payout_currency: self.unit_coupon_discount_in_payout_currency,
            unit_coupon_discount_in_payout_currency_display: self
                .unit_coupon_discount_in_payout_currency_display,
            unit_discount: self.unit_discount,
            unit_discount_without_tax: self.unit_discount_without_tax,
            unit_discount_display: self.unit_discount_display,
            unit_discount_in_payout_currency: self.unit_discount_in_payout_currency,
            unit_discount_in_payout_currency_display: self.unit_discount_in_payout_currency_display,
            unit_list_price: self.unit_list_price,
            unit_list_price_display: self.unit_list_price_display,
            unit_list_price_in_payout_currency: self.unit_list_price_in_payout_currency,
            unit_list_price_in_payout_currency_display: self
                .unit_list_price_in_payout_currency_display,
            unit_price: self.unit_price,
            unit_price_display: self.unit_price_display,
            unit_price_in_payout_currency: self.unit_price_in_payout_currency,
            unit_price_in_payout_currency_display: self.unit_price_in_payout_currency_display,
            unit_price_without_tax: self.unit_price_without_tax,
            unit_price_without_tax_display: self.unit_price_without_tax_display,
            unit_list_price_without_tax: self.unit_list_price_without_tax,
            unit_list_price_without_tax_display: self.unit_list_price_without_tax_display,
            gross_mode_option: self.gross_mode_option,
            tax_mode: self.tax_mode,
            price_detail: self.price_detail,
            quantity_behavior: self.quantity_behavior,
            quantity_default: self.quantity_default,
            discount_duration: self.discount_duration,
            cancellation_choice: self.cancellation_choice,
            start_new_term: self.start_new_term,
            subscription_cancel_disabled: self.subscription_cancel_disabled,
            notifications: self.notifications,
            product_descriptions: self.product_descriptions,
        })
    }
}
