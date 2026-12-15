pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum GenerateSubscriptionReportV1Response {
    PostSubscriptionSyncResponse(PostSubscriptionSyncResponse),

    PostSubscriptionAsyncResponse(PostSubscriptionAsyncResponse),
}

impl GenerateSubscriptionReportV1Response {
    pub fn is_post_subscription_sync_response(&self) -> bool {
        matches!(self, Self::PostSubscriptionSyncResponse(_))
    }

    pub fn is_post_subscription_async_response(&self) -> bool {
        matches!(self, Self::PostSubscriptionAsyncResponse(_))
    }

    pub fn as_post_subscription_sync_response(&self) -> Option<&PostSubscriptionSyncResponse> {
        match self {
            Self::PostSubscriptionSyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_post_subscription_sync_response(self) -> Option<PostSubscriptionSyncResponse> {
        match self {
            Self::PostSubscriptionSyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_post_subscription_async_response(&self) -> Option<&PostSubscriptionAsyncResponse> {
        match self {
            Self::PostSubscriptionAsyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_post_subscription_async_response(self) -> Option<PostSubscriptionAsyncResponse> {
        match self {
            Self::PostSubscriptionAsyncResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GenerateSubscriptionReportV1Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PostSubscriptionSyncResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::PostSubscriptionAsyncResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
