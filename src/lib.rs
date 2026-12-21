//! Pure, platform-independent policy and state management.
#![forbid(unsafe_code)]

/// Installation paths are a conservative matching rule, not signature verification.
#[derive(Debug, Default)]
pub struct InstallRoots {
    pub desktop: Vec<String>,
    pub program_files: Vec<String>,
}

fn normalized_absolute(path: &str) -> Option<String> {
    let path = path.replace('/', "\\").to_lowercase();
    let bytes = path.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || &bytes[1..3] != b":\\" {
        return None;
    }
    let path = path.as_str();
    if path.len() <= 3 {
        return None;
    }
    if path[3..].split('\\').any(|part| {
        part.is_empty() || part == "." || part == ".." || part.contains(':')
            || part.ends_with('.') || part.ends_with(' ') || part.contains('\0')
    }) {
        return None;
    }
    Some(path.to_owned())
}

impl InstallRoots {
    /// Accept only the expected executable at known desktop and Store locations.
    /// Unknown paths are deliberately skipped; no process memory is accessed.
    pub fn matches_spotify(&self, executable: &str) -> bool {
        let Some(path) = normalized_absolute(executable) else {
            return false;
        };
        for root in self.desktop.iter().chain(&self.program_files) {
            if let Some(root) = normalized_absolute(root.trim_end_matches(['\\', '/'])) {
                if path == format!(r"{}\spotify\spotify.exe", root) {
                    return true;
                }
            }
        }
        for root in &self.program_files {
            let Some(root) = normalized_absolute(root.trim_end_matches(['\\', '/'])) else {
                continue;
            };
            let prefix = format!(r"{}\windowsapps\", root);
            let Some(rest) = path.strip_prefix(prefix.as_str()) else {
                continue;
            };
            let Some((package, executable)) = rest.split_once('\\') else {
                continue;
            };
            if package.starts_with("spotifyab.spotifymusic_")
                && package.ends_with("__zpdnekdrzrea0")
                && executable == "spotify.exe"
            {
                return true;
            }
        }
        false
    }
}

/// No network access or account data is needed by a session backend.
pub trait SessionAudio {
    type Error;
    fn id(&self) -> &str;
    fn muted(&self) -> Result<bool, Self::Error>;
    fn set_muted(&self, muted: bool) -> Result<(), Self::Error>;
    fn volume(&self) -> Result<f32, Self::Error>;
    fn set_volume(&self, volume: f32) -> Result<(), Self::Error>;
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ChangeReport {
    pub changed: usize,
    pub unchanged: usize,
    pub failed: usize,
}

/// Owns handles only for sessions that Arctify changed from audible to muted.
/// It never records a session that was already muted by the user.
pub struct TemporaryMute<S: SessionAudio> {
    held: Vec<S>,
}

impl<S: SessionAudio> Default for TemporaryMute<S> {
    fn default() -> Self {
        Self { held: Vec::new() }
    }
}

impl<S: SessionAudio> TemporaryMute<S> {
    pub fn pending(&self) -> usize {
        self.held.len()
    }

    pub fn mute_current(&mut self, sessions: Vec<S>) -> ChangeReport {
        let mut result = ChangeReport::default();
        for session in sessions {
            match session.muted() {
                Ok(true) => result.unchanged += 1,
                Ok(false) => {
                    if session.set_muted(true).is_ok() {
                        result.changed += 1;
                        if let Some(existing) = self
                            .held
                            .iter_mut()
                            .find(|existing| existing.id() == session.id())
                        {
                            *existing = session;
                        } else {
                            self.held.push(session);
                        }
                    } else {
                        result.failed += 1;
                    }
                }
                Err(_) => result.failed += 1,
            }
        }
        result
    }

    pub fn restore(&mut self) -> ChangeReport {
        let mut result = ChangeReport::default();
        let previous = std::mem::take(&mut self.held);
        for session in previous {
            match session.muted() {
                Ok(false) => result.unchanged += 1,
                Ok(true) => {
                    if session.set_muted(false).is_ok() {
                        result.changed += 1;
                    } else {
                        result.failed += 1;
                        self.held.push(session);
                    }
                }
                Err(_) => {
                    result.failed += 1;
                    self.held.push(session);
                }
            }
        }
        result
    }
}

impl<S: SessionAudio> Drop for TemporaryMute<S> {
    fn drop(&mut self) {
        // Best effort only. The UI explicitly reports failures on normal close.
        let _ = self.restore();
    }
}

pub fn adjust_volume<S: SessionAudio>(sessions: &[S], step: f32) -> ChangeReport {
    let mut report = ChangeReport::default();
    if !step.is_finite() {
        report.failed = sessions.len();
        return report;
    }
    for session in sessions {
        match session.volume() {
            Ok(level) if level.is_finite() && (0.0..=1.0).contains(&level) => {
                let next = (level + step).clamp(0.0, 1.0);
                if (level - next).abs() <= f32::EPSILON {
                    report.unchanged += 1;
                } else if session.set_volume(next).is_ok() {
                    report.changed += 1;
                } else {
                    report.failed += 1;
                }
            }
            _ => report.failed += 1,
        }
    }
    report
}

#[derive(Debug, Default)]
pub struct Summary {
    pub count: usize,
    pub muted: usize,
    pub mute_unknown: usize,
    pub average_volume: Option<u32>,
}

pub fn summarize<S: SessionAudio>(sessions: &[S]) -> Summary {
    let mut summary = Summary {
        count: sessions.len(),
        ..Summary::default()
    };
    let mut total = 0.0;
    let mut known = 0;
    for session in sessions {
        match session.muted() {
            Ok(true) => summary.muted += 1,
            Ok(false) => (),
            Err(_) => summary.mute_unknown += 1,
        }
        if let Ok(level) = session.volume() {
            if level.is_finite() && (0.0..=1.0).contains(&level) {
                total += level;
                known += 1;
            }
        }
    }
    if known > 0 {
        summary.average_volume = Some((100.0 * total / known as f32).round() as u32);
    }
    summary
}
