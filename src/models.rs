use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::error::AppError;

const MAX_TITLE_LEN: usize = 255;

#[derive(Debug, Serialize, FromRow)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePost {
    pub title: String,
    pub content: String,
}

/// Partial update: only the fields that are provided get changed.
#[derive(Debug, Deserialize)]
pub struct UpdatePost {
    pub title: Option<String>,
    pub content: Option<String>,
}

fn validate_title(title: &str) -> Result<String, AppError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("title must not be empty".into()));
    }
    if title.chars().count() > MAX_TITLE_LEN {
        return Err(AppError::BadRequest(format!(
            "title must be at most {MAX_TITLE_LEN} characters"
        )));
    }
    Ok(title.to_string())
}

fn validate_content(content: &str) -> Result<String, AppError> {
    let content = content.trim();
    if content.is_empty() {
        return Err(AppError::BadRequest("content must not be empty".into()));
    }
    Ok(content.to_string())
}

impl CreatePost {
    /// Returns the trimmed `(title, content)` pair, or a validation error.
    pub fn validate(&self) -> Result<(String, String), AppError> {
        Ok((validate_title(&self.title)?, validate_content(&self.content)?))
    }
}

impl UpdatePost {
    /// Returns the trimmed `(title, content)` pair, or a validation error.
    pub fn validate(&self) -> Result<(Option<String>, Option<String>), AppError> {
        if self.title.is_none() && self.content.is_none() {
            return Err(AppError::BadRequest(
                "provide at least one of: title, content".into(),
            ));
        }
        let title = self.title.as_deref().map(validate_title).transpose()?;
        let content = self.content.as_deref().map(validate_content).transpose()?;
        Ok((title, content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_trims_and_accepts_valid_input() {
        let input = CreatePost {
            title: "  Hello  ".into(),
            content: " World ".into(),
        };
        let (title, content) = input.validate().unwrap();
        assert_eq!(title, "Hello");
        assert_eq!(content, "World");
    }

    #[test]
    fn create_rejects_blank_title() {
        let input = CreatePost {
            title: "   ".into(),
            content: "body".into(),
        };
        assert!(matches!(input.validate(), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn create_rejects_blank_content() {
        let input = CreatePost {
            title: "title".into(),
            content: "".into(),
        };
        assert!(matches!(input.validate(), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn create_rejects_too_long_title() {
        let input = CreatePost {
            title: "a".repeat(MAX_TITLE_LEN + 1),
            content: "body".into(),
        };
        assert!(matches!(input.validate(), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn update_requires_at_least_one_field() {
        let input = UpdatePost {
            title: None,
            content: None,
        };
        assert!(matches!(input.validate(), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn update_allows_partial_fields() {
        let input = UpdatePost {
            title: Some(" New ".into()),
            content: None,
        };
        let (title, content) = input.validate().unwrap();
        assert_eq!(title.as_deref(), Some("New"));
        assert!(content.is_none());
    }

    #[test]
    fn update_rejects_blank_provided_field() {
        let input = UpdatePost {
            title: None,
            content: Some("  ".into()),
        };
        assert!(matches!(input.validate(), Err(AppError::BadRequest(_))));
    }
}
