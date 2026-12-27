//! Worker pool stress CPU/RAM + đo định kỳ nhiệt/xung; dừng nhanh và join sạch.

use std::alloc::{Layout, alloc_zeroed};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::hardware::windows::stress_probe::{
    PerformanceCounter, cpu_load_percent, cpu_times, memory_status, read_acpi_temperature,
};
use crate::phase4::{StressResult, StressSample, StressStopReason, TempReading};

pub enum StressEvent {
    Sample(StressSample),
    Finished(StressResult),
}

pub struct StressSession {
    stop: Arc<AtomicBool>,
    rx: Receiver<StressEvent>,
    handle: Option<JoinHandle<()>>,
    pub requested_secs: u64,
    pub on_battery: bool,
    pub workers: usize,
}

impl StressSession {
    pub fn start(requested_secs: u64, on_battery: bool) -> Result<Self, String> {
        let workers = thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(1);
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let worker_stop = stop.clone();
        let handle = thread::Builder::new()
            .name("lapcheck-stress".into())
            .spawn(move || run(requested_secs, on_battery, workers, worker_stop, tx))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            stop,
            rx,
            handle: Some(handle),
            requested_secs,
            on_battery,
            workers,
        })
    }

    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    pub fn try_recv(&self) -> Option<StressEvent> {
        self.rx.try_recv().ok()
    }

    pub fn join(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct RamCheck {
    buffer: Vec<u8>,
    allocated_bytes: u64,
    ok: bool,
    error: Option<String>,
}

fn allocate_ram() -> RamCheck {
    let empty = |error: &str| RamCheck {
        buffer: Vec::new(),
        allocated_bytes: 0,
        ok: false,
        error: Some(error.into()),
    };
    let Some(memory) = memory_status() else {
        return empty("memory status unavailable");
    };
    let reserve = 1024u64 * 1024 * 1024;
    let cap = 1024u64 * 1024 * 1024;
    let target = (memory.available_bytes / 2)
        .min(memory.available_bytes.saturating_sub(reserve))
        .min(cap);
    if target < 64 * 1024 * 1024 {
        return empty("not enough free RAM");
    }
    let size = target as usize;
    let Ok(layout) = Layout::from_size_align(size, 1) else {
        return empty("invalid RAM layout");
    };
    let raw = unsafe { alloc_zeroed(layout) };
    if raw.is_null() {
        return empty("RAM allocation failed");
    }
    // SAFETY: bộ nhớ vừa cấp phát bằng alloc_zeroed với đúng layout của Vec<u8>.
    let mut buffer = unsafe { Vec::from_raw_parts(raw, size, size) };
    // Kiểm tra mẫu theo bước nguyên tố để phủ đều các vùng nhớ, không quét toàn bộ
    // (đây là quick check, không thay thế MemTest).
    let mut ok = true;
    let mut index = 0usize;
    while index < size {
        let marker = (index.wrapping_mul(13) as u8).wrapping_add(7);
        buffer[index] = marker;
        if buffer[index] != marker {
            ok = false;
            break;
        }
        index += 4093;
    }
    RamCheck {
        buffer,
        allocated_bytes: target,
        ok,
        error: (!ok).then(|| "RAM pattern mismatch".to_string()),
    }
}

fn cpu_spin(stop: &AtomicBool, seed: usize) {
    let mut value = (seed as u64).wrapping_mul(0x9E3779B97F4A7C15) | 1;
    while !stop.load(Ordering::Relaxed) {
        for _ in 0..8192 {
            value ^= value << 13;
            value ^= value >> 7;
            value ^= value << 17;
            std::hint::black_box(value);
        }
    }
}

fn average(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let values: Vec<f64> = values.flatten().collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

/// Cửa sổ chấm điểm luôn là tối đa 60 mẫu gần nhất (mỗi mẫu cách nhau 1 giây).
pub(crate) fn last_sixty_samples(samples: &[StressSample]) -> &[StressSample] {
    let start = samples.len().saturating_sub(60);
    &samples[start..]
}

fn run(
    requested_secs: u64,
    on_battery: bool,
    workers: usize,
    stop: Arc<AtomicBool>,
    tx: Sender<StressEvent>,
) {
    let mut ram = allocate_ram();
    let performance = PerformanceCounter::new();
    let stop_for_workers = stop.clone();
    let mut cpu_handles = Vec::new();
    for index in 0..workers {
        let worker_stop = stop_for_workers.clone();
        if let Ok(handle) = thread::Builder::new()
            .name(format!("lapcheck-cpu-{index}"))
            .spawn(move || cpu_spin(&worker_stop, index))
        {
            cpu_handles.push(handle);
        }
    }
    let mut previous_cpu = cpu_times();
    let started = Instant::now();
    let duration = Duration::from_secs(requested_secs);
    let mut next_sample = started + Duration::from_secs(1);
    let mut samples: Vec<StressSample> = Vec::new();
    let mut stop_reason = StressStopReason::Completed;
    let mut temp = TempReading::Unsupported;
    let mut max_temp: Option<f64> = None;
    let mut temp_locked = false;

    while started.elapsed() < duration {
        if stop.load(Ordering::Relaxed) {
            stop_reason = StressStopReason::UserStopped;
            break;
        }
        thread::sleep(Duration::from_millis(100));
        let now = Instant::now();
        if now < next_sample {
            continue;
        }
        let current_cpu = cpu_times();
        let load = previous_cpu
            .zip(current_cpu)
            .and_then(|(before, after)| cpu_load_percent(&before, &after));
        previous_cpu = current_cpu;
        let (performance_percent, frequency_mhz) = performance
            .as_ref()
            .and_then(PerformanceCounter::sample)
            .map_or((None, None), |(percent, mhz)| (Some(percent), Some(mhz)));
        if !temp_locked {
            let reading = read_acpi_temperature();
            match reading {
                TempReading::Value(celsius) => {
                    max_temp = Some(max_temp.map_or(celsius, |best| best.max(celsius)));
                    temp = TempReading::Value(celsius);
                }
                other => {
                    temp = other;
                    temp_locked = true;
                }
            }
        }
        let sample = StressSample {
            elapsed_secs: started.elapsed().as_secs(),
            load_percent: load,
            performance_percent,
            frequency_mhz,
            temp: Some(temp.clone()),
            max_temp_c: max_temp,
            ram_checked_bytes: ram.allocated_bytes,
            ram_ok: ram.ok,
            ram_error: ram.error.clone(),
            on_battery,
        };
        samples.push(sample.clone());
        let _ = tx.send(StressEvent::Sample(sample));
        next_sample += Duration::from_secs(1);
        if let Some(celsius) = max_temp {
            if celsius >= 95.0 {
                stop_reason = StressStopReason::OverTemperature;
                stop.store(true, Ordering::SeqCst);
                break;
            }
        }
    }
    if stop_reason == StressStopReason::Completed && stop.load(Ordering::SeqCst) {
        stop_reason = StressStopReason::UserStopped;
    }
    stop.store(true, Ordering::SeqCst);
    for handle in cpu_handles {
        let _ = handle.join();
    }
    let allocated_bytes = ram.allocated_bytes;
    let ram_ok = ram.ok;
    let ram_error = ram.error.take();
    ram.buffer.clear();
    ram.buffer.shrink_to_fit();
    let window = last_sixty_samples(&samples);
    let result = StressResult {
        error: None,
        requested_secs,
        elapsed_secs: started.elapsed().as_secs().min(requested_secs),
        stop_reason,
        average_load_percent: average(window.iter().map(|sample| sample.load_percent)),
        average_performance_percent: average(
            window.iter().map(|sample| sample.performance_percent),
        ),
        average_frequency_mhz: average(window.iter().map(|sample| sample.frequency_mhz)),
        max_temp_c: max_temp,
        temp,
        ram_checked_bytes: allocated_bytes,
        ram_ok,
        ram_error,
        on_battery,
        samples: samples.len(),
        workers,
    };
    let _ = tx.send(StressEvent::Finished(result));
}
