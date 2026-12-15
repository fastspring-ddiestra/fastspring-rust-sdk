pub use crate::prelude::*;

/// The cancel survey the customer submitted. Empty when the subscription was canceled without a survey response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSurveyRecord {
    /// ID of the cancel reason.
    #[serde(rename = "reasonId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// Name of the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Display name of the cancel reason shown to users.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Long-form explanation of the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Freeform feedback provided by the customer.
    #[serde(rename = "feedbackText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_text: Option<String>,
    /// ISO 639-1 language code of the survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

impl CancelSurveyRecord {
    pub fn builder() -> CancelSurveyRecordBuilder {
        <CancelSurveyRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSurveyRecordBuilder {
    reason_id: Option<String>,
    name: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    feedback_text: Option<String>,
    lang: Option<String>,
}

impl CancelSurveyRecordBuilder {
    pub fn reason_id(mut self, value: impl Into<String>) -> Self {
        self.reason_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn feedback_text(mut self, value: impl Into<String>) -> Self {
        self.feedback_text = Some(value.into());
        self
    }

    pub fn lang(mut self, value: impl Into<String>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CancelSurveyRecord`].
    pub fn build(self) -> Result<CancelSurveyRecord, BuildError> {
        Ok(CancelSurveyRecord {
            reason_id: self.reason_id,
            name: self.name,
            display_name: self.display_name,
            description: self.description,
            feedback_text: self.feedback_text,
            lang: self.lang,
        })
    }
}
