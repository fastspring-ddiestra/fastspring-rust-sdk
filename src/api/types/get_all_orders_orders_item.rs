pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum GetAllOrdersOrdersItem {
    String(String),

    GetOrdersById(GetOrdersById),
}

impl GetAllOrdersOrdersItem {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_get_orders_by_id(&self) -> bool {
        matches!(self, Self::GetOrdersById(_))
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

    pub fn as_get_orders_by_id(&self) -> Option<&GetOrdersById> {
        match self {
            Self::GetOrdersById(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_get_orders_by_id(self) -> Option<GetOrdersById> {
        match self {
            Self::GetOrdersById(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GetAllOrdersOrdersItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::GetOrdersById(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
