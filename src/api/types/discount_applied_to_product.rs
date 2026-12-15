pub use crate::prelude::*;

/// Discount applied for buying 5 items.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountAppliedToProduct {
    /// The discount percentage.
    #[serde(rename = "discountPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_percent: Option<f64>,
    /// The discount value.
    #[serde(rename = "discountValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_value: Option<f64>,
    /// The display format for the discount.
    #[serde(rename = "discountValueDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_value_display: Option<String>,
    /// The price per unit after the discount.
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unit_price: Option<f64>,
    /// The display format for the unit price.
    #[serde(rename = "unitPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_display: Option<String>,
}

impl DiscountAppliedToProduct {
    pub fn builder() -> DiscountAppliedToProductBuilder {
        <DiscountAppliedToProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountAppliedToProductBuilder {
    discount_percent: Option<f64>,
    discount_value: Option<f64>,
    discount_value_display: Option<String>,
    unit_price: Option<f64>,
    unit_price_display: Option<String>,
}

impl DiscountAppliedToProductBuilder {
    pub fn discount_percent(mut self, value: f64) -> Self {
        self.discount_percent = Some(value);
        self
    }

    pub fn discount_value(mut self, value: f64) -> Self {
        self.discount_value = Some(value);
        self
    }

    pub fn discount_value_display(mut self, value: impl Into<String>) -> Self {
        self.discount_value_display = Some(value.into());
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

    /// Consumes the builder and constructs a [`DiscountAppliedToProduct`].
    pub fn build(self) -> Result<DiscountAppliedToProduct, BuildError> {
        Ok(DiscountAppliedToProduct {
            discount_percent: self.discount_percent,
            discount_value: self.discount_value,
            discount_value_display: self.discount_value_display,
            unit_price: self.unit_price,
            unit_price_display: self.unit_price_display,
        })
    }
}
