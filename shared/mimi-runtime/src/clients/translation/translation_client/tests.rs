use super::*;
use crate::clients::transport::provider_events::provider_event_channel;
use crate::core::models::{SourceLanguage, TargetLanguage, TranslationMode};

#[test]
fn independent_recognition_setup_rejections_do_not_become_transport_retries() {
    use crate::core::lifecycle::recovery::provider_error_is_retryable;
    for label in [
        "gemini_transcribe_protocol_invalid",
        "gemini_transcribe_session_rejected",
        "xai_stt_protocol_invalid",
        "xai_stt_session_rejected",
        "custom_speech_protocol_invalid",
        "custom_speech_session_rejected",
    ] {
        let error = ConnectError::MT(TextTranslationError::RequestFailed {
            status_code: 0,
            message: label.into(),
        });
        assert_eq!(error.safe_code(), "provider_error", "{label}");
        assert!(!provider_error_is_retryable(error.safe_code()), "{label}");
        let untrusted = ConnectError::MT(TextTranslationError::RequestFailed {
            status_code: 0,
            message: format!("{label}: synthetic-private-detail"),
        });
        assert_eq!(untrusted.safe_code(), "transport_error");
    }
}

#[test]
fn independent_recognition_authentication_and_transport_categories_stay_stable() {
    use crate::core::lifecycle::recovery::provider_error_is_retryable;
    for provider in ["gemini_transcribe", "xai_stt", "custom_speech"] {
        for (status_code, suffix, code, retryable) in [
            (
                401,
                "authentication_failed",
                "credential_authentication_failed",
                false,
            ),
            (503, "unreachable", "transport_error", true),
            (408, "setup_timeout", "transport_error", true),
        ] {
            let message = format!("{provider}_{suffix}");
            let error = ConnectError::MT(TextTranslationError::RequestFailed {
                status_code,
                message: message.clone(),
            });
            assert_eq!(error.safe_code(), code, "{message}");
            assert_eq!(
                provider_error_is_retryable(error.safe_code()),
                retryable,
                "{message}"
            );
        }
    }
}

#[test]
fn built_in_setup_rejections_do_not_become_transport_retries() {
    use crate::core::lifecycle::recovery::provider_error_is_retryable;
    for (error, label, code) in [
        (
            ConnectError::OpenAI(OpenAIRealtimeClientError::SessionSetupRejected),
            "openai_realtime_provider_error",
            "provider_error",
        ),
        (
            ConnectError::Xai(XAIRealtimeClientError::SessionSetupRejected),
            "xai_realtime_provider_error",
            "provider_error",
        ),
        (
            ConnectError::Gemini(GeminiLiveClientError::SessionSetupRejected),
            "gemini_live_provider_error",
            "provider_error",
        ),
        (
            ConnectError::OpenAI(OpenAIRealtimeClientError::AuthenticationFailed),
            "credential_authentication_failed",
            "credential_authentication_failed",
        ),
        (
            ConnectError::Xai(XAIRealtimeClientError::AuthenticationFailed),
            "credential_authentication_failed",
            "credential_authentication_failed",
        ),
        (
            ConnectError::Gemini(GeminiLiveClientError::AuthenticationFailed),
            "credential_authentication_failed",
            "credential_authentication_failed",
        ),
    ] {
        assert_eq!(error.recognition_failure_label(), Some(label));
        assert_eq!(error.safe_code(), code);
        assert!(!provider_error_is_retryable(code));
    }
    let temporary = ConnectError::Gemini(GeminiLiveClientError::ServiceUnavailable);
    assert_eq!(temporary.safe_code(), "gemini_live_service_unavailable");
    assert!(provider_error_is_retryable(temporary.safe_code()));
}

#[test]
fn apple_recognition_failure_labels_preserve_only_exact_safe_codes() {
    for label in [
        "apple_speech_runtime_service_unavailable",
        "apple_speech_runtime_timeout",
        "apple_speech_stream_closed",
        "apple_speech_result_backlog",
        "apple_speech_recognition_failed",
        "apple_speech_invalid_result",
        "apple_speech_audio_failed",
        "apple_speech_not_connected",
        "apple_speech_unavailable",
        "apple_speech_assets_missing",
        "apple_speech_preparing",
        "apple_speech_language_unsupported",
        "apple_speech_reservation_limit",
        "apple_speech_resources_unavailable",
        "apple_speech_status_failed",
    ] {
        let error = ConnectError::MT(TextTranslationError::RequestFailed {
            status_code: 0,
            message: label.into(),
        });
        assert_eq!(error.recognition_failure_label(), Some(label));
    }
    for message in [
        "apple_speech_private/context",
        "apple_speech_runtime_timeout: private/context",
        "vendor content",
        "transport_error",
    ] {
        let error = ConnectError::MT(TextTranslationError::RequestFailed {
            status_code: 0,
            message: message.into(),
        });
        assert_eq!(error.recognition_failure_label(), None);
    }
}

#[test]
fn apple_text_override_selects_bounded_pipeline_without_text_network_credentials() {
    for (provider, credentials) in [
        (
            ProviderKind::CustomOpenAIASR,
            ProviderCredentials::CustomSpeech {
                endpoint: "wss://speech.example/realtime".into(),
                model: "synthetic".into(),
                api_key: "synthetic-speech".into(),
            },
        ),
        (ProviderKind::AppleSpeech, ProviderCredentials::AppleSpeech),
    ] {
        for target in [TargetLanguage::Japanese, TargetLanguage::Original] {
            let configuration = LiveTranslationConfiguration::with_credentials(
                provider,
                credentials.clone(),
                SourceLanguage::English,
                target,
                TranslationMode::Turbo,
            )
            .with_text_credentials(TextTranslationCredentials::Apple);
            let (events, _receiver) = provider_event_channel();
            assert!(matches!(
                TranslationClient::new(&configuration, events).unwrap(),
                TranslationClient::HighQuality(_)
            ));
        }
    }
}

#[test]
fn invalid_proxy_is_rejected_before_provider_client_construction() {
    let configuration = LiveTranslationConfiguration::for_provider(
        ProviderKind::OpenAIRealtime,
        "synthetic-key",
        SourceLanguage::English,
        TargetLanguage::Japanese,
        TranslationMode::Turbo,
    )
    .with_network_proxy(crate::core::services::network_proxy::ProxyConfig {
        mode: crate::core::services::network_proxy::ProxyMode::Custom,
        url: Some("http://synthetic-user:synthetic-password@127.0.0.1:8888".into()),
    });
    let (events, _receiver) = provider_event_channel();
    let error = match TranslationClient::new(&configuration, events) {
        Err(error) => error,
        Ok(_) => panic!("authenticated proxy URLs must be rejected"),
    };
    assert_eq!(error.diagnostic_label(), "configuration.network_proxy");
    assert!(!error.to_string().contains("synthetic-password"));
}

#[test]
fn custom_recognition_factory_requires_an_independent_translation_route() {
    use crate::core::services::credentials::TextTranslationCredentials;
    {
        let mut configuration = LiveTranslationConfiguration::with_credentials(
            ProviderKind::CustomOpenAIASR,
            ProviderCredentials::CustomSpeech {
                endpoint: "wss://example.com/recognition".into(),
                model: "synthetic-recognition-model".into(),
                api_key: "synthetic-recognition-key".into(),
            },
            SourceLanguage::Automatic,
            TargetLanguage::Original,
            TranslationMode::Turbo,
        )
        .validated()
        .unwrap();
        let (events, _receiver) = provider_event_channel();
        assert!(matches!(
            TranslationClient::new(&configuration, events).unwrap(),
            TranslationClient::HighQuality(_)
        ));
        configuration.target_language = TargetLanguage::Japanese;
        let (events, _receiver) = provider_event_channel();
        assert!(matches!(
            TranslationClient::new(&configuration, events),
            Err(TranslationClientError::MT(
                TextTranslationError::MissingTextTranslation
            ))
        ));
        configuration.text_credentials = Some(TextTranslationCredentials::DeepLX {
            endpoint: "https://example.com/translate".into(),
            token: "synthetic-text-token".into(),
        });
        configuration = configuration.validated().unwrap();
        let (events, _receiver) = provider_event_channel();
        assert!(matches!(
            TranslationClient::new(&configuration, events).unwrap(),
            TranslationClient::HighQuality(_)
        ));
    }
}

#[test]
fn provider_factory_selects_openai_realtime() {
    let configuration = LiveTranslationConfiguration::for_provider(
        ProviderKind::OpenAIRealtime,
        "sk-test-not-real",
        SourceLanguage::Automatic,
        TargetLanguage::English,
        TranslationMode::Turbo,
    );
    let (events, _receiver) = provider_event_channel();
    assert!(matches!(
        TranslationClient::new(&configuration, events).unwrap(),
        TranslationClient::OpenAIRealtime(_)
    ));
}

#[test]
fn provider_factory_selects_google_and_xai_realtime_adapters() {
    for (provider, expected) in [
        (ProviderKind::GoogleGeminiLive, "gemini"),
        (ProviderKind::XAIRealtime, "xai"),
    ] {
        let configuration = LiveTranslationConfiguration::for_provider(
            provider,
            "sk-test-not-real",
            SourceLanguage::Automatic,
            TargetLanguage::English,
            TranslationMode::Turbo,
        );
        let (events, _receiver) = provider_event_channel();
        let client = TranslationClient::new(&configuration, events).unwrap();
        assert!(matches!(
            (expected, client),
            ("gemini", TranslationClient::GeminiLive(_))
                | ("xai", TranslationClient::XaiRealtime(_))
        ));
    }
}

#[test]
fn provider_factory_selects_azure_with_structured_credentials() {
    let configuration = LiveTranslationConfiguration::with_credentials(
        ProviderKind::AzureOpenAIRealtime,
        ProviderCredentials::AzureOpenAI {
            endpoint: "https://mimi.openai.azure.com".into(),
            deployment: "translate".into(),
            transcription_deployment: "transcribe".into(),
            api_key: "azure-test-not-real".into(),
        },
        SourceLanguage::Automatic,
        TargetLanguage::Japanese,
        TranslationMode::Turbo,
    );
    let (events, _receiver) = provider_event_channel();
    assert!(matches!(
        TranslationClient::new(&configuration, events).unwrap(),
        TranslationClient::AzureOpenAIRealtime(_)
    ));
}
