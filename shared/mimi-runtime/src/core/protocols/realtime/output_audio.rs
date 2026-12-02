//! Decoding of translated speech audio carried in realtime provider events.
//!
//! Spoken output is optional for Mimi: subtitles come from the transcript
//! events. A malformed audio payload therefore yields no audio instead of a
//! protocol error that would end the subtitle session.

use base64::Engine;
use serde_json::Value;

/// Default PCM rate of the OpenAI-compatible realtime translation outputs
/// (OpenAI, Azure OpenAI) and of Gemini Live when its MIME type omits it.
pub const DEFAULT_OUTPUT_SAMPLE_RATE_HZ: u32 = 24_000;

/// Spoken audio is user content: `Debug` reports only its size, so a decoded
/// event can be traced without leaking speech into diagnostics.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct SpeechPcm16 {
    pub sample_rate_hz: u32,
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for SpeechPcm16 {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SpeechPcm16")
            .field("sample_rate_hz", &self.sample_rate_hz)
            .field("byte_count", &self.bytes.len())
            .finish()
    }
}

/// Decodes a base64 PCM16 payload; invalid or absent data is empty.
pub fn decode_pcm16_base64(value: Option<&Value>, sample_rate_hz: u32) -> SpeechPcm16 {
    SpeechPcm16 {
        sample_rate_hz,
        bytes: value
            .and_then(Value::as_str)
            .and_then(|data| base64::engine::general_purpose::STANDARD.decode(data).ok())
            .unwrap_or_default(),
    }
}

/// Reads `rate=N` from an `audio/pcm;rate=N` MIME type. Returns `None` for a
/// non-PCM type so encoded formats are never played as raw samples.
pub fn pcm_sample_rate_from_mime(mime_type: &str) -> Option<u32> {
    let mut parts = mime_type.split(';').map(str::trim);
    if !parts.next()?.eq_ignore_ascii_case("audio/pcm") {
        return None;
    }
    Some(
        parts
            .find_map(|parameter| parameter.strip_prefix("rate="))
            .and_then(|rate| rate.parse::<u32>().ok())
            .filter(|rate| *rate > 0)
            .unwrap_or(DEFAULT_OUTPUT_SAMPLE_RATE_HZ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decodes_valid_audio_and_treats_invalid_payloads_as_silence() {
        let rate = DEFAULT_OUTPUT_SAMPLE_RATE_HZ;
        assert_eq!(
            decode_pcm16_base64(Some(&json!("AQID")), rate).bytes,
            vec![1, 2, 3]
        );
        assert!(decode_pcm16_base64(Some(&json!("private-audio")), rate)
            .bytes
            .is_empty());
        assert!(decode_pcm16_base64(Some(&json!(7)), rate).bytes.is_empty());
        assert!(decode_pcm16_base64(None, rate).bytes.is_empty());
    }

    #[test]
    fn debug_output_never_contains_samples() {
        let audio = decode_pcm16_base64(Some(&json!("AQID")), 24_000);
        assert_eq!(
            format!("{audio:?}"),
            "SpeechPcm16 { sample_rate_hz: 24000, byte_count: 3 }"
        );
    }

    #[test]
    fn reads_only_raw_pcm_rates() {
        assert_eq!(
            pcm_sample_rate_from_mime("audio/pcm;rate=24000"),
            Some(24_000)
        );
        assert_eq!(
            pcm_sample_rate_from_mime("audio/PCM; rate=16000"),
            Some(16_000)
        );
        assert_eq!(
            pcm_sample_rate_from_mime("audio/pcm"),
            Some(DEFAULT_OUTPUT_SAMPLE_RATE_HZ)
        );
        assert_eq!(pcm_sample_rate_from_mime("audio/mpeg"), None);
    }
}
