//! Portable application-domain types for the Rust migration.
//!
//! These are UI/domain models only. They do not define the on-disk database,
//! encrypted wire format, identity keys, or mesh protocol.

/// Limits applied to user-editable display data before it reaches the UI.
pub const MAX_DISPLAY_NAME_CHARS: usize = 32;
pub const MAX_STATUS_CHARS: usize = 80;
pub const MAX_BIO_CHARS: usize = 160;
pub const DEFAULT_ACCENT_COLOR: &str = "#32B8A6";
pub const MAX_MESSAGE_CHARS: usize = 4_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyDisplayName,
    DisplayNameTooLong,
    StatusTooLong,
    BioTooLong,
    InvalidAccentColor,
    EmptyConversationId,
    EmptyMessage,
    MessageTooLong,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Profile {
    pub display_name: String,
    pub status: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
}

fn default_accent_color() -> String { DEFAULT_ACCENT_COLOR.to_owned() }

impl Profile {
    pub fn new(display_name: impl Into<String>) -> Result<Self, ValidationError> {
        let display_name = display_name.into().trim().to_owned();
        if display_name.is_empty() {
            return Err(ValidationError::EmptyDisplayName);
        }
        if display_name.chars().count() > MAX_DISPLAY_NAME_CHARS {
            return Err(ValidationError::DisplayNameTooLong);
        }

        Ok(Self {
            display_name,
            status: String::new(),
            bio: String::new(),
            accent_color: default_accent_color(),
        })
    }

    pub fn set_bio(&mut self, bio: impl Into<String>) -> Result<(), ValidationError> {
        let bio = bio.into().trim().to_owned();
        if bio.chars().count() > MAX_BIO_CHARS {
            return Err(ValidationError::BioTooLong);
        }
        self.bio = bio;
        Ok(())
    }

    pub fn set_accent_color(&mut self, color: impl Into<String>) -> Result<(), ValidationError> {
        let color = color.into().trim().to_ascii_uppercase();
        if !["#32B8A6", "#5B8DEF", "#A879E8", "#E49A45", "#E56B8A"].contains(&color.as_str()) {
            return Err(ValidationError::InvalidAccentColor);
        }
        self.accent_color = color;
        Ok(())
    }

    pub fn set_status(&mut self, status: impl Into<String>) -> Result<(), ValidationError> {
        let status = status.into().trim().to_owned();
        if status.chars().count() > MAX_STATUS_CHARS {
            return Err(ValidationError::StatusTooLong);
        }
        self.status = status;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationSummary {
    pub id: String,
    pub display_name: String,
    pub last_message_preview: String,
    pub unread_count: u32,
    pub last_activity_ms: Option<u64>,
}

impl ConversationSummary {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.id.trim().is_empty() {
            return Err(ValidationError::EmptyConversationId);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageDraft {
    pub conversation_id: String,
    pub text: String,
}

impl MessageDraft {
    pub fn new(
        conversation_id: impl Into<String>,
        text: impl Into<String>,
    ) -> Result<Self, ValidationError> {
        let conversation_id = conversation_id.into().trim().to_owned();
        if conversation_id.is_empty() {
            return Err(ValidationError::EmptyConversationId);
        }

        let text = text.into().trim().to_owned();
        if text.is_empty() {
            return Err(ValidationError::EmptyMessage);
        }
        if text.chars().count() > MAX_MESSAGE_CHARS {
            return Err(ValidationError::MessageTooLong);
        }

        Ok(Self { conversation_id, text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_trims_name_and_starts_with_empty_status() {
        let profile = Profile::new("  Kime User  ").unwrap();
        assert_eq!(profile.display_name, "Kime User");
        assert!(profile.status.is_empty());
    }

    #[test]
    fn profile_rejects_empty_or_overlong_names() {
        assert_eq!(Profile::new("   "), Err(ValidationError::EmptyDisplayName));
        assert_eq!(
            Profile::new("x".repeat(MAX_DISPLAY_NAME_CHARS + 1)),
            Err(ValidationError::DisplayNameTooLong)
        );
    }

    #[test]
    fn profile_status_obeys_length_limit() {
        let mut profile = Profile::new("Kime").unwrap();
        assert!(profile.set_status("Available").is_ok());
        assert_eq!(
            profile.set_status("x".repeat(MAX_STATUS_CHARS + 1)),
            Err(ValidationError::StatusTooLong)
        );
    }

    #[test]
    fn message_draft_requires_a_conversation_and_nonempty_text() {
        assert_eq!(
            MessageDraft::new(" ", "Hello"),
            Err(ValidationError::EmptyConversationId)
        );
        assert_eq!(
            MessageDraft::new("conversation-1", "  "),
            Err(ValidationError::EmptyMessage)
        );
        assert_eq!(
            MessageDraft::new("conversation-1", "Hello").unwrap().text,
            "Hello"
        );
    }

    #[test]
    fn message_draft_rejects_overlong_text() {
        assert_eq!(
            MessageDraft::new("conversation-1", "x".repeat(MAX_MESSAGE_CHARS + 1)),
            Err(ValidationError::MessageTooLong)
        );
    }

    #[test]
    fn conversation_requires_an_identifier() {
        let conversation = ConversationSummary {
            id: " ".into(),
            display_name: "Contact".into(),
            last_message_preview: String::new(),
            unread_count: 0,
            last_activity_ms: None,
        };
        assert_eq!(conversation.validate(), Err(ValidationError::EmptyConversationId));
    }
}
