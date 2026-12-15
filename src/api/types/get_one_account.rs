pub use crate::prelude::*;

/// An account. `action` and `result` are only returned by Retrieve an account, not for the account objects in List all accounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetOneAccount {
    /// The unique account identifier.
    #[serde(default)]
    pub id: String,
    /// The unique account identifier.
    #[serde(default)]
    pub account: String,
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<GetOneAccountContact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<GetOneAccountAddress>,
    /// Two-letter language code (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">ISO 639</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Two-letter country code (<a href="https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2">ISO 3166-1 alpha-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<GetOneAccountLookup>,
    /// FastSpring account URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<GetOneAccountPayment>,
    /// Array of orders placed by the associated account ID. Each order is represented by a unique order ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<String>>,
    /// Array of subscriptions added by the associated account ID. Each subscription is represented by a unique subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charges: Option<Vec<RetrieveCharges>>,
    /// A boolean indicating whether an account includes a subscription or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Tax exemption details, optional.
    #[serde(rename = "taxExemptionData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exemption_data: Option<String>,
}

impl GetOneAccount {
    pub fn builder() -> GetOneAccountBuilder {
        <GetOneAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountBuilder {
    id: Option<String>,
    account: Option<String>,
    action: Option<String>,
    contact: Option<GetOneAccountContact>,
    address: Option<GetOneAccountAddress>,
    language: Option<String>,
    country: Option<String>,
    lookup: Option<GetOneAccountLookup>,
    url: Option<String>,
    payment: Option<GetOneAccountPayment>,
    orders: Option<Vec<String>>,
    subscriptions: Option<Vec<String>>,
    charges: Option<Vec<RetrieveCharges>>,
    subscribed: Option<bool>,
    result: Option<String>,
    tax_exemption_data: Option<String>,
}

impl GetOneAccountBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn contact(mut self, value: GetOneAccountContact) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn address(mut self, value: GetOneAccountAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn lookup(mut self, value: GetOneAccountLookup) -> Self {
        self.lookup = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn payment(mut self, value: GetOneAccountPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn orders(mut self, value: Vec<String>) -> Self {
        self.orders = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<String>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    pub fn charges(mut self, value: Vec<RetrieveCharges>) -> Self {
        self.charges = Some(value);
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn tax_exemption_data(mut self, value: impl Into<String>) -> Self {
        self.tax_exemption_data = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GetOneAccountBuilder::id)
    /// - [`account`](GetOneAccountBuilder::account)
    pub fn build(self) -> Result<GetOneAccount, BuildError> {
        Ok(GetOneAccount {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            account: self
                .account
                .ok_or_else(|| BuildError::missing_field("account"))?,
            action: self.action,
            contact: self.contact,
            address: self.address,
            language: self.language,
            country: self.country,
            lookup: self.lookup,
            url: self.url,
            payment: self.payment,
            orders: self.orders,
            subscriptions: self.subscriptions,
            charges: self.charges,
            subscribed: self.subscribed,
            result: self.result,
            tax_exemption_data: self.tax_exemption_data,
        })
    }
}
