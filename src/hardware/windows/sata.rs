use std::mem::size_of;
use std::ptr;

use serde::Serialize;
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::IscsiDisc::{
    ATA_FLAGS_DATA_IN, ATA_FLAGS_DRDY_REQUIRED, ATA_PASS_THROUGH_EX, IOCTL_ATA_PASS_THROUGH,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

use crate::hardware::probe::{Probe, status_for_win_error};

#[derive(Debug, Serialize)]
pub struct SataHealth {
    pub method: &'static str,
    pub ata_status_register_hex: Option<String>,
    pub smart_attributes: Vec<SmartAttribute>,
    pub note: &'static str,
}

#[derive(Debug, Serialize)]
pub struct SmartAttribute {
    pub id: u8,
    pub flags: u16,
    pub value: u8,
    pub worst: u8,
    pub raw_hex: String,
}

const SMART_READ_DATA: u8 = 0xB0;
const SMART_FEATURE_READ_DATA: u8 = 0xD0;
const SMART_LBA_LOW: u8 = 0x4F;
const SMART_LBA_HIGH: u8 = 0xC2;

pub fn query_smart(handle: HANDLE) -> Probe<SataHealth> {
    let header_size = size_of::<ATA_PASS_THROUGH_EX>();
    let data_size = 512usize;
    let total = header_size + data_size;
    let mut words = vec![0u64; total.div_ceil(8)];
    let base = words.as_mut_ptr() as *mut u8;

    unsafe {
        let mut header = ATA_PASS_THROUGH_EX::default();
        header.Length = header_size as u16;
        header.AtaFlags = (ATA_FLAGS_DRDY_REQUIRED | ATA_FLAGS_DATA_IN) as u16;
        header.DataTransferLength = data_size as u32;
        header.TimeOutValue = 10;
        header.DataBufferOffset = header_size;
        header.CurrentTaskFile[0] = SMART_FEATURE_READ_DATA;
        header.CurrentTaskFile[1] = 0x01;
        header.CurrentTaskFile[2] = 0x01;
        header.CurrentTaskFile[3] = SMART_LBA_LOW;
        header.CurrentTaskFile[4] = SMART_LBA_HIGH;
        header.CurrentTaskFile[5] = 0xA0;
        header.CurrentTaskFile[6] = SMART_READ_DATA;
        ptr::write_unaligned(base as *mut ATA_PASS_THROUGH_EX, header);
    }

    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_ATA_PASS_THROUGH,
            words.as_ptr() as *const _,
            total as u32,
            words.as_mut_ptr() as *mut _,
            total as u32,
            &mut returned,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        let error = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        return status_for_win_error(error, "ATA pass-through SMART READ DATA");
    }
    let header = unsafe { ptr::read_unaligned(words.as_ptr() as *const ATA_PASS_THROUGH_EX) };
    let status = header.CurrentTaskFile[6];
    let response = unsafe { std::slice::from_raw_parts(base.add(header_size), data_size) };
    let attributes = parse_smart_attributes(response);
    if status & 0x01 != 0 {
        return Probe::error(format!(
            "ATA SMART trả cờ lỗi (status=0x{status:02X}); chưa diễn giải thuộc tính"
        ));
    }
    Probe::Ok(SataHealth {
        method: "IOCTL_ATA_PASS_THROUGH / SMART READ DATA (0xB0, feature 0xD0)",
        ata_status_register_hex: Some(format!("0x{status:02X}")),
        smart_attributes: attributes,
        note: "Đã đọc raw SMART; chưa ánh xạ thuộc tính tuổi thọ theo hãng.",
    })
}

fn parse_smart_attributes(buffer: &[u8]) -> Vec<SmartAttribute> {
    if buffer.len() < 362 {
        return Vec::new();
    }
    let mut attributes = Vec::new();
    for index in 0..30 {
        let start = 2 + index * 12;
        let entry = &buffer[start..start + 12];
        if entry[0] == 0 {
            continue;
        }
        let raw_hex = entry[5..11].iter().map(|b| format!("{b:02x}")).collect();
        attributes.push(SmartAttribute {
            id: entry[0],
            flags: u16::from_le_bytes([entry[1], entry[2]]),
            value: entry[3],
            worst: entry[4],
            raw_hex,
        });
    }
    attributes
}
