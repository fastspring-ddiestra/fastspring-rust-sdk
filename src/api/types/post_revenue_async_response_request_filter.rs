pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueAsyncResponseRequestFilter {
    /// Start date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Last update reference date (YYYY-MM-DD).
    #[serde(rename = "syncDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_date: Option<String>,
    /// List of product names to filter by.
    #[serde(rename = "productNames")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_names: Option<Vec<String>>,
    /// List of product paths to filter the report by.
    #[serde(rename = "productPaths")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_paths: Option<Vec<String>>,
    /// The country code in 2-letter ISO format.
    #[serde(rename = "countryISO")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<Vec<String>>,
}

impl PostRevenueAsyncResponseRequestFilter {
    pub fn builder() -> PostRevenueAsyncResponseRequestFilterBuilder {
        <PostRevenueAsyncResponseRequestFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueAsyncResponseRequestFilterBuilder {
    start_date: Option<String>,
    end_date: Option<String>,
    sync_date: Option<String>,
    product_names: Option<Vec<String>>,
    product_paths: Option<Vec<String>>,
    country_iso: Option<Vec<String>>,
}

impl PostRevenueAsyncResponseRequestFilterBuilder {
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());
        self
    }

    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());
        self
    }

    pub fn sync_date(mut self, value: impl Into<String>) -> Self {
        self.sync_date = Some(value.into());
        self
    }

    pub fn product_names(mut self, value: Vec<String>) -> Self {
        self.product_names = Some(value);
        self
    }

    pub fn product_paths(mut self, value: Vec<String>) -> Self {
        self.product_paths = Some(value);
        self
    }

    pub fn country_iso(mut self, value: Vec<String>) -> Self {
        self.country_iso = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueAsyncResponseRequestFilter`].
    pub fn build(self) -> Result<PostRevenueAsyncResponseRequestFilter, BuildError> {
        Ok(PostRevenueAsyncResponseRequestFilter {
            start_date: self.start_date,
            end_date: self.end_date,
            sync_date: self.sync_date,
            product_names: self.product_names,
            product_paths: self.product_paths,
            country_iso: self.country_iso,
        })
    }
}
