pub use crate::prelude::*;

/// Applied tax details for the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxDetail {
    /// Jurisdiction used to determine the rate (e.g., country or state).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<String>,
    /// Tax category code used when calculating the rule.
    #[serde(rename = "taxCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
    /// Type of tax applied.
    #[serde(rename = "taxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type: Option<String>,
    /// Decimal tax rate applied.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_rate: Option<f64>,
    /// Percentage tax rate applied.
    #[serde(rename = "taxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_percent: Option<f64>,
    /// Calculated tax amount.
    #[serde(rename = "taxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_price: Option<f64>,
    /// Localized display string for the tax amount.
    #[serde(rename = "taxPriceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_price_display: Option<String>,
}

impl TaxDetail {
    pub fn builder() -> TaxDetailBuilder {
        <TaxDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxDetailBuilder {
    jurisdiction: Option<String>,
    tax_code: Option<String>,
    tax_type: Option<String>,
    tax_rate: Option<f64>,
    tax_percent: Option<f64>,
    tax_price: Option<f64>,
    tax_price_display: Option<String>,
}

impl TaxDetailBuilder {
    pub fn jurisdiction(mut self, value: impl Into<String>) -> Self {
        self.jurisdiction = Some(value.into());
        self
    }

    pub fn tax_code(mut self, value: impl Into<String>) -> Self {
        self.tax_code = Some(value.into());
        self
    }

    pub fn tax_type(mut self, value: impl Into<String>) -> Self {
        self.tax_type = Some(value.into());
        self
    }

    pub fn tax_rate(mut self, value: f64) -> Self {
        self.tax_rate = Some(value);
        self
    }

    pub fn tax_percent(mut self, value: f64) -> Self {
        self.tax_percent = Some(value);
        self
    }

    pub fn tax_price(mut self, value: f64) -> Self {
        self.tax_price = Some(value);
        self
    }

    pub fn tax_price_display(mut self, value: impl Into<String>) -> Self {
        self.tax_price_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaxDetail`].
    pub fn build(self) -> Result<TaxDetail, BuildError> {
        Ok(TaxDetail {
            jurisdiction: self.jurisdiction,
            tax_code: self.tax_code,
            tax_type: self.tax_type,
            tax_rate: self.tax_rate,
            tax_percent: self.tax_percent,
            tax_price: self.tax_price,
            tax_price_display: self.tax_price_display,
        })
    }
}
