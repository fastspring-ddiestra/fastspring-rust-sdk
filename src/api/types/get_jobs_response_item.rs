pub use crate::prelude::*;

/// A single report-generation job record.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetJobsResponseItem {
    /// Unique identifier for the job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Current status of the job (e.g., PENDING, PROCESSING, COMPLETE, FAILED).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Name assigned to the job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Timestamp when the job was created (ISO 8601). The API returns it without a time zone offset (for example `2026-11-17T14:35:19`), so it isn't typed as `date-time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// Timestamp when the job was completed (ISO 8601). The API returns it without a time zone offset (for example `2026-11-17T14:35:22`), so it isn't typed as `date-time`.
    #[serde(rename = "completeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complete_date: Option<String>,
    /// URL to download the report once the job is complete.
    #[serde(rename = "downloadUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// List of emails to notify upon job completion.
    #[serde(rename = "notificationEmails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_emails: Option<Vec<String>>,
}

impl GetJobsResponseItem {
    pub fn builder() -> GetJobsResponseItemBuilder {
        <GetJobsResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetJobsResponseItemBuilder {
    id: Option<String>,
    status: Option<String>,
    name: Option<String>,
    created: Option<String>,
    complete_date: Option<String>,
    download_url: Option<String>,
    notification_emails: Option<Vec<String>>,
}

impl GetJobsResponseItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn created(mut self, value: impl Into<String>) -> Self {
        self.created = Some(value.into());
        self
    }

    pub fn complete_date(mut self, value: impl Into<String>) -> Self {
        self.complete_date = Some(value.into());
        self
    }

    pub fn download_url(mut self, value: impl Into<String>) -> Self {
        self.download_url = Some(value.into());
        self
    }

    pub fn notification_emails(mut self, value: Vec<String>) -> Self {
        self.notification_emails = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetJobsResponseItem`].
    pub fn build(self) -> Result<GetJobsResponseItem, BuildError> {
        Ok(GetJobsResponseItem {
            id: self.id,
            status: self.status,
            name: self.name,
            created: self.created,
            complete_date: self.complete_date,
            download_url: self.download_url,
            notification_emails: self.notification_emails,
        })
    }
}
