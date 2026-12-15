pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCoTermGroupRequest {
    /// The ID of the account the subscriptions belong to.
    #[serde(rename = "accountId")]
    #[serde(default)]
    pub account_id: String,
    /// Container for the group details.
    #[serde(rename = "coTermGroup")]
    #[serde(default)]
    pub co_term_group: CreateCoTermGroupRequestCoTermGroup,
}

impl CreateCoTermGroupRequest {
    pub fn builder() -> CreateCoTermGroupRequestBuilder {
        <CreateCoTermGroupRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCoTermGroupRequestBuilder {
    account_id: Option<String>,
    co_term_group: Option<CreateCoTermGroupRequestCoTermGroup>,
}

impl CreateCoTermGroupRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn co_term_group(mut self, value: CreateCoTermGroupRequestCoTermGroup) -> Self {
        self.co_term_group = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCoTermGroupRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateCoTermGroupRequestBuilder::account_id)
    /// - [`co_term_group`](CreateCoTermGroupRequestBuilder::co_term_group)
    pub fn build(self) -> Result<CreateCoTermGroupRequest, BuildError> {
        Ok(CreateCoTermGroupRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            co_term_group: self
                .co_term_group
                .ok_or_else(|| BuildError::missing_field("co_term_group"))?,
        })
    }
}
