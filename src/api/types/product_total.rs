pub use crate::prelude::*;

/// Item total including applicable taxes in the group currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProductTotal {
    /// Total amount for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Localized display string for the item total.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
}

impl ProductTotal {
    pub fn builder() -> ProductTotalBuilder {
        <ProductTotalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductTotalBuilder {
    total: Option<f64>,
    total_display: Option<String>,
}

impl ProductTotalBuilder {
    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn total_display(mut self, value: impl Into<String>) -> Self {
        self.total_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductTotal`].
    pub fn build(self) -> Result<ProductTotal, BuildError> {
        Ok(ProductTotal {
            total: self.total,
            total_display: self.total_display,
        })
    }
}
