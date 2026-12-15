pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxGroup {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(default)]
    pub country: String,
    /// ISO 4217 currency code for prices and taxes in this group.
    #[serde(default)]
    pub currency: String,
    /// Optional group-level postal/ZIP code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
    #[serde(default)]
    pub items: Vec<TaxGroupItem>,
}

impl TaxGroup {
    pub fn builder() -> TaxGroupBuilder {
        <TaxGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxGroupBuilder {
    country: Option<String>,
    currency: Option<String>,
    zip: Option<String>,
    items: Option<Vec<TaxGroupItem>>,
}

impl TaxGroupBuilder {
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

    pub fn items(mut self, value: Vec<TaxGroupItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxGroup`].
    /// This method will fail if any of the following fields are not set:
    /// - [`country`](TaxGroupBuilder::country)
    /// - [`currency`](TaxGroupBuilder::currency)
    /// - [`items`](TaxGroupBuilder::items)
    pub fn build(self) -> Result<TaxGroup, BuildError> {
        Ok(TaxGroup {
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            zip: self.zip,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
