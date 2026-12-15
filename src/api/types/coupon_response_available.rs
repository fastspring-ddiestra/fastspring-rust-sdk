pub use crate::prelude::*;

/// Active date range for the coupon. Returns `{}` when no date restrictions are configured.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CouponResponseAvailable {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

impl CouponResponseAvailable {
    pub fn builder() -> CouponResponseAvailableBuilder {
        <CouponResponseAvailableBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CouponResponseAvailableBuilder {
    start: Option<String>,
    end: Option<String>,
}

impl CouponResponseAvailableBuilder {
    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CouponResponseAvailable`].
    pub fn build(self) -> Result<CouponResponseAvailable, BuildError> {
        Ok(CouponResponseAvailable {
            start: self.start,
            end: self.end,
        })
    }
}
