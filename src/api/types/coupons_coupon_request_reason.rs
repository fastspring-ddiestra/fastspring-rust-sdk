pub use crate::prelude::*;

/// Localized description of the discount, visible to customers at
/// checkout. Provide each translation as a key-value pair using the
/// ISO 639-1 language code as the key (e.g. `en`, `de`, `fr`).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CouponRequestReason {
    /// English localization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl CouponRequestReason {
    pub fn builder() -> CouponRequestReasonBuilder {
        <CouponRequestReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponRequestReasonBuilder {
    en: Option<String>,
}

impl CouponRequestReasonBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CouponRequestReason`].
    pub fn build(self) -> Result<CouponRequestReason, BuildError> {
        Ok(CouponRequestReason { en: self.en })
    }
}
