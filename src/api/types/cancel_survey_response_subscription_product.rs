pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSurveyResponseSubscriptionProduct {
    /// Unique identifier to reference a specific product, also known as the product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Display name of the product.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl CancelSurveyResponseSubscriptionProduct {
    pub fn builder() -> CancelSurveyResponseSubscriptionProductBuilder {
        <CancelSurveyResponseSubscriptionProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSurveyResponseSubscriptionProductBuilder {
    path: Option<String>,
    display_name: Option<String>,
}

impl CancelSurveyResponseSubscriptionProductBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CancelSurveyResponseSubscriptionProduct`].
    pub fn build(self) -> Result<CancelSurveyResponseSubscriptionProduct, BuildError> {
        Ok(CancelSurveyResponseSubscriptionProduct {
            path: self.path,
            display_name: self.display_name,
        })
    }
}
