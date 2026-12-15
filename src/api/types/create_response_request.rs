pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateResponseRequest {
    /// Unique ID of the subscription for which the survey is submitted.
    #[serde(default)]
    pub subscription: String,
    #[serde(rename = "cancelSurvey")]
    pub cancel_survey: CreateResponseRequestCancelSurvey,
}

impl CreateResponseRequest {
    pub fn builder() -> CreateResponseRequestBuilder {
        <CreateResponseRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateResponseRequestBuilder {
    subscription: Option<String>,
    cancel_survey: Option<CreateResponseRequestCancelSurvey>,
}

impl CreateResponseRequestBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn cancel_survey(mut self, value: CreateResponseRequestCancelSurvey) -> Self {
        self.cancel_survey = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateResponseRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscription`](CreateResponseRequestBuilder::subscription)
    /// - [`cancel_survey`](CreateResponseRequestBuilder::cancel_survey)
    pub fn build(self) -> Result<CreateResponseRequest, BuildError> {
        Ok(CreateResponseRequest {
            subscription: self
                .subscription
                .ok_or_else(|| BuildError::missing_field("subscription"))?,
            cancel_survey: self
                .cancel_survey
                .ok_or_else(|| BuildError::missing_field("cancel_survey"))?,
        })
    }
}
