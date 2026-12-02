//! Live Dub: plays the provider's spoken translation of the microphone to an
//! explicitly selected output device, typically a virtual loopback device that
//! a call app uses as its microphone. Mimi installs no driver.
//!
//! One worker thread owns the native output stream from creation to drop. The
//! provider queue is lossy and the playback buffer is capped, so a stalled or
//! missing device never blocks subtitles and dubbed speech never drifts more
//! than `MAX_BUFFERED_MS` behind. Device names are local presentation only and
//! never enter diagnostics.

/// Upper bound on queued, not yet played speech. Older audio is discarded
/// first so the dub stays close to the speaker instead of drifting.
pub const MAX_BUFFERED_MS: usize = 4_000;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDeviceOption {
    /// Host-stable identifier saved in preferences.
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LiveDubError {
    #[error("Live Dub is not available on this platform yet.")]
    Unsupported,
    #[error("The selected Live Dub output device is not connected.")]
    DeviceNotFound,
    #[error("The Live Dub output device uses an unsupported audio format.")]
    UnsupportedFormat,
    #[error("The Live Dub output could not be started.")]
    StartFailed,
}

impl LiveDubError {
    /// Content-free label for the pipeline log.
    pub fn diagnostic_label(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::DeviceNotFound => "device_not_found",
            Self::UnsupportedFormat => "unsupported_format",
            Self::StartFailed => "start_failed",
        }
    }
}

/// Converts mono PCM16 between sample rates by linear interpolation. Speech
/// does not need a higher-order filter, and the fractional read position is
/// carried across chunks so chunk boundaries do not click.
struct LinearResampler {
    step: f64,
    position: f64,
    previous: f32,
}

impl LinearResampler {
    fn new(input_rate_hz: u32, output_rate_hz: u32) -> Self {
        Self {
            step: f64::from(input_rate_hz) / f64::from(output_rate_hz),
            position: 0.0,
            previous: 0.0,
        }
    }

    /// `position` is measured from `previous` (index 0) into `input` (1..).
    fn push(&mut self, pcm16_mono: &[u8], output: &mut impl FnMut(f32)) {
        let input: Vec<f32> = pcm16_mono
            .chunks_exact(2)
            .map(|sample| f32::from(i16::from_le_bytes([sample[0], sample[1]])) / 32_768.0)
            .collect();
        let Some(&last) = input.last() else { return };
        let previous = self.previous;
        let sample_at = |index: usize| {
            if index == 0 {
                previous
            } else {
                input[index - 1]
            }
        };
        let span = input.len() as f64;
        while self.position < span {
            let index = self.position.floor() as usize;
            let fraction = (self.position - index as f64) as f32;
            let current = sample_at(index);
            let next = sample_at(index + 1);
            output(current + (next - current) * fraction);
            self.position += self.step;
        }
        self.position -= span;
        self.previous = last;
    }
}

#[cfg(target_os = "macos")]
mod native {
    use super::{LinearResampler, LiveDubError, OutputDeviceOption, MAX_BUFFERED_MS};
    use crate::pipeline_log;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SizedSample};
    use mimi_runtime::clients::transport::translated_speech::{
        translated_speech_channel, TranslatedSpeechChunk, TranslatedSpeechSender,
        TRANSLATED_SPEECH_QUEUE_CHUNKS,
    };
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const POLL_INTERVAL: Duration = Duration::from_millis(100);
    const START_TIMEOUT: Duration = Duration::from_secs(3);

    pub fn output_devices() -> Result<Vec<OutputDeviceOption>, LiveDubError> {
        let devices = cpal::default_host()
            .output_devices()
            .map_err(|_| LiveDubError::StartFailed)?;
        Ok(devices
            .filter_map(|device| {
                Some(OutputDeviceOption {
                    id: device.id().ok()?.to_string(),
                    name: device.description().ok()?.name().to_owned(),
                })
            })
            .collect())
    }

    /// Samples waiting to be played, mono at the device rate.
    struct PlaybackBuffer {
        samples: VecDeque<f32>,
        capacity: usize,
    }

    impl PlaybackBuffer {
        fn push(&mut self, sample: f32) {
            if self.samples.len() == self.capacity {
                self.samples.pop_front();
            }
            self.samples.push_back(sample);
        }
    }

    pub struct LiveDubOutput {
        sender: TranslatedSpeechSender,
        stopped: Arc<AtomicBool>,
    }

    impl LiveDubOutput {
        /// Opens the stream on its own worker and waits for it to start, so a
        /// missing device is reported before the session relies on it.
        pub fn start(device_id: &str) -> Result<Self, LiveDubError> {
            let (sender, receiver) = translated_speech_channel(TRANSLATED_SPEECH_QUEUE_CHUNKS);
            let stopped = Arc::new(AtomicBool::new(false));
            let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
            let worker_stopped = Arc::clone(&stopped);
            let device_id = device_id.to_owned();
            std::thread::Builder::new()
                .name("mimi-live-dub".into())
                .spawn(move || run_worker(&device_id, receiver, worker_stopped, ready_tx))
                .map_err(|_| LiveDubError::StartFailed)?;
            match ready_rx.recv_timeout(START_TIMEOUT) {
                Ok(Ok(())) => Ok(Self { sender, stopped }),
                Ok(Err(error)) => Err(error),
                Err(_) => {
                    stopped.store(true, Ordering::SeqCst);
                    Err(LiveDubError::StartFailed)
                }
            }
        }

        pub fn sender(&self) -> TranslatedSpeechSender {
            self.sender.clone()
        }

        /// Non-blocking; the worker drops the native stream within one poll.
        pub fn stop(&self) {
            self.stopped.store(true, Ordering::SeqCst);
        }
    }

    impl Drop for LiveDubOutput {
        fn drop(&mut self) {
            self.stop();
        }
    }

    fn run_worker(
        device_id: &str,
        receiver: Receiver<TranslatedSpeechChunk>,
        stopped: Arc<AtomicBool>,
        ready: std::sync::mpsc::SyncSender<Result<(), LiveDubError>>,
    ) {
        let opened = open_stream(device_id);
        let (stream, buffer, output_rate_hz) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                let _ = ready.send(Err(error));
                return;
            }
        };
        if stream.play().is_err() {
            let _ = ready.send(Err(LiveDubError::StartFailed));
            return;
        }
        let _ = ready.send(Ok(()));
        pipeline_log!("live dub output started");

        let mut resampler: Option<(u32, LinearResampler)> = None;
        let mut converted = Vec::new();
        while !stopped.load(Ordering::SeqCst) {
            let chunk = match receiver.recv_timeout(POLL_INTERVAL) {
                Ok(chunk) => chunk,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            let rate_changed = resampler
                .as_ref()
                .is_none_or(|(rate, _)| *rate != chunk.sample_rate_hz);
            if rate_changed {
                resampler = Some((
                    chunk.sample_rate_hz,
                    LinearResampler::new(chunk.sample_rate_hz, output_rate_hz),
                ));
            }
            let (_, resampler) = resampler.as_mut().expect("resampler was just installed");
            converted.clear();
            resampler.push(&chunk.pcm16_mono, &mut |sample| converted.push(sample));
            let mut buffer = buffer.lock().unwrap();
            for &sample in &converted {
                buffer.push(sample);
            }
        }
        drop(stream);
        pipeline_log!("live dub output stopped");
    }

    type OpenedStream = (cpal::Stream, Arc<Mutex<PlaybackBuffer>>, u32);

    fn open_stream(device_id: &str) -> Result<OpenedStream, LiveDubError> {
        let device = cpal::default_host()
            .output_devices()
            .map_err(|_| LiveDubError::StartFailed)?
            .find(|device| device.id().is_ok_and(|id| id.to_string() == device_id))
            .ok_or(LiveDubError::DeviceNotFound)?;
        let config = device
            .default_output_config()
            .map_err(|_| LiveDubError::StartFailed)?;
        let output_rate_hz = config.sample_rate();
        let channels = usize::from(config.channels());
        let buffer = Arc::new(Mutex::new(PlaybackBuffer {
            samples: VecDeque::new(),
            capacity: output_rate_hz as usize * MAX_BUFFERED_MS / 1_000,
        }));
        let sample_format = config.sample_format();
        let config: cpal::StreamConfig = config.into();
        let stream = match sample_format {
            cpal::SampleFormat::F32 => {
                build::<f32>(&device, &config, channels, Arc::clone(&buffer))
            }
            cpal::SampleFormat::I16 => {
                build::<i16>(&device, &config, channels, Arc::clone(&buffer))
            }
            cpal::SampleFormat::I32 => {
                build::<i32>(&device, &config, channels, Arc::clone(&buffer))
            }
            _ => Err(LiveDubError::UnsupportedFormat),
        }?;
        Ok((stream, buffer, output_rate_hz))
    }

    fn build<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        channels: usize,
        buffer: Arc<Mutex<PlaybackBuffer>>,
    ) -> Result<cpal::Stream, LiveDubError> {
        device
            .build_output_stream::<T, _, _>(
                *config,
                move |data: &mut [T], _| {
                    // Never wait on the feeder from the real-time callback;
                    // a contended frame plays silence instead.
                    let mut queued = buffer.try_lock().ok();
                    for frame in data.chunks_mut(channels.max(1)) {
                        let sample = queued
                            .as_mut()
                            .and_then(|buffer| buffer.samples.pop_front())
                            .unwrap_or(0.0);
                        frame.fill(T::from_sample(sample));
                    }
                },
                |_| pipeline_log!("live dub output stream failed label=stream_error"),
                None,
            )
            .map_err(|_| LiveDubError::StartFailed)
    }
}

#[cfg(target_os = "macos")]
pub use native::{output_devices, LiveDubOutput};

#[cfg(not(target_os = "macos"))]
pub fn output_devices() -> Result<Vec<OutputDeviceOption>, LiveDubError> {
    Err(LiveDubError::Unsupported)
}

/// Placeholder so session code is platform-neutral; it never starts.
#[cfg(not(target_os = "macos"))]
pub struct LiveDubOutput;

#[cfg(not(target_os = "macos"))]
impl LiveDubOutput {
    pub fn start(_device_id: &str) -> Result<Self, LiveDubError> {
        Err(LiveDubError::Unsupported)
    }

    pub fn sender(
        &self,
    ) -> mimi_runtime::clients::transport::translated_speech::TranslatedSpeechSender {
        unreachable!("an unsupported Live Dub output is never constructed")
    }

    pub fn stop(&self) {}
}

#[cfg(test)]
mod tests {
    use super::LinearResampler;

    fn pcm(samples: &[i16]) -> Vec<u8> {
        samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect()
    }

    fn resample(resampler: &mut LinearResampler, samples: &[i16]) -> Vec<f32> {
        let mut output = Vec::new();
        resampler.push(&pcm(samples), &mut |sample| output.push(sample));
        output
    }

    #[test]
    fn upsampling_doubles_the_sample_count_across_chunks() {
        let mut resampler = LinearResampler::new(24_000, 48_000);
        let first = resample(&mut resampler, &[0, 16_384, 16_384, 0]);
        let second = resample(&mut resampler, &[0, 0]);
        assert_eq!(first.len() + second.len(), 12);
        // Output starts one input sample late (the carried-over sample), so
        // index 3 lies halfway between 0.0 and 0.5.
        assert!((first[3] - 0.25).abs() < 1e-6);
    }

    #[test]
    fn equal_rates_pass_samples_through_with_one_sample_delay() {
        let mut resampler = LinearResampler::new(48_000, 48_000);
        let output = resample(&mut resampler, &[16_384, -16_384]);
        assert_eq!(output, vec![0.0, 0.5]);
    }

    #[test]
    fn empty_and_odd_input_produce_no_output() {
        let mut resampler = LinearResampler::new(24_000, 48_000);
        assert!(resample(&mut resampler, &[]).is_empty());
        let mut output = Vec::new();
        resampler.push(&[1], &mut |sample| output.push(sample));
        assert!(output.is_empty());
    }
}
