//! Normalized server events shared by every recognition and translation
//! pipeline. Provider adapters decode their own wire formats into this type.

use crate::core::models::UtteranceRole;

/// Server events shared by every pipeline in the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealtimeServerEvent {
    /// Reliable, content-free source order; no recognized text is finalized.
    SubtitleSourceBoundary {
        utterance_id: String,
        source_order: u64,
    },
    SessionCreated,
    SessionUpdated,
    SourceDraft {
        text: String,
        language: Option<String>,
    },
    /// A real recognizer sentence identity, retained on its replaceable draft lane.
    /// Empty text can mark the recognizer's explicit start of a new sentence.
    SourceUtteranceDraft {
        utterance_id: u64,
        text: String,
        language: Option<String>,
    },
    SourceFinal {
        text: String,
        language: Option<String>,
    },
    /// A recognizer's real positive sentence ID, scoped to its task.
    SourceUtteranceFinal {
        utterance_id: u64,
        text: String,
        language: Option<String>,
    },
    TranslationStarted,
    /// Local, replaceable HTTP preview lifecycle. Never a final boundary.
    PreviewTranslationStarted {
        request_id: u64,
    },
    PreviewTranslationFinished {
        request_id: u64,
    },
    SubtitlePreviewPair {
        source_utterance_id: Option<u64>,
        source: String,
        language: Option<String>,
        translation: String,
    },
    /// Invalidates only an obsolete preview at a real source sentence boundary.
    SubtitlePreviewCleared,
    SubtitlePreviewWithdrawn {
        source_utterance_id: u64,
    },
    /// Locally generated MT backoff; the system-audio/ASR session stays alive.
    TranslationDeferred(crate::core::diagnostics::latency::TranslationRecovery),
    TranslationDraft(String),
    TranslationFinal(String),
    /// Text stamped with the provider utterance it belongs to. `utterance_id` is
    /// always the *source* item: a translation's response item is resolved
    /// through `previous_item_id` before it reaches this event, so both preview
    /// lines of one utterance share the same identity.
    UtteranceText {
        utterance_id: String,
        role: UtteranceRole,
        text: String,
        is_final: bool,
        language: Option<String>,
    },
    /// Reliable metadata only, published once before a sentence's drafts.
    UtteranceRegistered {
        utterance_id: String,
    },
    /// One complete replaceable provider result, preserving source ownership.
    SubtitleIdentifiedPreviewPair {
        utterance_id: String,
        source: String,
        translation: String,
        language: Option<String>,
    },
    SubtitleFinalPair {
        source: String,
        language: Option<String>,
        translation: String,
    },
    /// A complete provider pair that retains its actual source item identity.
    SubtitleIdentifiedFinalPair {
        utterance_id: String,
        source: String,
        language: Option<String>,
        translation: String,
    },
    /// Locally accepted HQ utterance identity, scoped to one connection.
    /// Reliable final delivery preserves repeated text even without drafts.
    SubtitleConfirmedPair {
        utterance_id: u64,
        source_utterance_id: Option<u64>,
        source: String,
        language: Option<String>,
        translation: String,
    },
    SessionFinished,
    Error {
        code: String,
        message: String,
    },
    Ignored {
        kind: String,
    },
}

impl RealtimeServerEvent {
    pub fn text_within_limit(&self) -> bool {
        use crate::core::models::subtitle_text_within_limit;
        match self {
            Self::SubtitleSourceBoundary { utterance_id, .. } => {
                subtitle_text_within_limit(utterance_id)
            }
            Self::SourceDraft { text, .. }
            | Self::SourceUtteranceDraft { text, .. }
            | Self::SourceFinal { text, .. }
            | Self::SourceUtteranceFinal { text, .. }
            | Self::UtteranceText { text, .. }
            | Self::TranslationDraft(text)
            | Self::TranslationFinal(text) => subtitle_text_within_limit(text),
            Self::SubtitlePreviewPair {
                source,
                translation,
                ..
            }
            | Self::SubtitleFinalPair {
                source,
                translation,
                ..
            }
            | Self::SubtitleConfirmedPair {
                source,
                translation,
                ..
            } => subtitle_text_within_limit(source) && subtitle_text_within_limit(translation),
            Self::SubtitleIdentifiedFinalPair {
                utterance_id,
                source,
                translation,
                ..
            }
            | Self::SubtitleIdentifiedPreviewPair {
                utterance_id,
                source,
                translation,
                ..
            } => {
                subtitle_text_within_limit(utterance_id)
                    && subtitle_text_within_limit(source)
                    && subtitle_text_within_limit(translation)
            }
            Self::UtteranceRegistered { utterance_id } => subtitle_text_within_limit(utterance_id),
            Self::Error { code, message } => {
                subtitle_text_within_limit(code) && subtitle_text_within_limit(message)
            }
            _ => true,
        }
    }

    pub fn text_limit_error() -> Self {
        Self::Error {
            code: "subtitle_text_too_large".into(),
            message: "The subtitle service returned too much text.".into(),
        }
    }
}
