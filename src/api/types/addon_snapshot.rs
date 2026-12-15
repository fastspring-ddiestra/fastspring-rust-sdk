pub use crate::prelude::*;

/// Snapshot of an add-on product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddonSnapshot {
    /// Display name of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Product path ID of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Formatted price of the add-on.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Formatted prorated charge for the add-on.
    #[serde(rename = "proratedItemChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_charge_display: Option<String>,
}

impl AddonSnapshot {
    pub fn builder() -> AddonSnapshotBuilder {
        <AddonSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddonSnapshotBuilder {
    display: Option<String>,
    product: Option<String>,
    price_display: Option<String>,
    prorated_item_charge_display: Option<String>,
}

impl AddonSnapshotBuilder {
    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn price_display(mut self, value: impl Into<String>) -> Self {
        self.price_display = Some(value.into());
        self
    }

    pub fn prorated_item_charge_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_charge_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddonSnapshot`].
    pub fn build(self) -> Result<AddonSnapshot, BuildError> {
        Ok(AddonSnapshot {
            display: self.display,
            product: self.product,
            price_display: self.price_display,
            prorated_item_charge_display: self.prorated_item_charge_display,
        })
    }
}
