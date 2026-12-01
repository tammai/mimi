//! Provider- and mode-dispatching translation client facade.

use crate::clients::pipeline::high_quality_client::HighQualityTranslationClient;
use crate::clients::realtime::azure_openai_realtime_client::{
    AzureOpenAIRealtimeClient, AzureOpenAIRealtimeClientError,
};
use crate::clients::realtime::gemini_live_client::{GeminiLiveClient, GeminiLiveClientError};
use crate::clients::realtime::openai_realtime_client::{
    OpenAIRealtimeClient, OpenAIRealtimeClientError,
};
use crate::clients::realtime::xai_realtime_client::{XAIRealtimeClient, XAIRealtimeClientError};
use crate::clients::transport::provider_events::ProviderEventSender;
use crate::clients::transport::provider_network::{ProviderNetwork, ProviderNetworkError};
use crate::core::diagnostics::latency::TranslationLatency;
use crate::core::protocols::translation::text_translation_error::TextTranslationError;
use crate::core::services::configuration::LiveTranslationConfiguration;
use crate::core::services::credentials::{
    ProviderCredentials, ProviderCredentialsError, TextTranslationCredentials,
};
use crate::core::services::provider::ProviderKind;
use crate::core::subtitles::preview_pacing::MTRequestBudget;
use std::time::Duration;

#[derive(Clone)]
pub enum TranslationClient {
    HighQuality(HighQualityTranslationClient),
    OpenAIRealtime(OpenAIRealtimeClient),
    GeminiLive(GeminiLiveClient),
    AzureOpenAIRealtime(AzureOpenAIRealtimeClient),
    XaiRealtime(XAIRealtimeClient),
}

impl TranslationClient {
    /// Render the same preview policy selected by the actual runtime factory.
    pub fn uses_atomic_preview(&self) -> bool {
        matches!(self, Self::HighQuality(_))
    }

    pub(crate) fn network_endpoints(
        &self,
    ) -> Result<(Option<url::Url>, Option<url::Url>), TranslationClientError> {
        let speech = match self {
            Self::HighQuality(client) => return Ok(client.network_endpoints()),
            Self::OpenAIRealtime(client) => client.network_endpoint(),
            Self::GeminiLive(client) => client.network_endpoint(),
            Self::AzureOpenAIRealtime(client) => client.network_endpoint(),
            Self::XaiRealtime(client) => client.network_endpoint(),
        };
        Ok((Some(speech), None))
    }
    /// Platform adapters supply already-resolved immutable routes and trust
    /// roots; provider selection and pipeline policy still use this one facade.
    pub fn new_with_stage_networks(
        configuration: &LiveTranslationConfiguration,
        events: ProviderEventSender,
        speech: ProviderNetwork,
        text: ProviderNetwork,
    ) -> Result<Self, TranslationClientError> {
        let mut client = Self::new_without_network(configuration, events)?;
        if let Self::HighQuality(pipeline) = &mut client {
            pipeline.set_stage_networks(speech, text)?;
        } else {
            client.set_network(speech)?;
        }
        Ok(client)
    }

    /// Only the recognition pipeline gates idle PCM; other transports are unchanged.
    pub fn set_audio_pending_gate(&self, gate: crate::core::audio::pending_pcm::PendingPcmGate) {
        if let Self::HighQuality(client) = self {
            client.set_audio_pending_gate(gate);
        }
    }

    pub fn new(
        configuration: &LiveTranslationConfiguration,
        events: ProviderEventSender,
    ) -> Result<Self, TranslationClientError> {
        let direct = crate::core::services::network_proxy::ProxyConfig {
            mode: crate::core::services::network_proxy::ProxyMode::Direct,
            url: None,
        };
        let network =
            ProviderNetwork::resolve(if configuration.provider == ProviderKind::AppleSpeech {
                &direct
            } else {
                &configuration.network_proxy
            })?;
        let mut client = Self::new_without_network(configuration, events)?;
        if let Self::HighQuality(pipeline) = &mut client {
            let text = ProviderNetwork::resolve(
                if matches!(
                    configuration.text_credentials,
                    Some(TextTranslationCredentials::Apple)
                ) || (configuration.provider == ProviderKind::AppleSpeech
                    && !configuration.target_language.translates_audio())
                {
                    &direct
                } else {
                    &configuration.text_network_proxy
                },
            )?;
            pipeline.set_stage_networks(network, text)?;
        } else {
            client.set_network(network)?;
        }
        Ok(client)
    }

    fn set_network(&mut self, network: ProviderNetwork) -> Result<(), ProviderNetworkError> {
        match self {
            Self::HighQuality(client) => client.set_stage_networks(network.clone(), network),
            Self::OpenAIRealtime(client) => client.set_network(network),
            Self::GeminiLive(client) => client.set_network(network),
            Self::AzureOpenAIRealtime(client) => client.set_network(network),
            Self::XaiRealtime(client) => client.set_network(network),
        }
    }

    pub(crate) fn new_without_network(
        configuration: &LiveTranslationConfiguration,
        events: ProviderEventSender,
    ) -> Result<Self, TranslationClientError> {
        let credentials = configuration.credentials.validated_for_speech_mode(
            configuration.provider,
            configuration.speech_translation_mode,
        )?;
        if configuration.uses_realtime_asr() {
            return HighQualityTranslationClient::new_custom(configuration, events)
                .map(Self::HighQuality)
                .map_err(TranslationClientError::MT);
        }
        match configuration.provider {
            ProviderKind::CustomOpenAIASR | ProviderKind::AppleSpeech => {
                HighQualityTranslationClient::new_custom(configuration, events)
                    .map(Self::HighQuality)
                    .map_err(TranslationClientError::MT)
            }
            ProviderKind::OpenAIRealtime => OpenAIRealtimeClient::new(
                direct_api_key(&credentials)?,
                configuration.target_language,
                events,
            )
            .map(Self::OpenAIRealtime)
            .map_err(TranslationClientError::OpenAI),
            ProviderKind::GoogleGeminiLive => GeminiLiveClient::new(
                direct_api_key(&credentials)?,
                configuration.target_language,
                events,
            )
            .map(Self::GeminiLive)
            .map_err(TranslationClientError::Gemini),
            ProviderKind::AzureOpenAIRealtime => {
                let (endpoint, deployment, transcription_deployment, api_key) = credentials
                    .azure_openai()
                    .ok_or(ProviderCredentialsError::ProviderMismatch)?;
                AzureOpenAIRealtimeClient::new(
                    endpoint,
                    deployment,
                    transcription_deployment,
                    api_key,
                    configuration.target_language,
                    events,
                )
                .map(Self::AzureOpenAIRealtime)
                .map_err(TranslationClientError::AzureOpenAI)
            }
            ProviderKind::XAIRealtime => {
                if configuration.uses_xai_asr() {
                    return HighQualityTranslationClient::new_xai(configuration, events)
                        .map(Self::HighQuality)
                        .map_err(TranslationClientError::MT);
                }
                XAIRealtimeClient::new(
                    direct_api_key(&credentials)?,
                    configuration.target_language,
                    events,
                )
                .map(|client| {
                    Self::XaiRealtime(client.with_source_language(configuration.source_language))
                })
                .map_err(TranslationClientError::Xai)
            }
        }
    }

    pub async fn connect(&self) -> Result<(), ConnectError> {
        match self {
            Self::HighQuality(client) => client.connect().await.map_err(ConnectError::MT),
            Self::OpenAIRealtime(client) => client.connect().await.map_err(ConnectError::OpenAI),
            Self::GeminiLive(client) => client.connect().await.map_err(ConnectError::Gemini),
            Self::AzureOpenAIRealtime(client) => {
                client.connect().await.map_err(ConnectError::AzureOpenAI)
            }
            Self::XaiRealtime(client) => client.connect().await.map_err(ConnectError::Xai),
        }
    }

    /// Content clearing preserves the provider connection and audio route.
    pub async fn clear_content(&self) -> u64 {
        match self {
            Self::HighQuality(client) => client.clear_content().await,
            Self::OpenAIRealtime(client) => client.clear_content().await,
            Self::GeminiLive(client) => client.clear_content().await,
            Self::AzureOpenAIRealtime(client) => client.clear_content().await,
            Self::XaiRealtime(client) => client.clear_content().await,
        }
    }

    pub fn content_revision(&self) -> u64 {
        match self {
            Self::HighQuality(client) => client.content_revision(),
            Self::OpenAIRealtime(client) => client.content_revision(),
            Self::GeminiLive(client) => client.content_revision(),
            Self::AzureOpenAIRealtime(client) => client.content_revision(),
            Self::XaiRealtime(client) => client.content_revision(),
        }
    }

    pub async fn send_audio(&self, pcm_data: &[u8]) -> Result<(), ConnectError> {
        match self {
            Self::HighQuality(client) => {
                client.send_audio(pcm_data).await.map_err(ConnectError::MT)
            }
            Self::OpenAIRealtime(client) => client
                .send_audio(pcm_data)
                .await
                .map_err(ConnectError::OpenAI),
            Self::GeminiLive(client) => client
                .send_audio(pcm_data)
                .await
                .map_err(ConnectError::Gemini),
            Self::AzureOpenAIRealtime(client) => client
                .send_audio(pcm_data)
                .await
                .map_err(ConnectError::AzureOpenAI),
            Self::XaiRealtime(client) => {
                client.send_audio(pcm_data).await.map_err(ConnectError::Xai)
            }
        }
    }

    pub async fn ping(&self, timeout: Duration) -> Result<(), ConnectError> {
        match self {
            Self::HighQuality(client) => client.ping(timeout).await.map_err(ConnectError::MT),
            Self::OpenAIRealtime(client) => {
                client.ping(timeout).await.map_err(ConnectError::OpenAI)
            }
            Self::GeminiLive(client) => client.ping(timeout).await.map_err(ConnectError::Gemini),
            Self::AzureOpenAIRealtime(client) => client
                .ping(timeout)
                .await
                .map_err(ConnectError::AzureOpenAI),
            Self::XaiRealtime(client) => client.ping(timeout).await.map_err(ConnectError::Xai),
        }
    }

    /// Providers with an unambiguous measured boundary expose it here; an
    /// unavailable measurement must stay absent rather than guess a duration.
    pub fn translation_latency(&self) -> Option<TranslationLatency> {
        match self {
            Self::HighQuality(client) => client.translation_latency(),
            _ => None,
        }
    }

    /// Bound the complete provider finish operation without preempting its
    /// protocol-specific acknowledgement deadline.
    pub fn finish_timeout(&self) -> Duration {
        Duration::from_millis(match self {
            Self::OpenAIRealtime(_) => {
                mimi_core::translation_policy::OPENAI_PROVIDER_FINISH_TIMEOUT_MS
            }
            _ => mimi_core::translation_policy::PROVIDER_FINISH_TIMEOUT_MS,
        })
    }

    pub async fn finish(&self) {
        let realtime =
            Duration::from_millis(mimi_core::translation_policy::REALTIME_FINISH_TIMEOUT_MS);
        match self {
            Self::HighQuality(client) => client.finish().await,
            Self::OpenAIRealtime(client) => {
                client
                    .finish(Duration::from_millis(
                        mimi_core::translation_policy::OPENAI_FINISH_TIMEOUT_MS,
                    ))
                    .await
            }
            Self::GeminiLive(client) => {
                client
                    .finish(Duration::from_millis(
                        mimi_core::translation_policy::GEMINI_FINISH_TIMEOUT_MS,
                    ))
                    .await
            }
            Self::AzureOpenAIRealtime(client) => client.finish(realtime).await,
            Self::XaiRealtime(client) => client.finish(realtime).await,
        }
    }

    pub async fn suspend_mt_request_budget(&self) -> Option<MTRequestBudget> {
        match self {
            Self::HighQuality(client) => Some(client.suspend_request_budget().await),
            _ => None,
        }
    }

    pub async fn restore_mt_request_budget(&self, budget: Option<MTRequestBudget>) {
        if let (Self::HighQuality(client), Some(budget)) = (self, budget) {
            client.restore_request_budget(budget).await;
        }
    }

    pub async fn disconnect(&self) {
        match self {
            Self::HighQuality(client) => client.disconnect().await,
            Self::OpenAIRealtime(client) => client.disconnect().await,
            Self::GeminiLive(client) => client.disconnect().await,
            Self::AzureOpenAIRealtime(client) => client.disconnect().await,
            Self::XaiRealtime(client) => client.disconnect().await,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("{0}")]
    MT(#[from] TextTranslationError),
    #[error("{0}")]
    OpenAI(#[from] OpenAIRealtimeClientError),
    #[error("{0}")]
    Gemini(#[from] GeminiLiveClientError),
    #[error("{0}")]
    AzureOpenAI(#[from] AzureOpenAIRealtimeClientError),
    #[error("{0}")]
    Xai(#[from] XAIRealtimeClientError),
}

impl ConnectError {
    /// Setup/send/health errors keep their finite recognition classification
    /// instead of becoming generic transport failures. No arbitrary provider
    /// message is returned here.
    pub fn recognition_failure_label(&self) -> Option<&'static str> {
        match self {
            Self::OpenAI(error) => return error.recognition_failure_label(),
            Self::Gemini(GeminiLiveClientError::AuthenticationFailed)
            | Self::Xai(XAIRealtimeClientError::AuthenticationFailed) => {
                return Some("credential_authentication_failed");
            }
            Self::Xai(XAIRealtimeClientError::SessionSetupRejected) => {
                return Some("xai_realtime_provider_error");
            }
            Self::Gemini(GeminiLiveClientError::SessionSetupRejected) => {
                return Some("gemini_live_provider_error");
            }
            Self::Gemini(GeminiLiveClientError::ServiceUnavailable) => {
                return Some("gemini_live_service_unavailable");
            }
            _ => {}
        }
        let Self::MT(TextTranslationError::RequestFailed { message, .. }) = self else {
            return None;
        };
        Some(match message.as_str() {
            "apple_speech_runtime_service_unavailable" => {
                "apple_speech_runtime_service_unavailable"
            }
            "apple_speech_runtime_timeout" => "apple_speech_runtime_timeout",
            "apple_speech_stream_closed" => "apple_speech_stream_closed",
            "apple_speech_result_backlog" => "apple_speech_result_backlog",
            "apple_speech_recognition_failed" => "apple_speech_recognition_failed",
            "apple_speech_invalid_result" => "apple_speech_invalid_result",
            "apple_speech_audio_failed" => "apple_speech_audio_failed",
            "apple_speech_not_connected" => "apple_speech_not_connected",
            "apple_speech_unavailable" => "apple_speech_unavailable",
            "apple_speech_assets_missing" => "apple_speech_assets_missing",
            "apple_speech_preparing" => "apple_speech_preparing",
            "apple_speech_language_unsupported" => "apple_speech_language_unsupported",
            "apple_speech_reservation_limit" => "apple_speech_reservation_limit",
            "apple_speech_resources_unavailable" => "apple_speech_resources_unavailable",
            "apple_speech_status_failed" => "apple_speech_status_failed",
            _ => return None,
        })
    }

    /// Fixed adapter code derived from typed provider errors. No endpoint,
    /// recognized content or arbitrary vendor message crosses this boundary.
    pub fn safe_code(&self) -> &'static str {
        use crate::clients::transport::connection_diagnostics::{
            connection_reason, ConnectionCheckReason as Reason,
        };
        if matches!(self, Self::OpenAI(_) | Self::Gemini(_) | Self::Xai(_)) {
            if let Some(code) = self.recognition_failure_label() {
                return crate::core::lifecycle::recovery::normalize_provider_error_code(code);
            }
        }
        if let Self::MT(error) = self {
            // The independent recognizer bridge uses status 0 for permanent
            // protocol/setup failures; do not retry them as network failures.
            if matches!(
                error,
                TextTranslationError::RequestFailed { status_code: 0, message }
                    if matches!(message.as_str(),
                        "gemini_transcribe_protocol_invalid"
                            | "gemini_transcribe_session_rejected"
                            | "xai_stt_protocol_invalid"
                            | "xai_stt_session_rejected"
                            | "custom_speech_protocol_invalid"
                            | "custom_speech_session_rejected")
            ) {
                return "provider_error";
            }
            if error.is_authentication_failure() {
                return "credential_authentication_failed";
            }
            if matches!(
                error,
                TextTranslationError::RequestFailed {
                    status_code: 400,
                    ..
                } | TextTranslationError::MissingTextTranslation
                    | TextTranslationError::UnsupportedSource
            ) {
                return "invalid_configuration";
            }
        }
        let label = self.to_string();
        if crate::core::lifecycle::recovery::provider_error_requires_user_action(&label) {
            return if label == "credential_authentication_failed"
                || label == "custom_speech_authentication_failed"
            {
                "credential_authentication_failed"
            } else {
                "invalid_configuration"
            };
        }
        match connection_reason(self) {
            Reason::AuthenticationRejected => "credential_authentication_failed",
            Reason::CredentialsMissing
            | Reason::TextTranslationNotConfigured
            | Reason::InvalidConfiguration
            | Reason::UnsupportedLanguage
            | Reason::QuotaExhausted
            | Reason::AppleSpeechAssetsMissing
            | Reason::AppleSpeechUnavailable
            | Reason::AppleSpeechLanguageUnsupported
            | Reason::AppleTranslationAssetsMissing
            | Reason::AppleTranslationUnavailable
            | Reason::AppleTranslationLanguageUnsupported => "invalid_configuration",
            _ => "transport_error",
        }
    }

    /// Content-free provider label for diagnostics. The wrapped error remains
    /// available for user-facing status, but is never written verbatim to
    /// pipeline logs.
    pub fn diagnostic_label(&self) -> &'static str {
        match self {
            Self::MT(_) => "provider.recognition_text_pipeline",
            Self::OpenAI(_) => "provider.openai_realtime",
            Self::Gemini(_) => "provider.google_gemini_live",
            Self::AzureOpenAI(_) => "provider.azure_openai_realtime",
            Self::Xai(_) => "provider.xai_realtime",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TranslationClientError {
    #[error("{0}")]
    Network(#[from] ProviderNetworkError),
    #[error("{0}")]
    MT(#[from] TextTranslationError),
    #[error("{0}")]
    OpenAI(#[from] OpenAIRealtimeClientError),
    #[error("{0}")]
    Gemini(#[from] GeminiLiveClientError),
    #[error("{0}")]
    AzureOpenAI(#[from] AzureOpenAIRealtimeClientError),
    #[error("{0}")]
    Xai(#[from] XAIRealtimeClientError),
    #[error("{0}")]
    Credentials(#[from] ProviderCredentialsError),
}

impl TranslationClientError {
    pub fn diagnostic_label(&self) -> &'static str {
        match self {
            Self::Network(_) => "configuration.network_proxy",
            Self::MT(_) => "configuration.recognition_text_pipeline",
            Self::OpenAI(_) => "configuration.openai_realtime",
            Self::Gemini(_) => "configuration.google_gemini_live",
            Self::AzureOpenAI(_) => "configuration.azure_openai_realtime",
            Self::Xai(_) => "configuration.xai_realtime",
            Self::Credentials(_) => "configuration.provider_credentials",
        }
    }
}

fn direct_api_key(credentials: &ProviderCredentials) -> Result<&str, ProviderCredentialsError> {
    credentials
        .direct_api_key()
        .ok_or(ProviderCredentialsError::ProviderMismatch)
}

#[cfg(test)]
mod tests;
