pub use crate::prelude::*;

/// Discount applied to a subscription, note: it is a bit different from DiscountApplied.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountAddOn {
    /// Indicates if the discount is applied immediately.
    #[serde(rename = "applyDiscountImmediately")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_discount_immediately: Option<bool>,
    /// Path to the discount source, either product path or coupon code.
    #[serde(rename = "discountPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_path: Option<String>,
    /// Duration of the discount in billing periods. Null if indefinite.
    #[serde(rename = "discountDuration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_duration: Option<String>,
    /// Percentage value of the discount.
    #[serde(rename = "percentValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percent_value: Option<f64>,
    /// Fixed amount discount value.
    #[serde(rename = "discountValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_value: Option<f64>,
}

impl DiscountAddOn {
    pub fn builder() -> DiscountAddOnBuilder {
        <DiscountAddOnBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountAddOnBuilder {
    apply_discount_immediately: Option<bool>,
    discount_path: Option<String>,
    discount_duration: Option<String>,
    percent_value: Option<f64>,
    discount_value: Option<f64>,
}

impl DiscountAddOnBuilder {
    pub fn apply_discount_immediately(mut self, value: bool) -> Self {
        self.apply_discount_immediately = Some(value);
        self
    }

    pub fn discount_path(mut self, value: impl Into<String>) -> Self {
        self.discount_path = Some(value.into());
        self
    }

    pub fn discount_duration(mut self, value: impl Into<String>) -> Self {
        self.discount_duration = Some(value.into());
        self
    }

    pub fn percent_value(mut self, value: f64) -> Self {
        self.percent_value = Some(value);
        self
    }

    pub fn discount_value(mut self, value: f64) -> Self {
        self.discount_value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DiscountAddOn`].
    pub fn build(self) -> Result<DiscountAddOn, BuildError> {
        Ok(DiscountAddOn {
            apply_discount_immediately: self.apply_discount_immediately,
            discount_path: self.discount_path,
            discount_duration: self.discount_duration,
            percent_value: self.percent_value,
            discount_value: self.discount_value,
        })
    }
}
