//! Recognition-only clients shared by the bounded text-translation pipeline.

use super::apple_speech_client::AppleSpeechClient;
use super::custom_speech_client::{CustomSpeechClient, CustomSpeechClientError};
use super::gemini_transcribe_client::{GeminiTranscribeClient, GeminiTranscribeClientError};
use super::xai_stt_client::{XaiSttClient, XaiSttClientError};
use crate::clients::transport::provider_events::ProviderEventSender;
use crate::clients::transport::provider_network::{ProviderNetwork, ProviderNetworkError};
use crate::core::audio::pending_pcm::PendingPcmGate;
use crate::core::models::SourceLanguage;
use crate::core::services::provider::ProviderKind;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RecognitionClientError {
    #[error("{0}")]
    Apple(String),
    #[error("{0}")]
    Custom(#[from] CustomSpeechClientError),
    #[error("{0}")]
    Xai(#[from] XaiSttClientError),
    #[error("{0}")]
    Gemini(#[from] GeminiTranscribeClientError),
}

impl RecognitionClientError {
    pub fn is_authentication_failure(&self) -> bool {
        matches!(
            self,
            Self::Custom(CustomSpeechClientError::AuthenticationFailed)
        ) || matches!(
            self,
            Self::Xai(XaiSttClientError::AuthenticationFailed)
                | Self::Gemini(GeminiTranscribeClientError::AuthenticationFailed)
        )
    }

    pub fn is_timeout(&self) -> bool {
        if matches!(self, Self::Apple(label) if label == "apple_speech_setup_timeout") {
            return true;
        }
        matches!(
            self,
            Self::Gemini(
                GeminiTranscribeClientError::SetupTimeout
                    | GeminiTranscribeClientError::HealthTimeout
            ) | Self::Xai(XaiSttClientError::SetupTimeout | XaiSttClientError::HealthTimeout)
                | Self::Custom(
                    CustomSpeechClientError::SetupTimeout | CustomSpeechClientError::HealthTimeout
                )
        )
    }

    pub fn is_invalid_configuration(&self) -> bool {
        if matches!(self, Self::Apple(label) if matches!(label.as_str(), "apple_speech_unavailable" | "apple_speech_language_unsupported" | "apple_speech_assets_missing" | "apple_speech_status_failed"))
        {
            return true;
        }
        matches!(
            self,
            Self::Gemini(GeminiTranscribeClientError::UnsupportedLanguage)
                | Self::Xai(XaiSttClientError::UnsupportedLanguage)
                | Self::Custom(
                    CustomSpeechClientError::InvalidEndpoint
                        | CustomSpeechClientError::InvalidModel
                )
        )
    }

    pub fn is_missing_credentials(&self) -> bool {
        matches!(
            self,
            Self::Gemini(GeminiTranscribeClientError::MissingAPIKey)
                | Self::Xai(XaiSttClientError::MissingAPIKey)
                | Self::Custom(CustomSpeechClientError::MissingAPIKey)
        )
    }

    pub fn is_unreachable(&self) -> bool {
        matches!(
            self,
            Self::Gemini(
                GeminiTranscribeClientError::Unreachable
                    | GeminiTranscribeClientError::NotConnected
            ) | Self::Xai(XaiSttClientError::Unreachable | XaiSttClientError::NotConnected)
                | Self::Custom(
                    CustomSpeechClientError::Unreachable | CustomSpeechClientError::NotConnected
                )
        )
    }
}

#[derive(Clone)]
pub enum RecognitionClient {
    Apple(AppleSpeechClient),
    OpenAI(CustomSpeechClient),
    Xai(XaiSttClient),
    Gemini(GeminiTranscribeClient),
}

impl RecognitionClient {
    pub(crate) fn network_endpoint(&self) -> Option<url::Url> {
        match self {
            Self::Apple(_) => None,
            Self::OpenAI(client) => Some(client.network_endpoint()),
            Self::Xai(client) => Some(client.network_endpoint()),
            Self::Gemini(client) => Some(client.network_endpoint()),
        }
    }

    pub fn standalone(
        configuration: &crate::core::services::configuration::LiveTranslationConfiguration,
    ) -> Result<Self, RecognitionClientError> {
        if configuration.uses_realtime_asr() {
            let key = configuration
                .credentials
                .direct_api_key()
                .ok_or(CustomSpeechClientError::MissingAPIKey)?;
            return match configuration.provider {
                ProviderKind::OpenAIRealtime => Ok(Self::OpenAI(CustomSpeechClient::openai(
                    key,
                    configuration.source_language,
                )?)),
                ProviderKind::GoogleGeminiLive => Ok(Self::Gemini(GeminiTranscribeClient::new(
                    key,
                    configuration.source_language,
                )?)),
                ProviderKind::AzureOpenAIRealtime => {
                    let (endpoint, _, deployment, key) =
                        configuration
                            .credentials
                            .azure_openai()
                            .ok_or(CustomSpeechClientError::InvalidEndpoint)?;
                    Ok(Self::OpenAI(CustomSpeechClient::azure(
                        endpoint,
                        deployment,
                        key,
                        configuration.source_language,
                    )?))
                }
                _ => Err(CustomSpeechClientError::InvalidEndpoint.into()),
            };
        }
        if configuration.uses_xai_asr() {
            return Self::xai(
                configuration
                    .credentials
                    .direct_api_key()
                    .ok_or(CustomSpeechClientError::MissingAPIKey)?,
                configuration.source_language,
            );
        }
        match (&configuration.provider, &configuration.credentials) {
            (
                ProviderKind::AppleSpeech,
                crate::core::services::credentials::ProviderCredentials::AppleSpeech,
            ) => Ok(Self::Apple(AppleSpeechClient::new(
                configuration.source_language,
            ))),
            (
                ProviderKind::CustomOpenAIASR,
                crate::core::services::credentials::ProviderCredentials::CustomSpeech {
                    endpoint,
                    model,
                    api_key,
                },
            ) => Ok(Self::OpenAI(CustomSpeechClient::new(
                endpoint,
                model,
                api_key,
                configuration.source_language,
            )?)),
            _ => Err(CustomSpeechClientError::InvalidEndpoint.into()),
        }
    }

    pub fn xai(api_key: &str, source: SourceLanguage) -> Result<Self, RecognitionClientError> {
        Ok(Self::Xai(XaiSttClient::new(api_key, source)?))
    }

    pub fn set_network(&mut self, network: ProviderNetwork) -> Result<(), ProviderNetworkError> {
        match self {
            Self::Apple(_) => Ok(()),
            Self::OpenAI(client) => client.set_network(network),
            Self::Xai(client) => client.set_network(network),
            Self::Gemini(client) => client.set_network(network),
        }
    }

    pub fn set_audio_pending_gate(&self, gate: PendingPcmGate) {
        match self {
            Self::Apple(_) => {}
            Self::OpenAI(client) => client.set_audio_pending_gate(gate),
            Self::Xai(client) => client.set_audio_pending_gate(gate),
            Self::Gemini(client) => client.set_audio_pending_gate(gate),
        }
    }

    pub async fn set_event_sender(&self, events: ProviderEventSender) {
        match self {
            Self::Apple(client) => client.set_event_sender(events),
            Self::OpenAI(client) => client.set_event_sender(events).await,
            Self::Xai(client) => client.set_event_sender(events).await,
            Self::Gemini(client) => client.set_event_sender(events).await,
        }
    }

    pub async fn connect(&self, task_id: &str) -> Result<(), RecognitionClientError> {
        match self {
            Self::Apple(client) => client.connect().await,
            Self::OpenAI(client) => client.connect(task_id).await.map_err(Into::into),
            Self::Xai(client) => client.connect(task_id).await.map_err(Into::into),
            Self::Gemini(client) => client.connect(task_id).await.map_err(Into::into),
        }
    }

    pub async fn connect_for_probe(&self, task_id: &str) -> Result<(), RecognitionClientError> {
        match self {
            Self::Apple(client) => client.connect().await,
            Self::OpenAI(client) => client.connect_for_probe(task_id).await.map_err(Into::into),
            Self::Xai(client) => client.connect_for_probe(task_id).await.map_err(Into::into),
            Self::Gemini(client) => client.connect_for_probe(task_id).await.map_err(Into::into),
        }
    }

    pub async fn send_audio(&self, pcm: &[u8]) -> Result<(), RecognitionClientError> {
        match self {
            Self::Apple(client) => client.send_audio(pcm).await,
            Self::OpenAI(client) => client.send_audio(pcm).await.map_err(Into::into),
            Self::Xai(client) => client.send_audio(pcm).await.map_err(Into::into),
            Self::Gemini(client) => client.send_audio(pcm).await.map_err(Into::into),
        }
    }

    pub async fn ping(&self, timeout: Duration) -> Result<(), RecognitionClientError> {
        match self {
            Self::Apple(client) => client.ping(),
            Self::OpenAI(client) => client.ping(timeout).await.map_err(Into::into),
            Self::Xai(client) => client.ping(timeout).await.map_err(Into::into),
            Self::Gemini(client) => client.ping(timeout).await.map_err(Into::into),
        }
    }

    pub async fn finish(&self, timeout: Duration) {
        match self {
            Self::Apple(client) => client.finish(timeout).await,
            Self::OpenAI(client) => client.finish(timeout).await,
            Self::Xai(client) => client.finish(timeout).await,
            Self::Gemini(client) => client.finish(timeout).await,
        }
    }

    pub async fn disconnect(&self) {
        match self {
            Self::Apple(client) => client.disconnect().await,
            Self::OpenAI(client) => client.disconnect().await,
            Self::Xai(client) => client.disconnect().await,
            Self::Gemini(client) => client.disconnect().await,
        }
    }

    pub async fn clear_content(&self) -> u64 {
        match self {
            Self::Apple(client) => client.clear_content(),
            Self::OpenAI(client) => client.clear_content().await,
            Self::Xai(client) => client.clear_content().await,
            Self::Gemini(client) => client.clear_content().await,
        }
    }

    pub fn content_revision(&self) -> u64 {
        match self {
            Self::Apple(client) => client.content_revision(),
            Self::OpenAI(client) => client.content_revision(),
            Self::Xai(client) => client.content_revision(),
            Self::Gemini(client) => client.content_revision(),
        }
    }
}
