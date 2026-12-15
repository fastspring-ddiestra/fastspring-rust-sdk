pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdRecipientsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<GetOrdersByIdRecipient>,
}

impl GetOrdersByIdRecipientsItem {
    pub fn builder() -> GetOrdersByIdRecipientsItemBuilder {
        <GetOrdersByIdRecipientsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdRecipientsItemBuilder {
    recipient: Option<GetOrdersByIdRecipient>,
}

impl GetOrdersByIdRecipientsItemBuilder {
    pub fn recipient(mut self, value: GetOrdersByIdRecipient) -> Self {
        self.recipient = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdRecipientsItem`].
    pub fn build(self) -> Result<GetOrdersByIdRecipientsItem, BuildError> {
        Ok(GetOrdersByIdRecipientsItem {
            recipient: self.recipient,
        })
    }
}
