pub use crate::prelude::*;

/// Preview output for a single region (country + currency).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxResult {
    /// ISO 3166-1 alpha-2 country code for this result group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// ISO 4217 currency code used for amounts in this group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Group-level postal/ZIP code (if provided in the request).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
    /// Number of items evaluated in this group (pre-pagination).
    #[serde(rename = "totalGroupItems")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_group_items: Option<i64>,
    /// One entry per requested item (aligned to the input order within the group).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<TaxResultItem>>,
}

impl TaxResult {
    pub fn builder() -> TaxResultBuilder {
        <TaxResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxResultBuilder {
    country: Option<String>,
    currency: Option<String>,
    zip: Option<String>,
    total_group_items: Option<i64>,
    items: Option<Vec<TaxResultItem>>,
}

impl TaxResultBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn zip(mut self, value: impl Into<String>) -> Self {
        self.zip = Some(value.into());
        self
    }

    pub fn total_group_items(mut self, value: i64) -> Self {
        self.total_group_items = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<TaxResultItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxResult`].
    pub fn build(self) -> Result<TaxResult, BuildError> {
        Ok(TaxResult {
            country: self.country,
            currency: self.currency,
            zip: self.zip,
            total_group_items: self.total_group_items,
            items: self.items,
        })
    }
}
