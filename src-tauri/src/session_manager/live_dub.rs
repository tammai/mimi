//! Generation-owned Live Dub output.
//!
//! A session generation that captures the microphone through a
//! speech-to-speech service may own one output. It starts after the echo
//! processor and before the sources connect, is handed to the microphone
//! client only, and is stopped with the generation's other resources. A
//! failure to open the output never blocks or ends the subtitle session.

use super::SessionManager;
use crate::audio::live_dub::LiveDubOutput;
use crate::core::audio::audio_input::AudioSource;
use crate::core::services::configuration::LiveTranslationConfiguration;
use crate::pipeline_log;
use mimi_runtime::clients::transport::translated_speech::TranslatedSpeechSender;
use mimi_runtime::core::lifecycle::recovery::NO_GENERATION;
use std::sync::{Arc, Mutex};

pub(super) type LiveDubSlot = Arc<Mutex<Option<(u64, Arc<LiveDubOutput>)>>>;

impl SessionManager {
    /// Opens the selected output for `generation` when Live Dub applies.
    pub(super) async fn start_live_dub(
        &self,
        configuration: &LiveTranslationConfiguration,
        generation: u64,
    ) -> Result<(), String> {
        let preferences = self.settings.preferences();
        let device_id = preferences.live_dub_output_device_id.trim().to_owned();
        if !preferences.live_dub_enabled
            || device_id.is_empty()
            || !self.sources().contains(&AudioSource::Microphone)
            || !configuration.returns_translated_speech()
            // UI-test sessions never open native audio devices.
            || self.is_ui_test()
        {
            return Ok(());
        }
        let opened = tokio::task::spawn_blocking(move || LiveDubOutput::start(&device_id))
            .await
            .map_err(|_| "The Live Dub output task failed.".to_string())?;
        let output = match opened {
            Ok(output) => Arc::new(output),
            Err(error) => {
                pipeline_log!(
                    "live dub output unavailable label={}",
                    error.diagnostic_label()
                );
                return Ok(());
            }
        };
        let _transition = self.generation_transition.lock().unwrap();
        if let Err(error) = self.ensure_generation_current(generation) {
            output.stop();
            return Err(error);
        }
        let previous = self.live_dub.lock().unwrap().replace((generation, output));
        if let Some((_, previous)) = previous {
            previous.stop();
        }
        Ok(())
    }

    /// The microphone client's speech sender for `generation`, if dubbing.
    pub(super) fn live_dub_sender(
        &self,
        source: AudioSource,
        generation: u64,
    ) -> Option<TranslatedSpeechSender> {
        if source != AudioSource::Microphone {
            return None;
        }
        self.live_dub
            .lock()
            .unwrap()
            .as_ref()
            .filter(|(owner, _)| *owner == generation)
            .map(|(_, output)| output.sender())
    }

    /// Stops the output owned by `generation` (or any, for `NO_GENERATION`).
    pub(super) fn stop_live_dub(&self, generation: u64) {
        let mut slot = self.live_dub.lock().unwrap();
        if generation == NO_GENERATION
            || slot.as_ref().is_some_and(|(owner, _)| *owner == generation)
        {
            if let Some((_, output)) = slot.take() {
                output.stop();
            }
        }
    }
}
