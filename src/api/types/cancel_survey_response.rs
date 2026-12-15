pub use crate::prelude::*;

/// Cancel survey state of a subscription. For an active subscription the response has `reasons`
/// (the cancel reasons to display); for a subscription that was already canceled it has
/// `cancelSurvey` (the reason and feedback recorded at cancellation) instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSurveyResponse {
    /// Language code used for localized reason fields, or used when the cancel survey was submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Site identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// Subscription and product metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<CancelSurveyResponseSubscription>,
    /// List of cancel reasons configured for this subscription. Present only when the subscription is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasons: Option<Vec<CancelReason>>,
    #[serde(rename = "cancelSurvey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_survey: Option<CancelSurveyRecord>,
}

impl CancelSurveyResponse {
    pub fn builder() -> CancelSurveyResponseBuilder {
        <CancelSurveyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSurveyResponseBuilder {
    language: Option<String>,
    site: Option<String>,
    subscription: Option<CancelSurveyResponseSubscription>,
    reasons: Option<Vec<CancelReason>>,
    cancel_survey: Option<CancelSurveyRecord>,
}

impl CancelSurveyResponseBuilder {
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn site(mut self, value: impl Into<String>) -> Self {
        self.site = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: CancelSurveyResponseSubscription) -> Self {
        self.subscription = Some(value);
        self
    }

    pub fn reasons(mut self, value: Vec<CancelReason>) -> Self {
        self.reasons = Some(value);
        self
    }

    pub fn cancel_survey(mut self, value: CancelSurveyRecord) -> Self {
        self.cancel_survey = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelSurveyResponse`].
    pub fn build(self) -> Result<CancelSurveyResponse, BuildError> {
        Ok(CancelSurveyResponse {
            language: self.language,
            site: self.site,
            subscription: self.subscription,
            reasons: self.reasons,
            cancel_survey: self.cancel_survey,
        })
    }
}
