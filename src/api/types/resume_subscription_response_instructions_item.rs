pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResumeSubscriptionResponseInstructionsItem {
    /// Identifier for the product associated with the instruction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Type of the instruction (e.g., regular, discounted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Indicates whether the instruction is not for a trial period.
    #[serde(rename = "isNotTrial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_not_trial: Option<bool>,
    /// Timestamp of the period start date in milliseconds.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Value of the period start date in milliseconds.
    #[serde(rename = "periodStartDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_value: Option<i64>,
    /// Period start date in seconds.
    #[serde(rename = "periodStartDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_in_seconds: Option<i64>,
    /// Formatted display of the period start date.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO 8601 formatted period start date.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// Timestamp of the period end date in milliseconds. Can be null if not applicable.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Value of the period end date in milliseconds. Can be null if not applicable.
    #[serde(rename = "periodEndDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_value: Option<i64>,
    /// Period end date in seconds. Can be null if not applicable.
    #[serde(rename = "periodEndDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_in_seconds: Option<i64>,
    /// Formatted display of the period end date. Can be null if not applicable.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// ISO 8601 formatted period end date. Can be null if not applicable.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Unit of the subscription interval (e.g., year, month).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Length of the subscription interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Discount percentage applied during the period.
    #[serde(rename = "discountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent: Option<f64>,
    /// Value of the discount percentage.
    #[serde(rename = "discountPercentValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent_value: Option<f64>,
    /// Formatted display of the discount percentage.
    #[serde(rename = "discountPercentDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_percent_display: Option<String>,
    /// Total discount amount during the period.
    #[serde(rename = "discountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_total: Option<f64>,
    /// Formatted display of the total discount amount.
    #[serde(rename = "discountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_total_display: Option<String>,
    /// Total discount amount in payout currency during the period.
    #[serde(rename = "discountTotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_total_in_payout_currency: Option<f64>,
    /// Formatted display of the total discount amount in payout currency.
    #[serde(rename = "discountTotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_total_in_payout_currency_display: Option<String>,
    /// Discount per unit during the period.
    #[serde(rename = "unitDiscount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount: Option<f64>,
    /// Formatted display of the discount per unit.
    #[serde(rename = "unitDiscountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_discount_display: Option<String>,
    /// Discount per unit in payout currency during the period.
    #[serde(rename = "unitDiscountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_discount_in_payout_currency: Option<f64>,
    /// Formatted display of the discount per unit in payout currency.
    #[serde(rename = "unitDiscountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_discount_in_payout_currency_display: Option<String>,
    /// Price per unit during the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Formatted display of the price per unit.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Price per unit in payout currency during the period.
    #[serde(rename = "priceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_in_payout_currency: Option<f64>,
    /// Formatted display of the price per unit in payout currency.
    #[serde(rename = "priceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_in_payout_currency_display: Option<String>,
    /// Total price during the period.
    #[serde(rename = "priceTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_total: Option<f64>,
    /// Formatted display of the total price.
    #[serde(rename = "priceTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_total_display: Option<String>,
    /// Total price in payout currency during the period.
    #[serde(rename = "priceTotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_total_in_payout_currency: Option<f64>,
    /// Formatted display of the total price in payout currency.
    #[serde(rename = "priceTotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_total_in_payout_currency_display: Option<String>,
    /// Price per unit during the period.
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price: Option<f64>,
    /// Formatted display of the price per unit.
    #[serde(rename = "unitPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_display: Option<String>,
    /// Price per unit in payout currency during the period.
    #[serde(rename = "unitPriceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price_in_payout_currency: Option<f64>,
    /// Formatted display of the price per unit in payout currency.
    #[serde(rename = "unitPriceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_in_payout_currency_display: Option<String>,
    /// Total amount for the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Formatted display of the total amount.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Total amount in payout currency during the period.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// Formatted display of the total amount in payout currency.
    #[serde(rename = "totalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_payout_currency_display: Option<String>,
    /// Total amount including taxes for the period.
    #[serde(rename = "totalWithTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_with_taxes: Option<f64>,
    /// Formatted display of the total amount including taxes.
    #[serde(rename = "totalWithTaxesDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_with_taxes_display: Option<String>,
    /// Total amount including taxes in payout currency during the period.
    #[serde(rename = "totalWithTaxesInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_with_taxes_in_payout_currency: Option<f64>,
    /// Formatted display of the total amount including taxes in payout currency.
    #[serde(rename = "totalWithTaxesInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_with_taxes_in_payout_currency_display: Option<String>,
}

impl ResumeSubscriptionResponseInstructionsItem {
    pub fn builder() -> ResumeSubscriptionResponseInstructionsItemBuilder {
        <ResumeSubscriptionResponseInstructionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeSubscriptionResponseInstructionsItemBuilder {
    product: Option<String>,
    r#type: Option<String>,
    is_not_trial: Option<bool>,
    period_start_date: Option<i64>,
    period_start_date_value: Option<i64>,
    period_start_date_in_seconds: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_value: Option<i64>,
    period_end_date_in_seconds: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    interval_unit: Option<String>,
    interval_length: Option<i64>,
    discount_percent: Option<f64>,
    discount_percent_value: Option<f64>,
    discount_percent_display: Option<String>,
    discount_total: Option<f64>,
    discount_total_display: Option<String>,
    discount_total_in_payout_currency: Option<f64>,
    discount_total_in_payout_currency_display: Option<String>,
    unit_discount: Option<f64>,
    unit_discount_display: Option<String>,
    unit_discount_in_payout_currency: Option<f64>,
    unit_discount_in_payout_currency_display: Option<String>,
    price: Option<f64>,
    price_display: Option<String>,
    price_in_payout_currency: Option<f64>,
    price_in_payout_currency_display: Option<String>,
    price_total: Option<f64>,
    price_total_display: Option<String>,
    price_total_in_payout_currency: Option<f64>,
    price_total_in_payout_currency_display: Option<String>,
    unit_price: Option<f64>,
    unit_price_display: Option<String>,
    unit_price_in_payout_currency: Option<f64>,
    unit_price_in_payout_currency_display: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    total_in_payout_currency: Option<f64>,
    total_in_payout_currency_display: Option<String>,
    total_with_taxes: Option<f64>,
    total_with_taxes_display: Option<String>,
    total_with_taxes_in_payout_currency: Option<f64>,
    total_with_taxes_in_payout_currency_display: Option<String>,
}

impl ResumeSubscriptionResponseInstructionsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn is_not_trial(mut self, value: bool) -> Self {
        self.is_not_trial = Some(value);
        self
    }

    pub fn period_start_date(mut self, value: i64) -> Self {
        self.period_start_date = Some(value);
        self
    }

    pub fn period_start_date_value(mut self, value: i64) -> Self {
        self.period_start_date_value = Some(value);
        self
    }

    pub fn period_start_date_in_seconds(mut self, value: i64) -> Self {
        self.period_start_date_in_seconds = Some(value);
        self
    }

    pub fn period_start_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display = Some(value.into());
        self
    }

    pub fn period_start_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn period_end_date(mut self, value: i64) -> Self {
        self.period_end_date = Some(value);
        self
    }

    pub fn period_end_date_value(mut self, value: i64) -> Self {
        self.period_end_date_value = Some(value);
        self
    }

    pub fn period_end_date_in_seconds(mut self, value: i64) -> Self {
        self.period_end_date_in_seconds = Some(value);
        self
    }

    pub fn period_end_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display = Some(value.into());
        self
    }

    pub fn period_end_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn discount_percent(mut self, value: f64) -> Self {
        self.discount_percent = Some(value);
        self
    }

    pub fn discount_percent_value(mut self, value: f64) -> Self {
        self.discount_percent_value = Some(value);
        self
    }

    pub fn discount_percent_display(mut self, value: impl Into<String>) -> Self {
        self.discount_percent_display = Some(value.into());
        self
    }

    pub fn discount_total(mut self, value: f64) -> Self {
        self.discount_total = Some(value);
        self
    }

    pub fn discount_total_display(mut self, value: impl Into<String>) -> Self {
        self.discount_total_display = Some(value.into());
        self
    }

    pub fn discount_total_in_payout_currency(mut self, value: f64) -> Self {
        self.discount_total_in_payout_currency = Some(value);
        self
    }

    pub fn discount_total_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.discount_total_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn unit_discount(mut self, value: f64) -> Self {
        self.unit_discount = Some(value);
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

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn price_display(mut self, value: impl Into<String>) -> Self {
        self.price_display = Some(value.into());
        self
    }

    pub fn price_in_payout_currency(mut self, value: f64) -> Self {
        self.price_in_payout_currency = Some(value);
        self
    }

    pub fn price_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.price_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn price_total(mut self, value: f64) -> Self {
        self.price_total = Some(value);
        self
    }

    pub fn price_total_display(mut self, value: impl Into<String>) -> Self {
        self.price_total_display = Some(value.into());
        self
    }

    pub fn price_total_in_payout_currency(mut self, value: f64) -> Self {
        self.price_total_in_payout_currency = Some(value);
        self
    }

    pub fn price_total_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.price_total_in_payout_currency_display = Some(value.into());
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

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn total_display(mut self, value: impl Into<String>) -> Self {
        self.total_display = Some(value.into());
        self
    }

    pub fn total_in_payout_currency(mut self, value: f64) -> Self {
        self.total_in_payout_currency = Some(value);
        self
    }

    pub fn total_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.total_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn total_with_taxes(mut self, value: f64) -> Self {
        self.total_with_taxes = Some(value);
        self
    }

    pub fn total_with_taxes_display(mut self, value: impl Into<String>) -> Self {
        self.total_with_taxes_display = Some(value.into());
        self
    }

    pub fn total_with_taxes_in_payout_currency(mut self, value: f64) -> Self {
        self.total_with_taxes_in_payout_currency = Some(value);
        self
    }

    pub fn total_with_taxes_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.total_with_taxes_in_payout_currency_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResumeSubscriptionResponseInstructionsItem`].
    pub fn build(self) -> Result<ResumeSubscriptionResponseInstructionsItem, BuildError> {
        Ok(ResumeSubscriptionResponseInstructionsItem {
            product: self.product,
            r#type: self.r#type,
            is_not_trial: self.is_not_trial,
            period_start_date: self.period_start_date,
            period_start_date_value: self.period_start_date_value,
            period_start_date_in_seconds: self.period_start_date_in_seconds,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_value: self.period_end_date_value,
            period_end_date_in_seconds: self.period_end_date_in_seconds,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            interval_unit: self.interval_unit,
            interval_length: self.interval_length,
            discount_percent: self.discount_percent,
            discount_percent_value: self.discount_percent_value,
            discount_percent_display: self.discount_percent_display,
            discount_total: self.discount_total,
            discount_total_display: self.discount_total_display,
            discount_total_in_payout_currency: self.discount_total_in_payout_currency,
            discount_total_in_payout_currency_display: self
                .discount_total_in_payout_currency_display,
            unit_discount: self.unit_discount,
            unit_discount_display: self.unit_discount_display,
            unit_discount_in_payout_currency: self.unit_discount_in_payout_currency,
            unit_discount_in_payout_currency_display: self.unit_discount_in_payout_currency_display,
            price: self.price,
            price_display: self.price_display,
            price_in_payout_currency: self.price_in_payout_currency,
            price_in_payout_currency_display: self.price_in_payout_currency_display,
            price_total: self.price_total,
            price_total_display: self.price_total_display,
            price_total_in_payout_currency: self.price_total_in_payout_currency,
            price_total_in_payout_currency_display: self.price_total_in_payout_currency_display,
            unit_price: self.unit_price,
            unit_price_display: self.unit_price_display,
            unit_price_in_payout_currency: self.unit_price_in_payout_currency,
            unit_price_in_payout_currency_display: self.unit_price_in_payout_currency_display,
            total: self.total,
            total_display: self.total_display,
            total_in_payout_currency: self.total_in_payout_currency,
            total_in_payout_currency_display: self.total_in_payout_currency_display,
            total_with_taxes: self.total_with_taxes,
            total_with_taxes_display: self.total_with_taxes_display,
            total_with_taxes_in_payout_currency: self.total_with_taxes_in_payout_currency,
            total_with_taxes_in_payout_currency_display: self
                .total_with_taxes_in_payout_currency_display,
        })
    }
}
