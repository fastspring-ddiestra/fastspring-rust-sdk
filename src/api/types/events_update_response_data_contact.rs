pub use crate::prelude::*;

/// Contact details in the event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventsUpdateResponseDataContact {
    /// First name of the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Last name of the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Email address of the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Company name associated with the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Contact's phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Contact subscription status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

impl EventsUpdateResponseDataContact {
    pub fn builder() -> EventsUpdateResponseDataContactBuilder {
        <EventsUpdateResponseDataContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventsUpdateResponseDataContactBuilder {
    first: Option<String>,
    last: Option<String>,
    email: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    subscribed: Option<bool>,
}

impl EventsUpdateResponseDataContactBuilder {
    pub fn first(mut self, value: impl Into<String>) -> Self {
        self.first = Some(value.into());
        self
    }

    pub fn last(mut self, value: impl Into<String>) -> Self {
        self.last = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventsUpdateResponseDataContact`].
    pub fn build(self) -> Result<EventsUpdateResponseDataContact, BuildError> {
        Ok(EventsUpdateResponseDataContact {
            first: self.first,
            last: self.last,
            email: self.email,
            company: self.company,
            phone: self.phone,
            subscribed: self.subscribed,
        })
    }
}
