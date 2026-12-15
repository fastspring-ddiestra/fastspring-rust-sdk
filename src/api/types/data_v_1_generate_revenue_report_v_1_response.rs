pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum GenerateRevenueReportV1Response {
    PostRevenueSyncResponse(PostRevenueSyncResponse),

    PostRevenueAsyncResponse(PostRevenueAsyncResponse),
}

impl GenerateRevenueReportV1Response {
    pub fn is_post_revenue_sync_response(&self) -> bool {
        matches!(self, Self::PostRevenueSyncResponse(_))
    }

    pub fn is_post_revenue_async_response(&self) -> bool {
        matches!(self, Self::PostRevenueAsyncResponse(_))
    }

    pub fn as_post_revenue_sync_response(&self) -> Option<&PostRevenueSyncResponse> {
        match self {
            Self::PostRevenueSyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_post_revenue_sync_response(self) -> Option<PostRevenueSyncResponse> {
        match self {
            Self::PostRevenueSyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_post_revenue_async_response(&self) -> Option<&PostRevenueAsyncResponse> {
        match self {
            Self::PostRevenueAsyncResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_post_revenue_async_response(self) -> Option<PostRevenueAsyncResponse> {
        match self {
            Self::PostRevenueAsyncResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GenerateRevenueReportV1Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PostRevenueSyncResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::PostRevenueAsyncResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
