pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryResponseResponseSurveysItem {
    /// Unique ID of the cancel survey response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ID of the subscription associated with the response.
    #[serde(rename = "subscriptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    /// ID of the cancel reason.
    #[serde(rename = "reasonId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// Predefined name for the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Label shown to the user.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Language code used for the survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Long-form explanation of the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Freeform feedback text submitted with the survey.
    #[serde(rename = "feedbackText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_text: Option<String>,
    /// ID of the site associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// Product path of the canceled subscription.
    #[serde(rename = "productPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_path: Option<String>,
    /// Timestamp when the cancel survey response was created.
    #[serde(rename = "creationTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_time: Option<String>,
}

impl QueryResponseResponseSurveysItem {
    pub fn builder() -> QueryResponseResponseSurveysItemBuilder {
        <QueryResponseResponseSurveysItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryResponseResponseSurveysItemBuilder {
    id: Option<String>,
    subscription_id: Option<String>,
    reason_id: Option<String>,
    name: Option<String>,
    display_name: Option<String>,
    lang: Option<String>,
    description: Option<String>,
    feedback_text: Option<String>,
    site: Option<String>,
    product_path: Option<String>,
    creation_time: Option<String>,
}

impl QueryResponseResponseSurveysItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn subscription_id(mut self, value: impl Into<String>) -> Self {
        self.subscription_id = Some(value.into());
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

    pub fn lang(mut self, value: impl Into<String>) -> Self {
        self.lang = Some(value.into());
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

    pub fn site(mut self, value: impl Into<String>) -> Self {
        self.site = Some(value.into());
        self
    }

    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn creation_time(mut self, value: impl Into<String>) -> Self {
        self.creation_time = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryResponseResponseSurveysItem`].
    pub fn build(self) -> Result<QueryResponseResponseSurveysItem, BuildError> {
        Ok(QueryResponseResponseSurveysItem {
            id: self.id,
            subscription_id: self.subscription_id,
            reason_id: self.reason_id,
            name: self.name,
            display_name: self.display_name,
            lang: self.lang,
            description: self.description,
            feedback_text: self.feedback_text,
            site: self.site,
            product_path: self.product_path,
            creation_time: self.creation_time,
        })
    }
}
