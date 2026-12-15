pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionHistoryResponseChangesItem {
    /// The timestamp when the change was inserted.
    #[serde(rename = "insertTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insert_timestamp: Option<i64>,
    /// Unique identifier for the subscription.
    #[serde(rename = "subscriptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    /// Unique identifier for the site.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Unique identifier for the change.
    #[serde(rename = "changeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_id: Option<String>,
    /// Indicates if the change is prorated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated: Option<bool>,
    /// Unique identifier for the order associated with the change.
    #[serde(rename = "orderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// Reference for the order associated with the change.
    #[serde(rename = "orderRef")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_ref: Option<String>,
    /// Type of item associated with the change.
    #[serde(rename = "itemType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    /// Unique identifier for the item.
    #[serde(rename = "itemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// Path of the product associated with the item.
    #[serde(rename = "itemProductPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_product_path: Option<String>,
    /// Display name of the product associated with the item.
    #[serde(rename = "itemProductDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_product_display: Option<String>,
    /// SKU of the product associated with the item.
    #[serde(rename = "itemProductSku")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_product_sku: Option<String>,
    /// Type of change made to the subscription.
    #[serde(rename = "changeType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// Previous state or quantity of the item.
    #[serde(rename = "changedFrom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_from: Option<String>,
    /// Display representation of the previous state or quantity.
    #[serde(rename = "changedFromDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_from_display: Option<String>,
    /// Updated state or quantity of the item.
    #[serde(rename = "changedTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_to: Option<String>,
    /// Display representation of the updated state or quantity.
    #[serde(rename = "changedToDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_to_display: Option<String>,
}

impl SubscriptionHistoryResponseChangesItem {
    pub fn builder() -> SubscriptionHistoryResponseChangesItemBuilder {
        <SubscriptionHistoryResponseChangesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionHistoryResponseChangesItemBuilder {
    insert_timestamp: Option<i64>,
    subscription_id: Option<String>,
    site_id: Option<String>,
    change_id: Option<String>,
    prorated: Option<bool>,
    order_id: Option<String>,
    order_ref: Option<String>,
    item_type: Option<String>,
    item_id: Option<String>,
    item_product_path: Option<String>,
    item_product_display: Option<String>,
    item_product_sku: Option<String>,
    change_type: Option<String>,
    changed_from: Option<String>,
    changed_from_display: Option<String>,
    changed_to: Option<String>,
    changed_to_display: Option<String>,
}

impl SubscriptionHistoryResponseChangesItemBuilder {
    pub fn insert_timestamp(mut self, value: i64) -> Self {
        self.insert_timestamp = Some(value);
        self
    }

    pub fn subscription_id(mut self, value: impl Into<String>) -> Self {
        self.subscription_id = Some(value.into());
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
        self
    }

    pub fn change_id(mut self, value: impl Into<String>) -> Self {
        self.change_id = Some(value.into());
        self
    }

    pub fn prorated(mut self, value: bool) -> Self {
        self.prorated = Some(value);
        self
    }

    pub fn order_id(mut self, value: impl Into<String>) -> Self {
        self.order_id = Some(value.into());
        self
    }

    pub fn order_ref(mut self, value: impl Into<String>) -> Self {
        self.order_ref = Some(value.into());
        self
    }

    pub fn item_type(mut self, value: impl Into<String>) -> Self {
        self.item_type = Some(value.into());
        self
    }

    pub fn item_id(mut self, value: impl Into<String>) -> Self {
        self.item_id = Some(value.into());
        self
    }

    pub fn item_product_path(mut self, value: impl Into<String>) -> Self {
        self.item_product_path = Some(value.into());
        self
    }

    pub fn item_product_display(mut self, value: impl Into<String>) -> Self {
        self.item_product_display = Some(value.into());
        self
    }

    pub fn item_product_sku(mut self, value: impl Into<String>) -> Self {
        self.item_product_sku = Some(value.into());
        self
    }

    pub fn change_type(mut self, value: impl Into<String>) -> Self {
        self.change_type = Some(value.into());
        self
    }

    pub fn changed_from(mut self, value: impl Into<String>) -> Self {
        self.changed_from = Some(value.into());
        self
    }

    pub fn changed_from_display(mut self, value: impl Into<String>) -> Self {
        self.changed_from_display = Some(value.into());
        self
    }

    pub fn changed_to(mut self, value: impl Into<String>) -> Self {
        self.changed_to = Some(value.into());
        self
    }

    pub fn changed_to_display(mut self, value: impl Into<String>) -> Self {
        self.changed_to_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionHistoryResponseChangesItem`].
    pub fn build(self) -> Result<SubscriptionHistoryResponseChangesItem, BuildError> {
        Ok(SubscriptionHistoryResponseChangesItem {
            insert_timestamp: self.insert_timestamp,
            subscription_id: self.subscription_id,
            site_id: self.site_id,
            change_id: self.change_id,
            prorated: self.prorated,
            order_id: self.order_id,
            order_ref: self.order_ref,
            item_type: self.item_type,
            item_id: self.item_id,
            item_product_path: self.item_product_path,
            item_product_display: self.item_product_display,
            item_product_sku: self.item_product_sku,
            change_type: self.change_type,
            changed_from: self.changed_from,
            changed_from_display: self.changed_from_display,
            changed_to: self.changed_to,
            changed_to_display: self.changed_to_display,
        })
    }
}
