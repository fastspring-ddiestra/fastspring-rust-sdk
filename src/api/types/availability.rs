pub use crate::prelude::*;

/// Active date range for the coupon. When omitted, the coupon has no
/// date restrictions. Returns `{}` in GET responses when not configured.
///
/// Accepted date formats for both `start` and `end`:
/// - ISO 8601: `2026-06-01T00:00:00Z`
/// - Date only: `2026-06-01`
/// - Date and time: `2026-06-01 00:00`
///
/// Validation rules:
/// - `start` must not be a past date.
/// - `end` must not be a past date.
/// - `end` must be after `start`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Availability {
    /// Start date and time for coupon validity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// End date and time for coupon validity. Must be in the future and after `start`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

impl Availability {
    pub fn builder() -> AvailabilityBuilder {
        <AvailabilityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AvailabilityBuilder {
    start: Option<String>,
    end: Option<String>,
}

impl AvailabilityBuilder {
    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Availability`].
    pub fn build(self) -> Result<Availability, BuildError> {
        Ok(Availability {
            start: self.start,
            end: self.end,
        })
    }
}
