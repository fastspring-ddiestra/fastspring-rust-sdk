pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderRecipientsItem {
    /// Recipient details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<SubscriptionEntriesResponseRecipient>,
}

impl SubscriptionEntriesResponseItemOrderRecipientsItem {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderRecipientsItemBuilder {
        <SubscriptionEntriesResponseItemOrderRecipientsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderRecipientsItemBuilder {
    recipient: Option<SubscriptionEntriesResponseRecipient>,
}

impl SubscriptionEntriesResponseItemOrderRecipientsItemBuilder {
    pub fn recipient(mut self, value: SubscriptionEntriesResponseRecipient) -> Self {
        self.recipient = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderRecipientsItem`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderRecipientsItem, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderRecipientsItem {
            recipient: self.recipient,
        })
    }
}
