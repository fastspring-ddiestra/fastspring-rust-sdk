pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsRequestReturnsItem {
    /// Unique identifier for the order being returned or the order reference.
    #[serde(default)]
    pub order: String,
    /// Reason code for the return. The `reason` key in the request body accepts the following 10 unique values:
    ///
    /// | **Key**                      | **Reason**                                 |
    /// |------------------------------|--------------------------------------------|
    /// | `TAX_REFUND`                 | Tax return                                 |
    /// | `PRODUCT_NOT_RECEIVED`       | Product not received                       |
    /// | `PRODUCT_DIFFERENCE`         | Product not as expected                    |
    /// | `FRAUD`                      | Fraudulent transaction                     |
    /// | `ORDER_ERROR`                | Incorrect order or order error             |
    /// | `DISCOUNT`                   | Discount or coupon                         |
    /// | `DUPLICATE_ORDER`            | Duplicate order                            |
    /// | `COMPATIBILITY_ISSUE`        | Compatibility issue                        |
    /// | `OTHER`                      | Other reason                               |
    /// | `NONE`                       | None                                       |
    ///
    /// If your payload contains a value that doesn't match those in this table, FastSpring will still create the return but insert `None` as the reason for the return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<PostReturnsRequestReturnsItemReason>,
    /// Optional, customer-visible note explaining the return reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Notify the customer of the return via email.
    ///
    /// - `ORIGINAL` = Yes, notify the customer.
    /// - `NONE` = No notification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification: Option<PostReturnsRequestReturnsItemNotification>,
    /// Type of refund. Defaults to `FULL` if omitted.
    #[serde(rename = "refundType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_type: Option<PostReturnsRequestReturnsItemRefundType>,
    /// List of return items. Ignored when refundType = FULL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PostReturnsRequestReturnsItemItemsItem>>,
}

impl PostReturnsRequestReturnsItem {
    pub fn builder() -> PostReturnsRequestReturnsItemBuilder {
        <PostReturnsRequestReturnsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsRequestReturnsItemBuilder {
    order: Option<String>,
    reason: Option<PostReturnsRequestReturnsItemReason>,
    note: Option<String>,
    notification: Option<PostReturnsRequestReturnsItemNotification>,
    refund_type: Option<PostReturnsRequestReturnsItemRefundType>,
    items: Option<Vec<PostReturnsRequestReturnsItemItemsItem>>,
}

impl PostReturnsRequestReturnsItemBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn reason(mut self, value: PostReturnsRequestReturnsItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn notification(mut self, value: PostReturnsRequestReturnsItemNotification) -> Self {
        self.notification = Some(value);
        self
    }

    pub fn refund_type(mut self, value: PostReturnsRequestReturnsItemRefundType) -> Self {
        self.refund_type = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<PostReturnsRequestReturnsItemItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsRequestReturnsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`order`](PostReturnsRequestReturnsItemBuilder::order)
    pub fn build(self) -> Result<PostReturnsRequestReturnsItem, BuildError> {
        Ok(PostReturnsRequestReturnsItem {
            order: self
                .order
                .ok_or_else(|| BuildError::missing_field("order"))?,
            reason: self.reason,
            note: self.note,
            notification: self.notification,
            refund_type: self.refund_type,
            items: self.items,
        })
    }
}
