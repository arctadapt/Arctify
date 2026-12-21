# Security model and limitations

## Design

Arctify is an independent local playback-volume companion. Its only intended
changes are the mute flag and volume level of matching Windows audio sessions.
It is not a malware scanner, login manager, modified Spotify client, ad blocker,
or guarantee of account safety.

| Capability | Design choice |
|---|---|
| Account access | None; no OAuth, passwords, tokens, cookies or browser profile |
| Network | No application networking code; no update downloader or telemetry |
| Build | Rust standard library and OS libraries only; no external Cargo dependencies |
| Process access | Query-limited process handle to read image path, then close it |
| Audio | Windows playback session interfaces; no audio capture or stream inspection |
| System settings | No Defender, registry, proxy, hosts, service, startup or task modification |
| Spotify binaries | None installed, copied, patched, launched or signed by Arctify |
| UI | Native Win32 controls; volume/mute changes only on explicit user action or attempted restoration |
| Persistent storage | No application config, history, logs, credentials or startup hook |
| Identity | Conservative expected-path matching; not proof of publisher identity |
| Failure behavior | Unknown process paths or identity are skipped; session errors are reported or skipped conservatively |

Arctify never calls a browser, reads a Spotify file or accesses its memory.
Process metadata is obtained via the documented image-path query API for
each audio session as necessary. It is held in memory and does not appear in the
UI; the UI displays only aggregate audio-session state. The application relies on
Windows audio and COM system components.

The application only recognizes classic Spotify installations under the current
user's AppData/LocalAppData, common Program Files directories, and the known
Spotify Microsoft Store package naming pattern. A nonstandard install may not be
recognized. This is not Authenticode verification; a binary placed in a matching
path is not thereby trustworthy. The OS and installed Spotify must already be
trusted. No privilege elevation is requested.

## Restore semantics

A temporary mute is a best-effort reversible operation. Only sessions changed
from audible to muted by the app are tracked. Their original mute state is
recovered by attempting to clear mute on the original COM session handles.
A mute request on a session already muted does not claim ownership. On close,
the application retries pending restoration and warns if it fails. Failed
restoration is retained for retry while the application remains open.

Mute state can persist in the OS mixer. A force-quit, crash, session invalidation,
restart, system shutdown, or simultaneous volume-mixer changes may prevent
accurate restoration. If an external tool/user changes the mute state while a
temporary mute is active, Arctify cannot reliably distinguish the intention.
It does not force a continuous mute or attempt to reacquire a different session
by PID for restoration. Restore manually through the Windows Volume Mixer if
necessary. Manual volume adjustments are intended to persist.

## Windows API references

The following are Microsoft documentation for the OS interfaces used:

- https://learn.microsoft.com/en-us/windows/win32/coreaudio/mmdevice-api
- https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-enumaudioendpoints
- https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-getsessionenumerator
- https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getsessioninstanceidentifier
- https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid
- https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-isimpleaudiovolume-setmute
- https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-isimpleaudiovolume-setmastervolume
- https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew

The manually declared Core Audio interface GUIDs and called vtable prefix layouts
were checked against Microsoft's generated Windows Rust bindings
(`microsoft/windows-rs`, file
`crates/libs/windows/src/Windows/Win32/Media/Audio/mod.rs`, Git blob
`f7acee916c4e90a96e7d884d676e72169976b669`).
This review does not replace Rust compilation or ABI integration testing on Windows.

## Non-goals

- No ad recognition, filtering, skipping, injection or other service modification.
- No network filtering, source code downloads or external installer execution.
- No automatic playback interference, system-wide mute, audio capture or elevated access.
- No mechanism to hide from or bypass endpoint security.
- No claim that the user's prior suspicious Spotify activity was caused by a particular project.

## Review status

Source package only: no binary or Windows integration test was performed here.
The manual FFI boundary is a residual engineering risk, despite checking interface
layouts and using COM reference ownership. Test on a clean Windows machine,
including with another audio app playing, before relying on it. A future release
may use an audited generated Windows binding dependency to reduce manual FFI.
