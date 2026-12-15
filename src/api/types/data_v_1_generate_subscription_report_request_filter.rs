pub use crate::prelude::*;

/// Filtering criteria for the subscription report, including date ranges, product filters, country codes, and segments.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateSubscriptionReportRequestFilter {
    /// Start date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "startDate")]
    #[serde(default)]
    pub start_date: String,
    /// End date (YYYY-MM-DD) for the reporting range.
    #[serde(rename = "endDate")]
    #[serde(default)]
    pub end_date: String,
    /// Last update reference date (YYYY-MM-DD).
    #[serde(rename = "syncDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_date: Option<String>,
    /// List of 2-letter country codes to filter the report by.
    #[serde(rename = "countryISO")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<Vec<String>>,
    /// List of product names to filter the report by.
    #[serde(rename = "productNames")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_names: Option<Vec<String>>,
    /// List of product paths to filter the report by.
    #[serde(rename = "productPaths")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_paths: Option<Vec<String>>,
    /// List of segment identifiers to filter the report by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<String>>,
}

impl GenerateSubscriptionReportRequestFilter {
    pub fn builder() -> GenerateSubscriptionReportRequestFilterBuilder {
        <GenerateSubscriptionReportRequestFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateSubscriptionReportRequestFilterBuilder {
    start_date: Option<String>,
    end_date: Option<String>,
    sync_date: Option<String>,
    country_iso: Option<Vec<String>>,
    product_names: Option<Vec<String>>,
    product_paths: Option<Vec<String>>,
    segments: Option<Vec<String>>,
}

impl GenerateSubscriptionReportRequestFilterBuilder {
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

    pub fn country_iso(mut self, value: Vec<String>) -> Self {
        self.country_iso = Some(value);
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

    pub fn segments(mut self, value: Vec<String>) -> Self {
        self.segments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerateSubscriptionReportRequestFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_date`](GenerateSubscriptionReportRequestFilterBuilder::start_date)
    /// - [`end_date`](GenerateSubscriptionReportRequestFilterBuilder::end_date)
    pub fn build(self) -> Result<GenerateSubscriptionReportRequestFilter, BuildError> {
        Ok(GenerateSubscriptionReportRequestFilter {
            start_date: self
                .start_date
                .ok_or_else(|| BuildError::missing_field("start_date"))?,
            end_date: self
                .end_date
                .ok_or_else(|| BuildError::missing_field("end_date"))?,
            sync_date: self.sync_date,
            country_iso: self.country_iso,
            product_names: self.product_names,
            product_paths: self.product_paths,
            segments: self.segments,
        })
    }
}
