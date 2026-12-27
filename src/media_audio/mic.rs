//! Ghi micro vào RAM rồi phát lại; không tạo file âm thanh.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, StreamConfig};
pub struct MicSession {
    stop: Arc<AtomicBool>,
    pub level: Arc<AtomicU32>,
    pub phase: Arc<AtomicU8>,
    pub error: Arc<Mutex<Option<String>>>,
    handle: Option<JoinHandle<()>>,
}

impl MicSession {
    pub fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let level = Arc::new(AtomicU32::new(0));
        let phase = Arc::new(AtomicU8::new(0));
        let error = Arc::new(Mutex::new(None));
        let stop_for_thread = stop.clone();
        let level_for_thread = level.clone();
        let phase_for_thread = phase.clone();
        let error_for_thread = error.clone();
        let handle = thread::Builder::new()
            .name("lapcheck-mic".into())
            .spawn(move || {
                if let Err(message) =
                    record_and_play(stop_for_thread, level_for_thread, phase_for_thread.clone())
                {
                    if let Ok(mut slot) = error_for_thread.lock() {
                        *slot = Some(message);
                    }
                    phase_for_thread.store(4, Ordering::SeqCst);
                }
            })
            .ok();
        Self {
            stop,
            level,
            phase,
            error,
            handle,
        }
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn record_and_play(
    stop: Arc<AtomicBool>,
    level: Arc<AtomicU32>,
    phase: Arc<AtomicU8>,
) -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or("no microphone device found")?;
    let supported = device
        .default_input_config()
        .map_err(|error| format!("microphone config: {error}"))?;
    let format = supported.sample_format();
    let sample_rate = supported.sample_rate();
    let config: StreamConfig = supported.into();
    let collected = Arc::new(Mutex::new(Vec::<f32>::new()));
    let collected_for_callback = collected.clone();
    let level_for_callback = level.clone();
    let stop_for_callback = stop.clone();
    let stream = match format {
        SampleFormat::F32 => record_stream::<f32>(
            &device,
            config,
            collected_for_callback,
            level_for_callback,
            stop_for_callback,
        ),
        SampleFormat::I16 => record_stream::<i16>(
            &device,
            config,
            collected_for_callback,
            level_for_callback,
            stop_for_callback,
        ),
        SampleFormat::U16 => record_stream::<u16>(
            &device,
            config,
            collected_for_callback,
            level_for_callback,
            stop_for_callback,
        ),
        _ => Err(format!("unsupported microphone sample format: {format:?}")),
    }?;
    stream
        .play()
        .map_err(|error| format!("microphone play: {error}"))?;
    phase.store(1, Ordering::SeqCst);
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(3) && !stop.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(10));
    }
    drop(stream);
    level.store(0, Ordering::SeqCst);
    if stop.load(Ordering::SeqCst) {
        return Ok(());
    }
    let clip = collected
        .lock()
        .map(|buffer| buffer.clone())
        .unwrap_or_default();
    if clip.is_empty() {
        return Err("microphone returned no samples".into());
    }
    phase.store(2, Ordering::SeqCst);
    play_recorded(&clip, sample_rate, &stop)?;
    phase.store(3, Ordering::SeqCst);
    Ok(())
}

fn record_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    collected: Arc<Mutex<Vec<f32>>>,
    level: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + cpal::Sample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    if channels == 0 {
        return Err("microphone has no channels".into());
    }
    let stop_for_error = stop.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &_| {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                let mut peak = 0.0f32;
                if let Ok(mut buffer) = collected.lock() {
                    for frame in data.chunks(channels) {
                        let mut sum = 0.0f32;
                        for sample in frame {
                            sum += f32::from_sample(*sample);
                        }
                        let mono = sum / channels as f32;
                        peak = peak.max(mono.abs());
                        buffer.push(mono);
                    }
                }
                let scaled = (peak * 180.0).min(100.0) as u32;
                level.store(scaled, Ordering::Relaxed);
            },
            move |error| {
                if !stop_for_error.load(Ordering::Relaxed) {
                    eprintln!("audio input error: {error}");
                }
            },
            None,
        )
        .map_err(|error| format!("microphone stream: {error}"))
}

fn play_recorded(clip: &[f32], clip_rate: u32, stop: &AtomicBool) -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("no output device found")?;
    let supported = device
        .default_output_config()
        .map_err(|error| format!("output config: {error}"))?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let stream = match format {
        SampleFormat::F32 => playback_stream::<f32>(&device, config, clip, clip_rate, stop),
        SampleFormat::I16 => playback_stream::<i16>(&device, config, clip, clip_rate, stop),
        SampleFormat::U16 => playback_stream::<u16>(&device, config, clip, clip_rate, stop),
        _ => Err(format!("unsupported output sample format: {format:?}")),
    }?;
    stream
        .play()
        .map_err(|error| format!("playback play: {error}"))?;
    let length = Duration::from_secs_f64(clip.len() as f64 / clip_rate as f64);
    let started = Instant::now();
    while started.elapsed() < length + Duration::from_millis(120) && !stop.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(10));
    }
    drop(stream);
    Ok(())
}

fn playback_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    clip: &[f32],
    clip_rate: u32,
    stop: &AtomicBool,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let clip = clip.to_vec();
    let output_rate = config.sample_rate as f32;
    let channels = config.channels as usize;
    let step = clip_rate as f32 / output_rate;
    let mut position = 0.0f32;
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &_| {
                for frame in data.chunks_mut(channels) {
                    let value = clip.get(position as usize).copied().unwrap_or(0.0);
                    position += step;
                    for sample in frame.iter_mut() {
                        *sample = T::from_sample(value);
                    }
                }
            },
            |error| eprintln!("audio playback error: {error}"),
            None,
        )
        .map_err(|error| format!("playback stream: {error}"))?;
    let _ = stop;
    Ok(stream)
}
