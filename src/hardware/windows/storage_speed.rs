//! Đo tốc độ tuần tự đọc/ghi bằng file tạm 64 MB, I/O unbuffered.
//! File tạm được xoá trong Drop, kể cả khi phép đo lỗi.

use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_NO_BUFFERING, FILE_FLAG_SEQUENTIAL_SCAN};

use crate::hardware::probe::Probe;

pub const BENCHMARK_MIB: u64 = 64;
const CHUNK_BYTES: usize = 2 * 1024 * 1024;
const ALIGNMENT: usize = 4096;

#[derive(Debug, Serialize)]
pub struct StorageSpeed {
    pub size_mib: u64,
    pub read_mib_s: f64,
    pub write_mib_s: f64,
    pub drive: String,
}

struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn benchmark() -> Probe<StorageSpeed> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let mut seen = Vec::new();
    let mut errors = Vec::new();
    for directory in candidate_dirs() {
        if seen.contains(&directory) {
            continue;
        }
        seen.push(directory.clone());
        if let Err(error) = fs::create_dir_all(&directory) {
            errors.push(format!("{}: {error}", directory.display()));
            continue;
        }
        let path = directory.join(format!("lapcheck-speed-{}-{stamp}.bin", std::process::id()));
        let _guard = TempFile(path.clone());
        match run(&path) {
            Ok(speed) => return Probe::Ok(speed),
            Err(message) => errors.push(format!("{}: {message}", path.display())),
        }
    }
    Probe::Error(errors.join("; "))
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![std::env::temp_dir()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("Temp"));
    }
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        dirs.push(
            PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("Temp"),
        );
    }
    if let Ok(executable) = std::env::current_exe() {
        if let Some(parent) = executable.parent() {
            dirs.push(parent.to_path_buf());
        }
    }
    if let Ok(current) = std::env::current_dir() {
        dirs.push(current);
    }
    dirs
}

fn run(path: &Path) -> Result<StorageSpeed, String> {
    let total_bytes = BENCHMARK_MIB * 1024 * 1024;
    let chunk_bytes = CHUNK_BYTES as u64;
    if total_bytes % chunk_bytes != 0 {
        return Err("benchmark size is not a multiple of chunk size".into());
    }
    let chunks = (total_bytes / chunk_bytes) as usize;

    let mut raw = vec![0u8; CHUNK_BYTES + ALIGNMENT];
    let offset = raw.as_ptr().align_offset(ALIGNMENT);
    if offset == usize::MAX || offset + CHUNK_BYTES > raw.len() {
        return Err("could not allocate an aligned I/O buffer".into());
    }
    let buffer = &mut raw[offset..offset + CHUNK_BYTES];
    for (index, byte) in buffer.iter_mut().enumerate() {
        *byte = (index.wrapping_mul(31).wrapping_add(17) % 251) as u8;
    }

    let flags = FILE_FLAG_NO_BUFFERING | FILE_FLAG_SEQUENTIAL_SCAN;
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .custom_flags(flags)
        .open(path)
        .map_err(|error| format!("could not create temporary benchmark file: {error}"))?;

    let write_started = Instant::now();
    for chunk in 0..chunks {
        buffer[0] = chunk as u8;
        file.write_all(buffer)
            .map_err(|error| format!("benchmark write failed: {error}"))?;
    }
    file.sync_all()
        .map_err(|error| format!("benchmark flush failed: {error}"))?;
    let write_seconds = write_started.elapsed().as_secs_f64().max(1e-6);

    file.seek(SeekFrom::Start(0))
        .map_err(|error| format!("benchmark seek failed: {error}"))?;
    let read_started = Instant::now();
    for _ in 0..chunks {
        file.read_exact(buffer)
            .map_err(|error| format!("benchmark read failed: {error}"))?;
    }
    let read_seconds = read_started.elapsed().as_secs_f64().max(1e-6);

    let mib = total_bytes as f64 / (1024.0 * 1024.0);
    let drive = path
        .components()
        .next()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .unwrap_or_else(|| "?".into());
    Ok(StorageSpeed {
        size_mib: BENCHMARK_MIB,
        read_mib_s: mib / read_seconds,
        write_mib_s: mib / write_seconds,
        drive,
    })
}
