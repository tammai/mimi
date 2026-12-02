//! Provider identity, route modes, and text translation selection.
//!
//! Profiles contain display metadata only. Credentials deliberately live in
//! a private local file and must never be serialized with a profile.

mod capabilities;
mod profile;
#[cfg(test)]
mod tests;

pub use capabilities::{
    realtime_asr_capabilities, xai_asr_capabilities, ProviderCapabilities, ProviderPreferences,
};
pub use profile::{
    CustomSpeechLanguagesPatch, ProfileLanguagePreset, ProfileLanguagePresetPatch, ServiceProfile,
    ServiceProfileError, TextTranslationName,
};

use serde::{Deserialize, Serialize};
use std::fmt;

pub const DEFAULT_PROFILE_ID: &str = "openai-default";
pub const DEFAULT_XAI_TEXT_MODEL: &str = "grok-4.3";
pub const XAI_TEXT_ENDPOINT: &str = "https://api.x.ai/v1/chat/completions";

pub fn default_xai_text_model() -> String {
    DEFAULT_XAI_TEXT_MODEL.to_owned()
}

/// Missing metadata preserves the existing integrated translation route.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeechTranslationMode {
    #[default]
    #[serde(rename = "simultaneous")]
    Simultaneous,
    #[serde(rename = "asrMt")]
    AsrMt,
}

/// Missing metadata preserves the historical turn-based Voice route.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XAISpeechMode {
    #[default]
    #[serde(rename = "voice")]
    Voice,
    #[serde(rename = "asrMt")]
    AsrMt,
}

/// A stable identifier used in settings JSON and provider-scoped credential
/// account names. The serde values are part of the frontend contract.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    #[default]
    #[serde(rename = "openAIRealtime")]
    OpenAIRealtime,
    #[serde(rename = "googleGeminiLive")]
    GoogleGeminiLive,
    #[serde(rename = "azureOpenAIRealtime")]
    AzureOpenAIRealtime,
    #[serde(rename = "xAIRealtime")]
    XAIRealtime,
    #[serde(rename = "customOpenAIASR")]
    CustomOpenAIASR,
    #[serde(rename = "appleSpeech")]
    AppleSpeech,
}

impl ProviderKind {
    pub const fn wire_value(self) -> &'static str {
        match self {
            Self::OpenAIRealtime => "openAIRealtime",
            Self::GoogleGeminiLive => "googleGeminiLive",
            Self::AzureOpenAIRealtime => "azureOpenAIRealtime",
            Self::XAIRealtime => "xAIRealtime",
            Self::CustomOpenAIASR => "customOpenAIASR",
            Self::AppleSpeech => "appleSpeech",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::OpenAIRealtime => "OpenAI Realtime",
            Self::GoogleGeminiLive => "Google Gemini",
            Self::AzureOpenAIRealtime => "Azure OpenAI",
            Self::XAIRealtime => "xAI Grok",
            Self::CustomOpenAIASR => "Custom OpenAI ASR",
            Self::AppleSpeech => "Apple Speech",
        }
    }

    pub const fn supports_speech_translation_mode(self) -> bool {
        matches!(
            self,
            Self::OpenAIRealtime | Self::GoogleGeminiLive | Self::AzureOpenAIRealtime
        )
    }

    /// Speech-to-speech routes stream the spoken translation (the audio Live
    /// Dub plays); recognition-plus-text routes return text only. Mirrors the
    /// client dispatch in `TranslationClient::new`.
    pub fn returns_translated_speech(
        self,
        speech_translation_mode: SpeechTranslationMode,
        xai_speech_mode: XAISpeechMode,
    ) -> bool {
        match self {
            Self::OpenAIRealtime | Self::GoogleGeminiLive | Self::AzureOpenAIRealtime => {
                speech_translation_mode != SpeechTranslationMode::AsrMt
            }
            Self::XAIRealtime => xai_speech_mode != XAISpeechMode::AsrMt,
            Self::CustomOpenAIASR | Self::AppleSpeech => false,
        }
    }

    pub const fn is_custom_speech(self) -> bool {
        matches!(self, Self::CustomOpenAIASR)
    }

    pub const fn is_standalone_asr(self) -> bool {
        self.is_custom_speech() || matches!(self, Self::AppleSpeech)
    }

    pub const fn supports_text_translation(self) -> bool {
        self.is_standalone_asr()
    }

    pub const fn uses_api_key_only(self) -> bool {
        matches!(
            self,
            Self::OpenAIRealtime | Self::GoogleGeminiLive | Self::XAIRealtime
        )
    }
}

impl fmt::Display for ProviderKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.display_name())
    }
}

/// Independent text translation for supported speech-recognition chains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TextTranslation {
    #[serde(rename = "followService")]
    FollowService,
    #[serde(rename = "xAI")]
    XAI,
    #[serde(rename = "deepL")]
    DeepL,
    #[serde(rename = "deepLX")]
    DeepLX,
    #[serde(rename = "openAICompatible")]
    OpenAICompatible,
    #[serde(rename = "chatMock")]
    ChatMock,
    #[serde(rename = "apple")]
    Apple,
}

impl TextTranslation {
    pub const fn uses_chat_completions(self) -> bool {
        matches!(self, Self::OpenAICompatible | Self::ChatMock | Self::XAI)
    }
}
