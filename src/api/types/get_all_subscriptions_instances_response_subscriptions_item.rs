pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum GetAllSubscriptionsInstancesResponseSubscriptionsItem {
    String(String),

    GetASubscriptionResponse(GetASubscriptionResponse),
}

impl GetAllSubscriptionsInstancesResponseSubscriptionsItem {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_get_a_subscription_response(&self) -> bool {
        matches!(self, Self::GetASubscriptionResponse(_))
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_get_a_subscription_response(&self) -> Option<&GetASubscriptionResponse> {
        match self {
            Self::GetASubscriptionResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_get_a_subscription_response(self) -> Option<GetASubscriptionResponse> {
        match self {
            Self::GetASubscriptionResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GetAllSubscriptionsInstancesResponseSubscriptionsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::GetASubscriptionResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
