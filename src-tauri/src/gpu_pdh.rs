/// Vendor-independent Windows Native PDH GPU 3D Engine utilization reader.
/// Works identically across NVIDIA, AMD Radeon, and Intel Arc/iGPU with ZERO kernel drivers and ZERO DLL injection.

#[cfg(windows)]
mod win_pdh {
    use std::sync::{Mutex, OnceLock};
    use windows::core::PCWSTR;
    use windows::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
        PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    };

    struct PdhGpuState {
        query: isize,
        counter: isize,
    }

    static PDH_GPU: OnceLock<Mutex<Option<PdhGpuState>>> = OnceLock::new();

    fn init_state() -> Option<PdhGpuState> {
        unsafe {
            let mut query: isize = 0;
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }

            let path: Vec<u16> = "\\GPU Engine(*engtype_3D)\\Utilization Percentage\0"
                .encode_utf16()
                .collect();
            let mut counter: isize = 0;
            if PdhAddEnglishCounterW(query, PCWSTR(path.as_ptr()), 0, &mut counter) != 0 {
                return None;
            }

            // Prime first sample (PDH rate counters require 2 samples)
            let _ = PdhCollectQueryData(query);
            Some(PdhGpuState { query, counter })
        }
    }

    pub fn sample_gpu_3d_utilization() -> Option<f32> {
        let cell = PDH_GPU.get_or_init(|| Mutex::new(init_state()));
        let guard = cell.lock().ok()?;
        let state = guard.as_ref()?;

        unsafe {
            if PdhCollectQueryData(state.query) != 0 {
                return None;
            }

            let mut buf_size: u32 = 0;
            let mut item_count: u32 = 0;
            // First call gets required buffer size (returns PDH_MORE_DATA = 0x800007D2)
            let _ = PdhGetFormattedCounterArrayW(
                state.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                None,
            );

            if buf_size == 0 || item_count == 0 {
                return None;
            }

            let mut buffer = vec![0u8; buf_size as usize];
            let items_ptr = buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            let status = PdhGetFormattedCounterArrayW(
                state.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                Some(items_ptr),
            );

            if status != 0 {
                return None;
            }

            let slice = std::slice::from_raw_parts(items_ptr, item_count as usize);
            let mut sum = 0.0f64;
            for item in slice {
                if item.FmtValue.CStatus == 0 {
                    let v = item.FmtValue.Anonymous.doubleValue;
                    if v.is_finite() && v >= 0.0 && v <= 100.0 {
                        sum += v;
                    }
                }
            }

            Some((sum.clamp(0.0, 100.0) as f32 * 10.0).round() / 10.0)
        }
    }
}

#[cfg(windows)]
pub fn sample_universal_gpu_usage() -> Option<f32> {
    win_pdh::sample_gpu_3d_utilization()
}

#[cfg(not(windows))]
pub fn sample_universal_gpu_usage() -> Option<f32> {
    None
}
