//! Bounded, lossy transport for translated speech audio.
//!
//! Speech-to-speech providers stream the spoken translation alongside its
//! transcript. Subtitles never depend on this audio: a full queue drops the
//! newest chunk and counts it instead of blocking the provider receive loop
//! or the reliable subtitle event lane. The receiver is a plain synchronous
//! channel so a native audio thread can consume it without an async runtime.

use crate::core::protocols::realtime::output_audio::SpeechPcm16;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::Arc;

/// About ten seconds of 24 kHz provider audio in typical 100–400 ms chunks.
pub const TRANSLATED_SPEECH_QUEUE_CHUNKS: usize = 64;

/// One chunk of mono, signed 16-bit little-endian PCM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslatedSpeechChunk {
    pub sample_rate_hz: u32,
    pub pcm16_mono: Vec<u8>,
}

#[derive(Clone)]
pub struct TranslatedSpeechSender {
    queue: SyncSender<TranslatedSpeechChunk>,
    dropped_chunks: Arc<AtomicU64>,
}

impl TranslatedSpeechSender {
    /// Never blocks. Empty, malformed or overflowing audio is discarded; only
    /// the overflow count is retained, which is content-free diagnostics.
    pub fn offer(&self, sample_rate_hz: u32, mut pcm16_mono: Vec<u8>) {
        // A trailing odd byte cannot form a sample.
        pcm16_mono.truncate(pcm16_mono.len() & !1);
        if sample_rate_hz == 0 || pcm16_mono.is_empty() {
            return;
        }
        let chunk = TranslatedSpeechChunk {
            sample_rate_hz,
            pcm16_mono,
        };
        match self.queue.try_send(chunk) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                self.dropped_chunks.fetch_add(1, Ordering::Relaxed);
            }
            // The player stopped; the provider session continues unaffected.
            Err(TrySendError::Disconnected(_)) => {}
        }
    }

    /// Forwards one decoded provider audio chunk.
    pub fn offer_speech(&self, audio: SpeechPcm16) {
        self.offer(audio.sample_rate_hz, audio.bytes);
    }

    pub fn dropped_chunks(&self) -> u64 {
        self.dropped_chunks.load(Ordering::Relaxed)
    }
}

pub fn translated_speech_channel(
    capacity: usize,
) -> (TranslatedSpeechSender, Receiver<TranslatedSpeechChunk>) {
    let (queue, receiver) = mpsc::sync_channel(capacity.max(1));
    (
        TranslatedSpeechSender {
            queue,
            dropped_chunks: Arc::default(),
        },
        receiver,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivers_whole_samples_and_skips_unplayable_audio() {
        let (sender, receiver) = translated_speech_channel(4);
        sender.offer(24_000, vec![1, 2, 3]);
        sender.offer(24_000, vec![9]);
        sender.offer(0, vec![1, 2]);
        assert_eq!(
            receiver.try_recv().unwrap(),
            TranslatedSpeechChunk {
                sample_rate_hz: 24_000,
                pcm16_mono: vec![1, 2],
            }
        );
        assert!(receiver.try_recv().is_err());
    }

    #[test]
    fn overflow_drops_and_counts_without_blocking() {
        let (sender, receiver) = translated_speech_channel(1);
        sender.offer(24_000, vec![1, 0]);
        sender.offer(24_000, vec![2, 0]);
        assert_eq!(sender.dropped_chunks(), 1);
        assert_eq!(receiver.try_recv().unwrap().pcm16_mono, vec![1, 0]);
    }

    #[test]
    fn a_stopped_player_does_not_affect_the_sender() {
        let (sender, receiver) = translated_speech_channel(1);
        drop(receiver);
        sender.offer(24_000, vec![1, 0]);
        assert_eq!(sender.dropped_chunks(), 0);
    }
}
