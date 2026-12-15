pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum GetAllAccountsAccountsItem {
    String(String),

    GetOneAccount(GetOneAccount),
}

impl GetAllAccountsAccountsItem {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_get_one_account(&self) -> bool {
        matches!(self, Self::GetOneAccount(_))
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

    pub fn as_get_one_account(&self) -> Option<&GetOneAccount> {
        match self {
            Self::GetOneAccount(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_get_one_account(self) -> Option<GetOneAccount> {
        match self {
            Self::GetOneAccount(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GetAllAccountsAccountsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::GetOneAccount(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
