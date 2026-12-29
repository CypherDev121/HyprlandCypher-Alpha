//! System metrics: CPU, RAM, battery, network, GPU, temperature and audio bands.
//! Uses Win32 APIs only (no WMI, no PowerShell) to keep CPU/RAM cost low.

use crate::types::{BatteryMetrics, Metrics, NetMetrics, RamMetrics};

pub const AUDIO_BANDS: usize = 48;

/// Stateful sampler, owned by the metrics thread of the daemon.
pub struct MetricsCollector {
    #[cfg(windows)]
    cpu: win_metrics::CpuSampler,
    #[cfg(windows)]
    net: win_metrics::NetSampler,
    #[cfg(windows)]
    pdh: win_metrics::PdhSampler,
    #[cfg(windows)]
    audio: crate::audio::AudioMeter,
    bands: Vec<f32>,
    tick: u64,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            cpu: win_metrics::CpuSampler::new(),
            #[cfg(windows)]
            net: win_metrics::NetSampler::new(),
            #[cfg(windows)]
            pdh: win_metrics::PdhSampler::new(),
            #[cfg(windows)]
            audio: crate::audio::AudioMeter::new(),
            bands: vec![0.0; AUDIO_BANDS],
            tick: 0,
        }
    }

    /// Sample everything once. `sensitivity` scales the audio visualizer.
    pub fn sample(&mut self, sensitivity: f32, include_audio: bool) -> Metrics {
        self.tick = self.tick.wrapping_add(1);
        #[cfg(windows)]
        {
            let cpu = self.cpu.sample();
            let ram = win_metrics::ram();
            let battery = win_metrics::battery();
            let (rx, tx) = self.net.sample();
            let (gpu, temp) = self.pdh.sample();
            let peak = if include_audio { self.audio.peak() } else { None };
            self.bands = update_bands(&self.bands, peak, sensitivity, self.tick);
            Metrics {
                cpu,
                ram,
                gpu,
                temp_c: temp,
                battery,
                net: NetMetrics { rx_kbps: rx, tx_kbps: tx },
                audio_bands: self.bands.clone(),
                timestamp: chrono::Utc::now().timestamp(),
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (sensitivity, include_audio);
            self.tick = 0;
            Metrics::default()
        }
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Turn the audio peak into 48 smooth bands. Peak is real (WASAPI loopback meter);
/// band shaping uses fixed, slowly moving weights so the Cava-style bars look alive.
pub fn update_bands(prev: &[f32], peak: Option<f32>, sensitivity: f32, tick: u64) -> Vec<f32> {
    let mut out = vec![0.0f32; AUDIO_BANDS];
    let level = peak.map(|p| (p.clamp(0.0, 1.0) * sensitivity.clamp(0.2, 5.0)).min(1.0));
    for i in 0..AUDIO_BANDS {
        let x = i as f32 / (AUDIO_BANDS - 1) as f32;
        // Bell-ish spectrum: stronger in the low-mid range, tapering toward the treble.
        let shape = (1.0 - (x - 0.3).abs() * 1.15).clamp(0.15, 1.0);
        // Deterministic, slowly moving ripple per band.
        let phase = (tick % 360) as f32 * 0.05 + i as f32 * 0.7;
        let ripple = 0.72 + 0.28 * phase.sin().abs();
        let target = match level {
            Some(l) => l * shape * ripple,
            None => 0.0,
        };
        let previous = prev.get(i).copied().unwrap_or(0.0);
        let value = if target > previous {
            previous + (target - previous) * 0.55
        } else {
            previous * 0.82
        };
        out[i] = (value * 1000.0).round() / 1000.0;
    }
    out
}

#[cfg(windows)]
mod win_metrics {
    use super::*;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{FILETIME, WIN32_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2, IF_TYPE_SOFTWARE_LOOPBACK};
    use windows_sys::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
        PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;

    fn filetime_to_u64(ft: &FILETIME) -> u64 {
        ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
    }

    pub struct CpuSampler {
        prev_idle: u64,
        prev_total: u64,
    }

    impl CpuSampler {
        pub fn new() -> Self {
            let mut s = Self { prev_idle: 0, prev_total: 0 };
            let _ = s.sample();
            s
        }

        /// CPU usage in percent since the previous call.
        pub fn sample(&mut self) -> f32 {
            let (mut idle, mut kernel, mut user) =
                (FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }, FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }, FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 });
            let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0;
            if !ok {
                return 0.0;
            }
            let idle = filetime_to_u64(&idle);
            let total = filetime_to_u64(&kernel) + filetime_to_u64(&user);
            let result = if self.prev_total == 0 || total <= self.prev_total {
                0.0
            } else {
                let idle_delta = idle.saturating_sub(self.prev_idle);
                let total_delta = total - self.prev_total;
                let busy = total_delta.saturating_sub(idle_delta) as f64 / total_delta as f64;
                (busy * 100.0).clamp(0.0, 100.0) as f32
            };
            self.prev_idle = idle;
            self.prev_total = total;
            result
        }
    }

    pub fn ram() -> RamMetrics {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            dwMemoryLoad: 0,
            ullTotalPhys: 0,
            ullAvailPhys: 0,
            ullTotalPageFile: 0,
            ullAvailPageFile: 0,
            ullTotalVirtual: 0,
            ullAvailVirtual: 0,
            ullAvailExtendedVirtual: 0,
        };
        let ok = unsafe { GlobalMemoryStatusEx(&mut mem) } != 0;
        if !ok || mem.ullTotalPhys == 0 {
            return RamMetrics { used_mb: 0, total_mb: 0, percent: 0.0 };
        }
        let total_mb = mem.ullTotalPhys / (1024 * 1024);
        let used_mb = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys) / (1024 * 1024);
        let percent = (used_mb as f32 / total_mb as f32 * 100.0).clamp(0.0, 100.0);
        RamMetrics { used_mb, total_mb, percent }
    }

    pub fn battery() -> Option<BatteryMetrics> {
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        let ok = unsafe { GetSystemPowerStatus(&mut status) } != 0;
        if !ok || status.BatteryLifePercent == 255 {
            return None;
        }
        let charging = status.ACLineStatus == 1 || (status.BatteryFlag & 8) != 0;
        Some(BatteryMetrics { percent: status.BatteryLifePercent.min(100), charging })
    }

    pub struct NetSampler {
        prev: Option<(u64, u64, std::time::Instant)>,
    }

    impl NetSampler {
        pub fn new() -> Self {
            Self { prev: None }
        }

        /// Returns `(rx_kbps, tx_kbps)` since the previous call.
        pub fn sample(&mut self) -> (f32, f32) {
            let (rx, tx) = read_octets();
            let now = std::time::Instant::now();
            let result = match self.prev {
                Some((p_rx, p_tx, p_time)) => {
                    let dt = now.duration_since(p_time).as_secs_f32().max(0.05);
                    let rx_kbps = rx.saturating_sub(p_rx) as f32 * 8.0 / 1000.0 / dt;
                    let tx_kbps = tx.saturating_sub(p_tx) as f32 * 8.0 / 1000.0 / dt;
                    (rx_kbps, tx_kbps)
                }
                None => (0.0, 0.0),
            };
            self.prev = Some((rx, tx, now));
            result
        }
    }

    fn read_octets() -> (u64, u64) {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let err: WIN32_ERROR = unsafe { GetIfTable2(&mut table) };
        if err != 0 || table.is_null() {
            return (0, 0);
        }
        let mut rx = 0u64;
        let mut tx = 0u64;
        unsafe {
            let count = (*table).NumEntries as usize;
            let rows = (*table).Table.as_ptr();
            for i in 0..count {
                let row = &*rows.add(i);
                if row.OperStatus != IfOperStatusUp || row.Type == IF_TYPE_SOFTWARE_LOOPBACK {
                    continue;
                }
                rx = rx.saturating_add(row.InOctets);
                tx = tx.saturating_add(row.OutOctets);
            }
            FreeMibTable(table as *const c_void);
        }
        (rx, tx)
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct PdhCounter {
        query: PDH_HQUERY,
        counter: PDH_HCOUNTER,
        kind: PdhKind,
    }

    enum PdhKind {
        Gpu,
        Temperature,
    }

    pub struct PdhSampler {
        counters: Vec<PdhCounter>,
    }

    impl PdhSampler {
        pub fn new() -> Self {
            let mut counters = Vec::new();
            let specs: [(PdhKind, &str); 2] = [
                (PdhKind::Gpu, "\\GPU Engine(*)\\Utilization Percentage"),
                (PdhKind::Temperature, "\\Thermal Zone Information(*)\\Temperature"),
            ];
            for (kind, path) in specs {
                let mut query: PDH_HQUERY = std::ptr::null_mut();
                let status = unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) };
                if status != 0 {
                    continue;
                }
                let wpath = wide(path);
                let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
                let status = unsafe { PdhAddEnglishCounterW(query, wpath.as_ptr(), 0, &mut counter) };
                if status != 0 {
                    unsafe {
                        PdhCloseQuery(query);
                    }
                    continue;
                }
                unsafe {
                    PdhCollectQueryData(query);
                }
                counters.push(PdhCounter { query, counter, kind });
            }
            Self { counters }
        }

        /// Returns `(gpu_percent, temp_celsius)` when the performance counters are available.
        pub fn sample(&mut self) -> (Option<f32>, Option<f32>) {
            let mut gpu: Option<f32> = None;
            let mut temp: Option<f32> = None;
            for c in &self.counters {
                let status = unsafe { PdhCollectQueryData(c.query) };
                if status != 0 {
                    continue;
                }
                let items = read_counter_array(c.counter);
                match c.kind {
                    PdhKind::Gpu => {
                        if !items.is_empty() {
                            let sum: f32 = items.iter().sum();
                            gpu = Some(sum.clamp(0.0, 100.0));
                        }
                    }
                    PdhKind::Temperature => {
                        // Thermal Zone Information reports temperatures in Kelvin.
                        let valid: Vec<f32> = items.into_iter().filter(|t| *t > 200.0 && *t < 400.0).collect();
                        if !valid.is_empty() {
                            let avg = valid.iter().sum::<f32>() / valid.len() as f32;
                            temp = Some(((avg - 273.15) * 10.0).round() / 10.0);
                        }
                    }
                }
            }
            (gpu, temp)
        }
    }

    impl Drop for PdhSampler {
        fn drop(&mut self) {
            for c in &self.counters {
                unsafe {
                    PdhCloseQuery(c.query);
                }
            }
        }
    }

    fn read_counter_array(counter: PDH_HCOUNTER) -> Vec<f32> {
        let mut size: u32 = 0;
        let mut count: u32 = 0;
        let status = unsafe {
            PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, std::ptr::null_mut())
        };
        if status != PDH_MORE_DATA || size == 0 || count == 0 || count > 4096 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; size as usize];
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W,
            )
        };
        if status != 0 {
            return Vec::new();
        }
        let items = buffer.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W;
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let item = unsafe { &*items.add(i) };
            // CStatus 0 == PDH_CSTATUS_VALID_DATA
            if item.FmtValue.CStatus == 0 {
                let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                if value.is_finite() {
                    out.push(value as f32);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_decay_without_audio() {
        let prev = vec![0.8f32; AUDIO_BANDS];
        let next = update_bands(&prev, None, 1.4, 1);
        assert_eq!(next.len(), AUDIO_BANDS);
        assert!(next.iter().all(|v| *v < 0.8));
    }

    #[test]
    fn bands_rise_with_peak_and_stay_in_range() {
        let prev = vec![0.0f32; AUDIO_BANDS];
        let next = update_bands(&prev, Some(0.9), 4.0, 5);
        assert!(next.iter().any(|v| *v > 0.1));
        assert!(next.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn bands_are_bounded_for_extreme_sensitivity() {
        let prev = vec![1.0f32; AUDIO_BANDS];
        let next = update_bands(&prev, Some(5.0), 100.0, 10);
        assert!(next.iter().all(|v| (0.0..=1.0).contains(v)));
    }
}
