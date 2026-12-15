pub use crate::prelude::*;

/// Filter conditions that were applied to generate the report.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostSubscriptionSyncResponseRequestFilter {
    /// Start date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// List of product names to filter the report by.
    #[serde(rename = "productNames")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_names: Option<Vec<String>>,
    /// List of country names to filter the report by.
    #[serde(rename = "countryNames")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_names: Option<Vec<String>>,
}

impl PostSubscriptionSyncResponseRequestFilter {
    pub fn builder() -> PostSubscriptionSyncResponseRequestFilterBuilder {
        <PostSubscriptionSyncResponseRequestFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostSubscriptionSyncResponseRequestFilterBuilder {
    start_date: Option<String>,
    end_date: Option<String>,
    product_names: Option<Vec<String>>,
    country_names: Option<Vec<String>>,
}

impl PostSubscriptionSyncResponseRequestFilterBuilder {
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());
        self
    }

    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());
        self
    }

    pub fn product_names(mut self, value: Vec<String>) -> Self {
        self.product_names = Some(value);
        self
    }

    pub fn country_names(mut self, value: Vec<String>) -> Self {
        self.country_names = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostSubscriptionSyncResponseRequestFilter`].
    pub fn build(self) -> Result<PostSubscriptionSyncResponseRequestFilter, BuildError> {
        Ok(PostSubscriptionSyncResponseRequestFilter {
            start_date: self.start_date,
            end_date: self.end_date,
            product_names: self.product_names,
            country_names: self.country_names,
        })
    }
}
