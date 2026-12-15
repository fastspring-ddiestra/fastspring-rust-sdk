pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateResponseRequestCancelSurvey {
    /// ID of the cancel reason selected during cancellation.
    ///
    ///
    /// If `reasonId` is provided, it overrides `reasonName`.
    ///
    ///
    /// Each ID corresponds to a predefined system reason name:
    /// - 1 – cost
    /// - 2 – need
    /// - 3 – usability
    /// - 4 – support
    /// - 5 – integration
    /// - 6 – alternative
    /// - 7 – other
    #[serde(rename = "reasonId")]
    pub reason_id: CreateResponseRequestCancelSurveyReasonId,
    /// Optional. Used only if `reasonId` is not provided. Must exactly match a valid reason name.
    #[serde(rename = "reasonName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_name: Option<CreateResponseRequestCancelSurveyReasonName>,
    /// Optional freeform feedback submitted by the user.
    #[serde(rename = "feedbackText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_text: Option<String>,
    /// Language code used for localizing cancel reason fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<CreateResponseRequestCancelSurveyLang>,
}

impl CreateResponseRequestCancelSurvey {
    pub fn builder() -> CreateResponseRequestCancelSurveyBuilder {
        <CreateResponseRequestCancelSurveyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateResponseRequestCancelSurveyBuilder {
    reason_id: Option<CreateResponseRequestCancelSurveyReasonId>,
    reason_name: Option<CreateResponseRequestCancelSurveyReasonName>,
    feedback_text: Option<String>,
    lang: Option<CreateResponseRequestCancelSurveyLang>,
}

impl CreateResponseRequestCancelSurveyBuilder {
    pub fn reason_id(mut self, value: CreateResponseRequestCancelSurveyReasonId) -> Self {
        self.reason_id = Some(value);
        self
    }

    pub fn reason_name(mut self, value: CreateResponseRequestCancelSurveyReasonName) -> Self {
        self.reason_name = Some(value);
        self
    }

    pub fn feedback_text(mut self, value: impl Into<String>) -> Self {
        self.feedback_text = Some(value.into());
        self
    }

    pub fn lang(mut self, value: CreateResponseRequestCancelSurveyLang) -> Self {
        self.lang = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateResponseRequestCancelSurvey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason_id`](CreateResponseRequestCancelSurveyBuilder::reason_id)
    pub fn build(self) -> Result<CreateResponseRequestCancelSurvey, BuildError> {
        Ok(CreateResponseRequestCancelSurvey {
            reason_id: self
                .reason_id
                .ok_or_else(|| BuildError::missing_field("reason_id"))?,
            reason_name: self.reason_name,
            feedback_text: self.feedback_text,
            lang: self.lang,
        })
    }
}
