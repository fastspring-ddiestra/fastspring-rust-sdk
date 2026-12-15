pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateResponseResponse {
    /// Unique identifier for the cancel survey record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The cancel reason ID that was saved.
    #[serde(rename = "reasonId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// Predefined name for the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Label shown to the user in the cancel survey.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Long-form explanation of the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// User-submitted feedback captured during the cancellation.
    #[serde(rename = "feedbackText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_text: Option<String>,
    /// Language code used when the cancel survey was submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

impl CreateResponseResponse {
    pub fn builder() -> CreateResponseResponseBuilder {
        <CreateResponseResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateResponseResponseBuilder {
    id: Option<String>,
    reason_id: Option<String>,
    name: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    feedback_text: Option<String>,
    lang: Option<String>,
}

impl CreateResponseResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    /// Consumes the builder and constructs a [`CreateResponseResponse`].
    pub fn build(self) -> Result<CreateResponseResponse, BuildError> {
        Ok(CreateResponseResponse {
            id: self.id,
            reason_id: self.reason_id,
            name: self.name,
            display_name: self.display_name,
            description: self.description,
            feedback_text: self.feedback_text,
            lang: self.lang,
        })
    }
}
