pub use crate::prelude::*;

/// Discount applied to a subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountApplied {
    /// Type of discount (e.g., "VOLUME_PERCENT_OFF").
    #[serde(rename = "discountType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_type: Option<String>,
    /// How long (in intervals) this discount is valid.
    #[serde(rename = "discountDuration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_duration: Option<i64>,
    /// Path or identifier for this discount.
    #[serde(rename = "discountPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_path: Option<String>,
    /// Discount amount per unit in base currency.
    #[serde(rename = "discountUnitAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_unit_amount: Option<f64>,
    /// Discount percentage applied.
    #[serde(rename = "discountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent: Option<f64>,
}

impl DiscountApplied {
    pub fn builder() -> DiscountAppliedBuilder {
        <DiscountAppliedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountAppliedBuilder {
    discount_type: Option<String>,
    discount_duration: Option<i64>,
    discount_path: Option<String>,
    discount_unit_amount: Option<f64>,
    discount_percent: Option<f64>,
}

impl DiscountAppliedBuilder {
    pub fn discount_type(mut self, value: impl Into<String>) -> Self {
        self.discount_type = Some(value.into());
        self
    }

    pub fn discount_duration(mut self, value: i64) -> Self {
        self.discount_duration = Some(value);
        self
    }

    pub fn discount_path(mut self, value: impl Into<String>) -> Self {
        self.discount_path = Some(value.into());
        self
    }

    pub fn discount_unit_amount(mut self, value: f64) -> Self {
        self.discount_unit_amount = Some(value);
        self
    }

    pub fn discount_percent(mut self, value: f64) -> Self {
        self.discount_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DiscountApplied`].
    pub fn build(self) -> Result<DiscountApplied, BuildError> {
        Ok(DiscountApplied {
            discount_type: self.discount_type,
            discount_duration: self.discount_duration,
            discount_path: self.discount_path,
            discount_unit_amount: self.discount_unit_amount,
            discount_percent: self.discount_percent,
        })
    }
}
