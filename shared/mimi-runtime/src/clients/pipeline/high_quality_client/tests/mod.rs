//! Synthetic pipeline fixtures and behavior regressions grouped by owner.

use super::*;
use crate::core::models::TranslationMode;
use crate::core::services::provider::ProviderKind;

mod final_translation;
mod language_routes;
mod lifecycle;
mod preview;
mod recognition;
mod request_budget;
mod routing;

fn custom_configuration(
    provider: ProviderKind,
    target: TargetLanguage,
) -> LiveTranslationConfiguration {
    LiveTranslationConfiguration::with_credentials(
        provider,
        ProviderCredentials::CustomSpeech {
            endpoint: "wss://example.com/recognition".into(),
            model: "synthetic-recognition-model".into(),
            api_key: "synthetic-recognition-key".into(),
        },
        SourceLanguage::Automatic,
        target,
        TranslationMode::Turbo,
    )
}

fn independent_route_configuration(
    provider: ProviderKind,
    target: TargetLanguage,
) -> LiveTranslationConfiguration {
    if provider.is_custom_speech() {
        custom_configuration(provider, target)
    } else {
        let configuration = LiveTranslationConfiguration::for_provider(
            provider,
            "synthetic-speech-key",
            SourceLanguage::English,
            target,
            TranslationMode::Turbo,
        );
        if provider == ProviderKind::XAIRealtime {
            configuration.with_xai_speech(
                crate::core::services::provider::XAISpeechMode::AsrMt,
                "legacy-unused-model",
            )
        } else {
            configuration
        }
    }
}

/// Test-only pipelines: an inert synthetic recognizer (never connected unless a
/// test opts in) paired with the text destination under test.
fn synthetic_recognizer(key: &str, source: SourceLanguage) -> RecognitionClient {
    RecognitionClient::OpenAI(
        crate::clients::recognition::custom_speech_client::CustomSpeechClient::new(
            "wss://example.com/recognition",
            "synthetic-recognition-model",
            key,
            source,
        )
        .unwrap(),
    )
}

#[allow(clippy::too_many_arguments)]
fn fixture_pipeline(
    asr_key: &str,
    mt: TextTranslationClient,
    source: SourceLanguage,
    target: TargetLanguage,
    stable_draft_delay: Duration,
    maximum_wait_delay: Duration,
    threshold: usize,
    events: ProviderEventSender,
) -> HighQualityTranslationClient {
    HighQualityTranslationClient::from_components(
        synthetic_recognizer(asr_key, source),
        mt,
        source,
        target,
        stable_draft_delay,
        maximum_wait_delay,
        threshold,
        events,
    )
}

impl HighQualityTranslationClient {
    fn new_deeplx(
        asr_key: &str,
        endpoint: &str,
        token: &str,
        source: SourceLanguage,
        target: TargetLanguage,
        events: ProviderEventSender,
    ) -> Result<Self, TextTranslationError> {
        let mt = TextTranslationClient::DeepLX(
            crate::clients::translation::deeplx_client::DeepLXClient::new(
                endpoint, token, source, target,
            )
            .map_err(TextTranslationError::DeepLX)?,
        );
        Ok(fixture_pipeline(
            asr_key,
            mt,
            source,
            target,
            Duration::from_millis(250),
            Duration::from_millis(1_000),
            12,
            events,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn new_openai_compatible(
        asr_key: &str,
        endpoint: &str,
        api_key: &str,
        model: &str,
        source: SourceLanguage,
        target: TargetLanguage,
        events: ProviderEventSender,
    ) -> Result<Self, TextTranslationError> {
        let mt = TextTranslationClient::OpenAICompatible(
            crate::clients::translation::openai_compatible_client::OpenAICompatibleClient::new(
                endpoint, api_key, model, source, target,
            )
            .map_err(TextTranslationError::OpenAICompatible)?,
        );
        Ok(fixture_pipeline(
            asr_key,
            mt,
            source,
            target,
            Duration::from_millis(250),
            Duration::from_millis(1_000),
            12,
            events,
        ))
    }

    fn new_apple(
        asr_key: &str,
        source: SourceLanguage,
        target: TargetLanguage,
        events: ProviderEventSender,
    ) -> Result<Self, TextTranslationError> {
        let mt = if target.translates_audio() {
            TextTranslationClient::Apple(
                crate::clients::translation::apple_translation_client::AppleTranslationClient::new(
                    source, target,
                )?,
            )
        } else {
            TextTranslationClient::Disabled
        };
        Ok(fixture_pipeline(
            asr_key,
            mt,
            source,
            target,
            Duration::from_millis(250),
            Duration::from_millis(1_000),
            12,
            events,
        ))
    }
}

impl HighQualityTranslationClient {
    /// Simulates a preview translation that completes after its epoch may
    /// have been superseded; it publishes through the same guarded lane.
    fn late_preview_emitter(&self, preview_id: u64) -> Arc<dyn Fn(String) + Send + Sync> {
        let client = self.clone();
        Arc::new(move |translation| {
            client.emit_preview(
                preview_id,
                RealtimeServerEvent::TranslationDraft(translation),
            );
        })
    }
}

/// A pipeline whose stability timers never fire on their own, so tests drive
/// draft and final boundaries explicitly. Its destination is unreachable.
fn test_client(
    target_language: TargetLanguage,
    threshold: usize,
) -> (HighQualityTranslationClient, ProviderEventReceiver) {
    let (events, receiver) = provider_event_channel();
    let mt = TextTranslationClient::DeepLX(
        crate::clients::translation::deeplx_client::DeepLXClient::new(
            "http://127.0.0.1:9/translate",
            "",
            SourceLanguage::Japanese,
            target_language,
        )
        .unwrap(),
    );
    let client = fixture_pipeline(
        "test-key",
        mt,
        SourceLanguage::Japanese,
        target_language,
        Duration::from_secs(60),
        Duration::from_secs(60),
        threshold,
        events,
    );
    (client, receiver)
}

async fn read_synthetic_request(socket: &mut tokio::net::TcpStream) -> Vec<u8> {
    use tokio::io::AsyncReadExt;
    let mut request = Vec::new();
    loop {
        let mut chunk = [0; 1024];
        let count = socket.read(&mut chunk).await.unwrap();
        assert!(count > 0, "synthetic HTTP request ended before its body");
        request.extend_from_slice(&chunk[..count]);
        assert!(request.len() <= 16 * 1024);
        if let Some(header_end) = request.windows(4).position(|bytes| bytes == b"\r\n\r\n") {
            let headers = std::str::from_utf8(&request[..header_end]).unwrap();
            let content_length = headers
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            if request.len() >= header_end + 4 + content_length {
                return request;
            }
        }
    }
}

async fn reply_to_synthetic_request(socket: &mut tokio::net::TcpStream, status: u16, body: &str) {
    let _ = read_synthetic_request(socket).await;
    write_synthetic_response(socket, status, body).await;
}

async fn write_synthetic_response(socket: &mut tokio::net::TcpStream, status: u16, body: &str) {
    use tokio::io::AsyncWriteExt;
    let response = format!(
        "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    socket.write_all(response.as_bytes()).await.unwrap();
}
