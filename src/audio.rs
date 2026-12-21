//! Windows Core Audio adapter. All COM objects are confined to the UI thread.
//! ABI declarations follow mmdeviceapi.h, audiopolicy.h, and audioclient.h.
#![deny(unsafe_op_in_unsafe_fn)]

use arctify::{InstallRoots, SessionAudio};
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::{self, NonNull};
use std::rc::Rc;

type Raw = *mut c_void;
type HResult = i32;
type AudioResult<T> = Result<T, String>;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const CLSID_DEVICE_ENUMERATOR: Guid = Guid(0xbcde0395, 0xe52f, 0x467c, [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e]);
const IID_DEVICE_ENUMERATOR: Guid = Guid(0xa95664d2, 0x9614, 0x4f35, [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6]);
const IID_SESSION_MANAGER2: Guid = Guid(0x77aa99a0, 0x1bd6, 0x484f, [0x8b, 0xc7, 0x2c, 0x65, 0x4c, 0x9a, 0x9b, 0x6f]);
const IID_SESSION_CONTROL2: Guid = Guid(0xbfb7ff88, 0x7239, 0x4fc9, [0x8f, 0xa2, 0x07, 0xc9, 0x50, 0xbe, 0x9c, 0x6d]);
const IID_SIMPLE_VOLUME: Guid = Guid(0x87ce5498, 0x68d6, 0x44e5, [0x92, 0x15, 0x6d, 0xa4, 0x7e, 0xf8, 0x83, 0xd8]);
const CLSCTX_INPROC_SERVER: u32 = 1;
const COINIT_APARTMENTTHREADED: u32 = 2;
const DEVICE_STATE_ACTIVE: u32 = 1;
const E_RENDER: i32 = 0;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: Raw, flags: u32) -> HResult;
    fn CoUninitialize();
    fn CoCreateInstance(clsid: *const Guid, outer: Raw, context: u32, iid: *const Guid, out: *mut Raw) -> HResult;
    fn CoTaskMemFree(memory: Raw);
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Raw;
    fn QueryFullProcessImageNameW(process: Raw, flags: u32, path: *mut u16, length: *mut u32) -> i32;
    fn CloseHandle(handle: Raw) -> i32;
}

fn check(hr: HResult, operation: &str) -> AudioResult<()> {
    if hr >= 0 {
        Ok(())
    } else {
        Err(format!("{operation}: HRESULT 0x{:08X}", hr as u32))
    }
}

pub struct ComApartment(PhantomData<Rc<()>>);

impl ComApartment {
    pub fn start() -> AudioResult<Self> {
        // CoInitializeEx returns S_FALSE if already initialized compatibly.
        check(unsafe { CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED) }, "COM initialization")?;
        Ok(Self(PhantomData))
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

// Layout of the interface's IUnknown prefix.
#[repr(C)]
struct UnknownTable {
    query: unsafe extern "system" fn(Raw, *const Guid, *mut Raw) -> HResult,
    _add_ref: unsafe extern "system" fn(Raw) -> u32,
    release: unsafe extern "system" fn(Raw) -> u32,
}

#[repr(C)]
struct DeviceEnumeratorTable {
    _base: UnknownTable,
    enum_audio_endpoints: unsafe extern "system" fn(Raw, i32, u32, *mut Raw) -> HResult,
}

#[repr(C)]
struct DeviceCollectionTable {
    _base: UnknownTable,
    get_count: unsafe extern "system" fn(Raw, *mut u32) -> HResult,
    item: unsafe extern "system" fn(Raw, u32, *mut Raw) -> HResult,
}

#[repr(C)]
struct DeviceTable {
    _base: UnknownTable,
    activate: unsafe extern "system" fn(Raw, *const Guid, u32, Raw, *mut Raw) -> HResult,
}

#[repr(C)]
struct SessionManager2Table {
    _base: UnknownTable,
    _get_audio_session_control: Raw,
    _get_simple_audio_volume: Raw,
    get_session_enumerator: unsafe extern "system" fn(Raw, *mut Raw) -> HResult,
}

#[repr(C)]
struct SessionEnumeratorTable {
    _base: UnknownTable,
    get_count: unsafe extern "system" fn(Raw, *mut i32) -> HResult,
    get_session: unsafe extern "system" fn(Raw, i32, *mut Raw) -> HResult,
}

#[repr(C)]
struct SessionControl2Table {
    _base: UnknownTable,
    // Nine inherited slots of IAudioSessionControl; not invoked by this program.
    _inherited_session_control: [Raw; 9],
    _get_session_identifier: Raw,
    get_session_instance_identifier: unsafe extern "system" fn(Raw, *mut *mut u16) -> HResult,
    get_process_id: unsafe extern "system" fn(Raw, *mut u32) -> HResult,
}

#[repr(C)]
struct SimpleVolumeTable {
    _base: UnknownTable,
    set_master_volume: unsafe extern "system" fn(Raw, f32, *const Guid) -> HResult,
    get_master_volume: unsafe extern "system" fn(Raw, *mut f32) -> HResult,
    set_mute: unsafe extern "system" fn(Raw, i32, *const Guid) -> HResult,
    get_mute: unsafe extern "system" fn(Raw, *mut i32) -> HResult,
}

/// A COM reference obtained from a successful trusted Windows API call.
/// It owns exactly one reference and is intentionally !Send and !Sync.
struct ComPtr {
    raw: NonNull<c_void>,
    _thread_bound: PhantomData<Rc<()>>,
}

impl ComPtr {
    fn from_out(hr: HResult, raw: Raw, operation: &str) -> AudioResult<Self> {
        check(hr, operation)?;
        let raw = NonNull::new(raw).ok_or_else(|| format!("{operation}: null COM pointer"))?;
        Ok(Self { raw, _thread_bound: PhantomData })
    }

    fn raw(&self) -> Raw {
        self.raw.as_ptr()
    }

    /// SAFETY: T must be the correct ABI prefix for this object's interface.
    unsafe fn table<T>(&self) -> &T {
        unsafe { &**self.raw.as_ptr().cast::<*const T>() }
    }

    fn query(&self, iid: &Guid) -> AudioResult<Self> {
        let mut out = ptr::null_mut();
        // Every COM interface shares the IUnknown prefix.
        let hr = unsafe { (self.table::<UnknownTable>().query)(self.raw(), iid, &mut out) };
        Self::from_out(hr, out, "QueryInterface")
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        unsafe { (self.table::<UnknownTable>().release)(self.raw()) };
    }
}

struct ProcessHandle(Raw);

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn process_path(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    // Only image-path query permission, never memory read or modification.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let process = ProcessHandle(handle);
    let mut path = vec![0u16; 32768];
    let mut length = path.len() as u32;
    let success = unsafe { QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut length) };
    if success == 0 || length == 0 || length as usize >= path.len() {
        return None;
    }
    String::from_utf16(&path[..length as usize]).ok()
}

fn instance_id(control: &ComPtr) -> AudioResult<String> {
    let mut text: *mut u16 = ptr::null_mut();
    let hr = unsafe {
        (control.table::<SessionControl2Table>().get_session_instance_identifier)(control.raw(), &mut text)
    };
    check(hr, "Session instance ID")?;
    if text.is_null() {
        return Err("Session instance ID missing".to_owned());
    }
    // Windows returns a COM-allocated, NUL-terminated Unicode string.
    let mut len = 0;
    unsafe {
        while *text.add(len) != 0 {
            len += 1;
        }
    }
    let value = unsafe { String::from_utf16(std::slice::from_raw_parts(text, len)) };
    unsafe { CoTaskMemFree(text.cast()) };
    let value = value.map_err(|_| "Invalid session instance ID".to_owned())?;
    if value.is_empty() {
        Err("Empty session instance ID".to_owned())
    } else {
        Ok(value)
    }
}

pub struct SpotifySession {
    id: String,
    pid: u32,
    image_path: String,
    control: ComPtr,
    volume: ComPtr,
}

impl SpotifySession {
    /// Revalidate immediately before every mutation, including restoration.
    /// Stale or reassigned sessions are never reacquired by PID.
    fn ensure_same_owner(&self) -> AudioResult<()> {
        let mut pid = 0;
        let hr = unsafe {
            (self.control.table::<SessionControl2Table>().get_process_id)(self.control.raw(), &mut pid)
        };
        if hr != 0 || pid != self.pid
            || process_path(pid).as_deref() != Some(self.image_path.as_str())
            || instance_id(&self.control)? != self.id
        {
            return Err("Session owner or instance changed; action skipped".to_owned());
        }
        Ok(())
    }
}

impl SessionAudio for SpotifySession {
    type Error = String;

    fn id(&self) -> &str {
        &self.id
    }

    fn muted(&self) -> AudioResult<bool> {
        let mut muted = 0;
        check(unsafe { (self.volume.table::<SimpleVolumeTable>().get_mute)(self.volume.raw(), &mut muted) }, "GetMute")?;
        Ok(muted != 0)
    }

    fn set_muted(&self, muted: bool) -> AudioResult<()> {
        self.ensure_same_owner()?;
        check(unsafe { (self.volume.table::<SimpleVolumeTable>().set_mute)(self.volume.raw(), if muted { 1 } else { 0 }, ptr::null()) }, "SetMute")
    }

    fn volume(&self) -> AudioResult<f32> {
        let mut level = 0.0;
        check(unsafe { (self.volume.table::<SimpleVolumeTable>().get_master_volume)(self.volume.raw(), &mut level) }, "GetMasterVolume")?;
        Ok(level)
    }

    fn set_volume(&self, volume: f32) -> AudioResult<()> {
        if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
            return Err("Invalid volume level".to_owned());
        }
        self.ensure_same_owner()?;
        check(unsafe { (self.volume.table::<SimpleVolumeTable>().set_master_volume)(self.volume.raw(), volume, ptr::null()) }, "SetMasterVolume")
    }
}

pub struct Scan {
    pub sessions: Vec<SpotifySession>,
    pub endpoints: u32,
    pub failures: usize,
}

pub fn install_roots() -> InstallRoots {
    let env_value = |name: &str| std::env::var(name).ok();
    InstallRoots {
        desktop: ["APPDATA", "LOCALAPPDATA"].into_iter().filter_map(env_value).collect(),
        program_files: ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"].into_iter().filter_map(env_value).collect(),
    }
}

pub fn scan(roots: &InstallRoots) -> AudioResult<Scan> {
    let mut raw = ptr::null_mut();
    let hr = unsafe { CoCreateInstance(&CLSID_DEVICE_ENUMERATOR, ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_DEVICE_ENUMERATOR, &mut raw) };
    let enumerator = ComPtr::from_out(hr, raw, "Audio endpoint enumerator")?;

    let mut raw = ptr::null_mut();
    let hr = unsafe { (enumerator.table::<DeviceEnumeratorTable>().enum_audio_endpoints)(enumerator.raw(), E_RENDER, DEVICE_STATE_ACTIVE, &mut raw) };
    let collection = ComPtr::from_out(hr, raw, "List playback endpoints")?;
    let mut endpoints = 0;
    check(unsafe { (collection.table::<DeviceCollectionTable>().get_count)(collection.raw(), &mut endpoints) }, "Playback endpoint count")?;
    let mut result = Scan { sessions: Vec::new(), endpoints, failures: 0 };
    for i in 0..endpoints {
        let mut raw = ptr::null_mut();
        let hr = unsafe { (collection.table::<DeviceCollectionTable>().item)(collection.raw(), i, &mut raw) };
        match ComPtr::from_out(hr, raw, "Playback endpoint") {
            Ok(device) => scan_endpoint(&device, roots, &mut result),
            Err(_) => result.failures += 1,
        }
    }
    Ok(result)
}

fn scan_endpoint(device: &ComPtr, roots: &InstallRoots, result: &mut Scan) {
    let manager_and_enumerator = (|| -> AudioResult<ComPtr> {
        let mut raw = ptr::null_mut();
        let hr = unsafe { (device.table::<DeviceTable>().activate)(device.raw(), &IID_SESSION_MANAGER2, CLSCTX_INPROC_SERVER, ptr::null_mut(), &mut raw) };
        let manager = ComPtr::from_out(hr, raw, "Audio session manager")?;
        let mut raw = ptr::null_mut();
        let hr = unsafe { (manager.table::<SessionManager2Table>().get_session_enumerator)(manager.raw(), &mut raw) };
        ComPtr::from_out(hr, raw, "Audio session enumerator")
    })();
    let Ok(enumerator) = manager_and_enumerator else {
        result.failures += 1;
        return;
    };
    let mut count = 0;
    let hr = unsafe { (enumerator.table::<SessionEnumeratorTable>().get_count)(enumerator.raw(), &mut count) };
    if hr < 0 || count < 0 {
        result.failures += 1;
        return;
    }
    for i in 0..count {
        let mut raw = ptr::null_mut();
        let hr = unsafe { (enumerator.table::<SessionEnumeratorTable>().get_session)(enumerator.raw(), i, &mut raw) };
        match ComPtr::from_out(hr, raw, "Audio session") {
            Ok(control) => match spotify_session(&control, roots) {
                Ok(Some(session)) => {
                    if !result.sessions.iter().any(|existing| existing.id == session.id) {
                        result.sessions.push(session);
                    }
                }
                Ok(None) => (),
                Err(_) => result.failures += 1,
            },
            Err(_) => result.failures += 1,
        }
    }
}

fn spotify_session(control: &ComPtr, roots: &InstallRoots) -> AudioResult<Option<SpotifySession>> {
    let control2 = control.query(&IID_SESSION_CONTROL2)?;
    let mut pid = 0;
    let hr = unsafe { (control2.table::<SessionControl2Table>().get_process_id)(control2.raw(), &mut pid) };
    // Fail closed on sessions spanning several processes or unidentified owners.
    if hr != 0 || pid == 0 {
        return Ok(None);
    }
    let Some(path) = process_path(pid) else {
        return Ok(None);
    };
    if !roots.matches_spotify(&path) {
        return Ok(None);
    }
    let id = instance_id(&control2)?;
    // Recheck the session owner immediately before acquiring volume control.
    let mut current_pid = 0;
    let hr = unsafe { (control2.table::<SessionControl2Table>().get_process_id)(control2.raw(), &mut current_pid) };
    if hr != 0 || current_pid != pid || process_path(pid).as_deref() != Some(path.as_str()) {
        return Ok(None);
    }
    let volume = control.query(&IID_SIMPLE_VOLUME)?;
    Ok(Some(SpotifySession { id, pid, image_path: path, control: control2, volume }))
}
