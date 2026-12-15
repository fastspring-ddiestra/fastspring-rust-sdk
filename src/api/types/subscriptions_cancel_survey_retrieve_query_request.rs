pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionsCancelSurveyRetrieveQueryRequest {
    /// Language code for localization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<RetrieveCancelSurveyRequestLang>,
}

impl SubscriptionsCancelSurveyRetrieveQueryRequest {
    pub fn builder() -> SubscriptionsCancelSurveyRetrieveQueryRequestBuilder {
        <SubscriptionsCancelSurveyRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionsCancelSurveyRetrieveQueryRequestBuilder {
    lang: Option<RetrieveCancelSurveyRequestLang>,
}

impl SubscriptionsCancelSurveyRetrieveQueryRequestBuilder {
    pub fn lang(mut self, value: RetrieveCancelSurveyRequestLang) -> Self {
        self.lang = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionsCancelSurveyRetrieveQueryRequest`].
    pub fn build(self) -> Result<SubscriptionsCancelSurveyRetrieveQueryRequest, BuildError> {
        Ok(SubscriptionsCancelSurveyRetrieveQueryRequest { lang: self.lang })
    }
}
