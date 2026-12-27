//! Phát tín hiệu sine 440 Hz ra loa theo kênh trái/phải.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
#[derive(Clone, Copy, Debug)]
pub enum ToneSide {
    Left,
    Right,
    Both,
}

pub struct PlaybackHandle {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl PlaybackHandle {
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

pub fn start_tone(side: ToneSide) -> Result<PlaybackHandle, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let stop_for_thread = stop.clone();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let handle = thread::Builder::new()
        .name("lapcheck-tone".into())
        .spawn(move || match build_output(side, stop_for_thread.clone()) {
            Ok(stream) => {
                let _ = ready_tx.send(Ok(()));
                let deadline = Instant::now() + Duration::from_millis(900);
                while !stop_for_thread.load(Ordering::SeqCst) && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(10));
                }
                drop(stream);
            }
            Err(error) => {
                let _ = ready_tx.send(Err(error));
            }
        })
        .map_err(|error| error.to_string())?;
    match ready_rx.recv_timeout(Duration::from_secs(3)) {
        Ok(Ok(())) => Ok(PlaybackHandle {
            stop,
            handle: Some(handle),
        }),
        Ok(Err(error)) => {
            let _ = handle.join();
            Err(error)
        }
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            let _ = handle.join();
            Err("output startup timed out".into())
        }
    }
}

fn build_output(side: ToneSide, stop: Arc<AtomicBool>) -> Result<cpal::Stream, String> {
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
        SampleFormat::F32 => output_stream::<f32>(&device, config, side, stop),
        SampleFormat::I16 => output_stream::<i16>(&device, config, side, stop),
        SampleFormat::U16 => output_stream::<u16>(&device, config, side, stop),
        _ => Err(format!("unsupported output sample format: {format:?}")),
    }?;
    stream
        .play()
        .map_err(|error| format!("output play: {error}"))?;
    Ok(stream)
}

fn output_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    side: ToneSide,
    stop: Arc<AtomicBool>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;
    if channels == 0 {
        return Err("output has no channels".into());
    }
    let step = TAU * 440.0 / sample_rate;
    let mut phase = 0.0f32;
    let error_stop = stop.clone();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &_| {
                for frame in data.chunks_mut(channels) {
                    let sample = phase.sin() * 0.24;
                    phase = (phase + step) % TAU;
                    for (channel, value) in frame.iter_mut().enumerate() {
                        let gain = if channels < 2 {
                            1.0
                        } else {
                            match (side, channel) {
                                (ToneSide::Both, 0) | (ToneSide::Both, 1) => 1.0,
                                (ToneSide::Left, 0) | (ToneSide::Right, 1) => 1.0,
                                _ => 0.0,
                            }
                        };
                        *value = T::from_sample(sample * gain);
                    }
                }
                if stop.load(Ordering::Relaxed) {
                    data.fill(T::from_sample(0.0));
                }
            },
            move |error| {
                if !error_stop.load(Ordering::Relaxed) {
                    eprintln!("audio output error: {error}");
                }
            },
            None,
        )
        .map_err(|error| format!("output stream: {error}"))?;
    Ok(stream)
}
