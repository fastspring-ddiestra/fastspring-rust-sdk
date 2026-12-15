pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountPayment {
    /// Total of payment methods available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<i64>,
    /// Total of active payment methods available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<i64>,
}

impl GetOneAccountPayment {
    pub fn builder() -> GetOneAccountPaymentBuilder {
        <GetOneAccountPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountPaymentBuilder {
    methods: Option<i64>,
    active: Option<i64>,
}

impl GetOneAccountPaymentBuilder {
    pub fn methods(mut self, value: i64) -> Self {
        self.methods = Some(value);
        self
    }

    pub fn active(mut self, value: i64) -> Self {
        self.active = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccountPayment`].
    pub fn build(self) -> Result<GetOneAccountPayment, BuildError> {
        Ok(GetOneAccountPayment {
            methods: self.methods,
            active: self.active,
        })
    }
}
