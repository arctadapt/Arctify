use arctify::{adjust_volume, summarize, ChangeReport, InstallRoots, SessionAudio, TemporaryMute};
use std::cell::RefCell;
use std::rc::Rc;

fn roots() -> InstallRoots {
    InstallRoots {
        desktop: vec![r"C:\Users\Example\AppData\Roaming".into(), r"C:\Users\Example\AppData\Local".into()],
        program_files: vec![r"C:\Program Files".into(), r"C:\Program Files (x86)".into()],
    }
}

#[test]
fn matches_classic_installations_case_insensitively() {
    assert!(roots().matches_spotify(r"C:\Users\Example\APPDATA\ROAMING\Spotify\Spotify.EXE"));
    assert!(roots().matches_spotify(r"C:\Users\Example\AppData\Local\Spotify\Spotify.exe"));
    assert!(roots().matches_spotify(r"C:\Program Files\Spotify\Spotify.exe"));
}

#[test]
fn matches_known_store_package() {
    assert!(roots().matches_spotify(r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1.0.0.0_x64__zpdnekdrzrea0\Spotify.exe"));
}

#[test]
fn rejects_unrecognized_and_ambiguous_process_paths() {
    for path in [
        r"C:\Users\Example\Downloads\Spotify.exe",
        r"C:\Users\Example\AppData\Roaming\Spotify\Other.exe",
        r"C:\Users\Example\AppData\Roaming\Spotify\backup\Spotify.exe",
        r"C:\Users\Example\AppData\Roaming\Spotify\..\Spotify\Spotify.exe",
        r"C:\Users\Example\AppData\Roaming\Spotify\Spotify.exe\",
        r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_fake__different\Spotify.exe",
        r"C:\Program Files\WindowsApps\OtherApp\Spotify.exe",
        r"..\Spotify\Spotify.exe",
        r"\\server\Spotify\Spotify.exe",
        r"C:\",
        "",
    ] {
        assert!(!roots().matches_spotify(path), "unexpected match: {path}");
    }
}

#[derive(Debug)]
struct Values {
    muted: bool,
    volume: f32,
    fail_read: bool,
    fail_write: bool,
    mute_writes: usize,
    volume_writes: usize,
}

#[derive(Clone)]
struct Fake {
    id: String,
    values: Rc<RefCell<Values>>,
}

impl Fake {
    fn new(id: &str, muted: bool, volume: f32) -> Self {
        Self {
            id: id.to_owned(),
            values: Rc::new(RefCell::new(Values {
                muted, volume, fail_read: false, fail_write: false,
                mute_writes: 0, volume_writes: 0,
            })),
        }
    }
}

impl SessionAudio for Fake {
    type Error = ();
    fn id(&self) -> &str { &self.id }
    fn muted(&self) -> Result<bool, ()> {
        let values = self.values.borrow();
        if values.fail_read { Err(()) } else { Ok(values.muted) }
    }
    fn set_muted(&self, muted: bool) -> Result<(), ()> {
        let mut values = self.values.borrow_mut();
        if values.fail_write { return Err(()); }
        values.mute_writes += 1;
        values.muted = muted;
        Ok(())
    }
    fn volume(&self) -> Result<f32, ()> {
        let values = self.values.borrow();
        if values.fail_read { Err(()) } else { Ok(values.volume) }
    }
    fn set_volume(&self, volume: f32) -> Result<(), ()> {
        let mut values = self.values.borrow_mut();
        if values.fail_write { return Err(()); }
        values.volume_writes += 1;
        values.volume = volume;
        Ok(())
    }
}

#[test]
fn empty_scan_never_writes() {
    let mut guard = TemporaryMute::<Fake>::default();
    assert_eq!(guard.mute_current(vec![]), ChangeReport::default());
    assert_eq!(guard.restore(), ChangeReport::default());
    assert_eq!(guard.pending(), 0);
}

#[test]
fn restores_only_sessions_it_muted() {
    let audible = Fake::new("a", false, 0.51);
    let pre_muted = Fake::new("b", true, 0.72);
    let mut guard = TemporaryMute::default();
    assert_eq!(guard.mute_current(vec![audible.clone(), pre_muted.clone()]),
        ChangeReport { changed: 1, unchanged: 1, failed: 0 });
    assert!(audible.muted().unwrap());
    assert!(pre_muted.muted().unwrap());
    assert_eq!(guard.pending(), 1);
    assert_eq!(guard.restore().changed, 1);
    assert!(!audible.muted().unwrap());
    assert!(pre_muted.muted().unwrap());
    assert_eq!(pre_muted.values.borrow().mute_writes, 0);
    assert_eq!(audible.volume().unwrap(), 0.51);
}

#[test]
fn repeat_mute_does_not_duplicate_restoration() {
    let s = Fake::new("a", false, 0.5);
    let mut guard = TemporaryMute::default();
    guard.mute_current(vec![s.clone()]);
    guard.mute_current(vec![s.clone()]);
    assert_eq!(guard.pending(), 1);
    assert_eq!(s.values.borrow().mute_writes, 1);
    guard.restore();
    assert_eq!(s.values.borrow().mute_writes, 2);
}

#[test]
fn failed_mute_is_not_recorded() {
    let s = Fake::new("a", false, 0.5);
    s.values.borrow_mut().fail_write = true;
    let mut guard = TemporaryMute::default();
    assert_eq!(guard.mute_current(vec![s.clone()]).failed, 1);
    assert_eq!(guard.pending(), 0);
    assert!(!s.muted().unwrap());
}

#[test]
fn failed_restore_is_retained_for_retry() {
    let s = Fake::new("a", false, 0.5);
    let mut guard = TemporaryMute::default();
    guard.mute_current(vec![s.clone()]);
    s.values.borrow_mut().fail_write = true;
    assert_eq!(guard.restore().failed, 1);
    assert_eq!(guard.pending(), 1);
    s.values.borrow_mut().fail_write = false;
    assert_eq!(guard.restore().changed, 1);
    assert_eq!(guard.pending(), 0);
    assert!(!s.muted().unwrap());
}

#[test]
fn read_failure_skips_mutation() {
    let s = Fake::new("a", false, 0.5);
    s.values.borrow_mut().fail_read = true;
    let mut guard = TemporaryMute::default();
    assert_eq!(guard.mute_current(vec![s.clone()]).failed, 1);
    assert_eq!(s.values.borrow().mute_writes, 0);
    assert_eq!(adjust_volume(&[s.clone()], 0.1).failed, 1);
    assert_eq!(s.values.borrow().volume_writes, 0);
}

#[test]
fn external_unmute_requires_no_additional_write() {
    let s = Fake::new("a", false, 0.5);
    let mut guard = TemporaryMute::default();
    guard.mute_current(vec![s.clone()]);
    s.values.borrow_mut().muted = false;
    assert_eq!(guard.restore().unchanged, 1);
    assert_eq!(s.values.borrow().mute_writes, 1);
}

#[test]
fn dropping_guard_restores_in_normal_scope_exit() {
    let s = Fake::new("a", false, 0.5);
    {
        let mut guard = TemporaryMute::default();
        guard.mute_current(vec![s.clone()]);
        assert!(s.muted().unwrap());
    }
    assert!(!s.muted().unwrap());
}

#[test]
fn volume_clamps_and_never_changes_mute() {
    let s = Fake::new("a", true, 0.95);
    assert_eq!(adjust_volume(&[s.clone()], 0.1).changed, 1);
    assert_eq!(s.volume().unwrap(), 1.0);
    assert_eq!(adjust_volume(&[s.clone()], 0.1).unchanged, 1);
    assert_eq!(adjust_volume(&[s.clone()], -2.0).changed, 1);
    assert_eq!(s.volume().unwrap(), 0.0);
    assert!(s.muted().unwrap());
    assert_eq!(s.values.borrow().mute_writes, 0);
}

#[test]
fn invalid_volume_is_not_written() {
    let s = Fake::new("a", false, f32::NAN);
    assert_eq!(adjust_volume(&[s.clone()], 0.1).failed, 1);
    assert_eq!(adjust_volume(&[s.clone()], f32::INFINITY).failed, 1);
    assert_eq!(s.values.borrow().volume_writes, 0);
}

#[test]
fn summary_keeps_unknown_and_inconsistent_state_visible() {
    let a = Fake::new("a", true, 0.25);
    let b = Fake::new("b", false, 0.75);
    let c = Fake::new("c", false, 0.2);
    c.values.borrow_mut().fail_read = true;
    let info = summarize(&[a, b, c]);
    assert_eq!(info.count, 3);
    assert_eq!(info.muted, 1);
    assert_eq!(info.mute_unknown, 1);
    assert_eq!(info.average_volume, Some(50));
    assert_eq!(summarize::<Fake>(&[]).average_volume, None);
}
