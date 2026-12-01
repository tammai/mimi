//! Provider-neutral failures of an independent text-translation request.
//! Labels are content-free and safe for diagnostics.

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextTranslationError {
    Apple(&'static str),
    DeepLX(super::deeplx::DeepLXError),
    DeepL(super::deepl::DeepLError),
    OpenAICompatible(super::openai_compatible::OpenAICompatibleError),
    MissingTextTranslation,
    UnsupportedSource,
    RequestTimedOut,
    RequestFailed { status_code: u16, message: String },
}

impl std::fmt::Display for TextTranslationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Apple(label) => write!(f, "{label}"),
            Self::DeepLX(error) => write!(f, "{error}"),
            Self::DeepL(error) => write!(f, "{error}"),
            Self::OpenAICompatible(error) => write!(f, "{error}"),
            Self::MissingTextTranslation => {
                write!(f, "Configure a text translation service in Settings.")
            }
            Self::UnsupportedSource => write!(f, "translation_source_unsupported"),
            Self::RequestTimedOut => write!(f, "The translation service took too long to respond."),
            Self::RequestFailed {
                status_code,
                message,
            } => {
                if message.is_empty() {
                    write!(f, "The translation request failed with HTTP {status_code}.")
                } else {
                    write!(f, "{message}")
                }
            }
        }
    }
}

impl std::error::Error for TextTranslationError {}

impl TextTranslationError {
    pub fn retry_class(&self) -> mimi_core::translation_policy::RetryClass {
        use mimi_core::translation_policy::{classify_http, RetryClass};
        match self {
            Self::RequestTimedOut => RetryClass::Temporary,
            Self::Apple("apple_translation_busy" | "apple_translation_timeout") => {
                RetryClass::Temporary
            }
            Self::RequestFailed { status_code, .. } => classify_http(*status_code),
            Self::DeepL(error) if error.retryable() => match error {
                super::deepl::DeepLError::Rejected(code) => classify_http(*code),
                _ => RetryClass::Temporary,
            },
            Self::DeepLX(error) if error.retryable() => match error {
                super::deeplx::DeepLXError::Rejected(code) => classify_http(*code),
                _ => RetryClass::Temporary,
            },
            Self::OpenAICompatible(error) if error.retryable() => match error {
                super::openai_compatible::OpenAICompatibleError::Rejected(code) => {
                    classify_http(*code)
                }
                _ => RetryClass::Temporary,
            },
            _ => RetryClass::Permanent,
        }
    }

    /// Shared bounded backoff for retryable failures.
    pub fn retry_delay(&self, attempt: usize) -> Option<Duration> {
        mimi_core::translation_policy::retry_delay_ms(self.retry_class(), attempt)
            .map(Duration::from_millis)
    }

    pub fn recovery_reason(
        &self,
    ) -> Option<crate::core::diagnostics::latency::TranslationRecoveryReason> {
        use crate::core::diagnostics::latency::TranslationRecoveryReason;
        use mimi_core::translation_policy::RetryClass;
        match self.retry_class() {
            RetryClass::Permanent => None,
            RetryClass::Temporary => Some(TranslationRecoveryReason::TemporarilyUnavailable),
            RetryClass::RateLimited => Some(TranslationRecoveryReason::RateLimited),
        }
    }

    pub fn is_authentication_failure(&self) -> bool {
        match self {
            Self::DeepLX(error) => error.authentication_failure(),
            Self::DeepL(error) => error.authentication_failure(),
            Self::OpenAICompatible(error) => error.authentication_failure(),
            Self::RequestFailed { status_code, .. } => *status_code == 401 || *status_code == 403,
            Self::Apple(_)
            | Self::MissingTextTranslation
            | Self::UnsupportedSource
            | Self::RequestTimedOut => false,
        }
    }

    /// Content-free diagnostic label (never includes the server message).
    pub fn diagnostic_label(&self) -> String {
        match self {
            Self::Apple(label) => (*label).into(),
            Self::DeepLX(error) => error.diagnostic_label(),
            Self::DeepL(error) => error.diagnostic_label(),
            Self::OpenAICompatible(error) => error.diagnostic_label(),
            Self::MissingTextTranslation => {
                "TranslationClientError.missingTextTranslation".to_string()
            }
            Self::UnsupportedSource => "TranslationClientError.unsupportedSource".to_string(),
            Self::RequestTimedOut => "TranslationClientError.requestTimedOut".to_string(),
            Self::RequestFailed { status_code, .. } => {
                format!("TranslationClientError.requestFailed(status={status_code})")
            }
        }
    }
}
