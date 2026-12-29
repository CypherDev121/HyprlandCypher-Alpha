//! Audio capture for the visualizer: reads the default render device peak meter
//! through WASAPI (`IAudioMeterInformation`) with raw COM vtables.
//! Falls back to `None` (silent, decaying bars) when no device is available.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use windows_sys::core::{GUID, HRESULT};
    use windows_sys::Win32::Foundation::S_OK;
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };

    type QueryFn = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
    type AddRefFn = unsafe extern "system" fn(*mut c_void) -> u32;
    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

    #[repr(C)]
    struct DeviceEnumeratorVtbl {
        query_interface: QueryFn,
        add_ref: AddRefFn,
        release: ReleaseFn,
        enum_audio_endpoints: usize,
        get_default_audio_endpoint:
            unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> HRESULT,
        get_device: usize,
        register_callback: usize,
        unregister_callback: usize,
    }

    #[repr(C)]
    struct DeviceVtbl {
        query_interface: QueryFn,
        add_ref: AddRefFn,
        release: ReleaseFn,
        activate: unsafe extern "system" fn(*mut c_void, *const GUID, u32, *mut c_void, *mut *mut c_void) -> HRESULT,
        open_property_store: usize,
        get_id: usize,
        get_state: usize,
    }

    #[repr(C)]
    struct MeterVtbl {
        query_interface: QueryFn,
        add_ref: AddRefFn,
        release: ReleaseFn,
        get_peak_value: unsafe extern "system" fn(*mut c_void, *mut f32) -> HRESULT,
        get_metering_channel_count: usize,
        get_channels_peak_values: usize,
        query_hardware_support: usize,
    }

    const CLSID_MM_DEVICE_ENUMERATOR: GUID =
        GUID { data1: 0xBCDE_0395, data2: 0xE52F, data3: 0x467C, data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E] };
    const IID_IMM_DEVICE_ENUMERATOR: GUID =
        GUID { data1: 0xA956_64D2, data2: 0x9614, data3: 0x4F35, data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6] };
    const IID_IAUDIO_METER_INFORMATION: GUID =
        GUID { data1: 0xC022_16F6, data2: 0x8C67, data3: 0x4B5B, data4: [0x9D, 0x00, 0xD0, 0x08, 0xE7, 0x3E, 0x00, 0x64] };

    const E_RENDER: u32 = 0;
    const E_CONSOLE: u32 = 0;

    /// Raw COM handle to the default render device peak meter.
    pub struct AudioMeter {
        meter: *mut c_void,
        com_initialized: bool,
    }

    // The meter is only used from the metrics thread; the raw pointer is never shared.
    unsafe impl Send for AudioMeter {}

    impl AudioMeter {
        pub fn new() -> Self {
            let mut meter_obj = Self { meter: std::ptr::null_mut(), com_initialized: false };
            unsafe {
                let hr = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
                if hr == S_OK || hr == 1 {
                    meter_obj.com_initialized = true;
                }
                let mut enumerator: *mut c_void = std::ptr::null_mut();
                let hr = CoCreateInstance(
                    &CLSID_MM_DEVICE_ENUMERATOR,
                    std::ptr::null_mut(),
                    CLSCTX_ALL,
                    &IID_IMM_DEVICE_ENUMERATOR,
                    &mut enumerator,
                );
                if hr != S_OK || enumerator.is_null() {
                    return meter_obj;
                }
                let enum_vtbl = *(enumerator as *const *const DeviceEnumeratorVtbl);
                let mut device: *mut c_void = std::ptr::null_mut();
                let hr = ((*enum_vtbl).get_default_audio_endpoint)(enumerator, E_RENDER, E_CONSOLE, &mut device);
                ((*enum_vtbl).release)(enumerator);
                if hr != S_OK || device.is_null() {
                    return meter_obj;
                }
                let dev_vtbl = *(device as *const *const DeviceVtbl);
                let mut meter: *mut c_void = std::ptr::null_mut();
                let hr = ((*dev_vtbl).activate)(
                    device,
                    &IID_IAUDIO_METER_INFORMATION,
                    CLSCTX_ALL,
                    std::ptr::null_mut(),
                    &mut meter,
                );
                ((*dev_vtbl).release)(device);
                if hr == S_OK && !meter.is_null() {
                    meter_obj.meter = meter;
                }
            }
            meter_obj
        }

        /// Current output peak level in `0.0..=1.0`, or `None` when no device is available.
        pub fn peak(&mut self) -> Option<f32> {
            if self.meter.is_null() {
                return None;
            }
            unsafe {
                let vtbl = *(self.meter as *const *const MeterVtbl);
                let mut peak: f32 = 0.0;
                let hr = ((*vtbl).get_peak_value)(self.meter, &mut peak);
                if hr == S_OK && peak.is_finite() {
                    Some(peak.clamp(0.0, 1.0))
                } else {
                    None
                }
            }
        }
    }

    impl Drop for AudioMeter {
        fn drop(&mut self) {
            if !self.meter.is_null() {
                unsafe {
                    let vtbl = *(self.meter as *const *const MeterVtbl);
                    ((*vtbl).release)(self.meter);
                }
                self.meter = std::ptr::null_mut();
            }
            if self.com_initialized {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }

}

#[cfg(windows)]
pub use imp::AudioMeter;

#[cfg(not(windows))]
pub struct AudioMeter;

#[cfg(not(windows))]
impl AudioMeter {
    pub fn new() -> Self {
        Self
    }
    pub fn peak(&mut self) -> Option<f32> {
        None
    }
}
