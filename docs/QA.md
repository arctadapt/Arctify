# Verification plan — 0.1.0

## Automated

Run these on a Windows developer workstation that already has the toolchain:

```powershell
cargo test --offline --locked
cargo check --all-targets --offline --locked
cargo build --release --offline --locked
Get-FileHash .\target\release\arctify.exe -Algorithm SHA256
```

The included 14 tests use a fictional audio backend and check install-path
matching, mute ownership, repeated mute, empty scans, failed writes, retries,
read failure, external unmute, guard drop, volume clamping, invalid values and
summary state. They do not operate on real Spotify or the OS audio mixer.

Optionally check the source-only package using an already installed Python 3.11+:

```powershell
python tools/check_source.py
```

## Manual QA — requires Windows

Start with Microsoft Defender enabled and a trusted, clean official Spotify
installation. Use a normal standard-user account. A second audio application,
such as Windows system audio or another local media player, helps test isolation.

| ID | Scenario | Expected |
|---|---|---|
| W01 | Open app without Spotify playback | Clear no-match status; mute/volume controls disabled |
| W02 | Start Spotify; click Refresh | Recognized session; volume shown; controls available |
| W03 | Play another application, then temporary mute Spotify | Spotify muted; other application and master output unaffected |
| W04 | Spotify already muted by Windows mixer before app mute | Restore does not unmute it |
| W05 | Mute twice | No duplicate restore ownership; restore returns to audible |
| W06 | Mute and close app normally | Sound restores or prompt reports failure |
| W07 | Adjust volume at min/max | Value stays within 0–100%; mute flag does not change |
| W08 | Route Spotify to another active output and refresh | Recognized shared-mode session when supported |
| W09 | Terminate or restart Spotify during temporary mute | Restore may fail; app reports it and offers retry/close; manual mixer fallback works |
| W10 | Open multiple audio applications | Only recognized Spotify sessions targeted |
| W11 | Launch second Arctify instance | Second instance exits with a message |
| W12 | Unrecognized Spotify installation path | No match; no unrelated session mutated |
| W13 | Temporarily disable networking (without changing security settings) | App remains usable for existing audio sessions; no network requirement |
| W14 | Review build binary with Defender | No changes to Defender settings; any detection must be investigated before use |
| W15 | Keyboard and high DPI | Buttons accessible via keyboard; labels not clipped at Windows scaling |
| W16 | Inspect source and OS changes | No account access, external downloads, Spotify binary modifications or persistence |
| W17 | Force-terminate app during mute, then use Windows mixer | App does not auto-start; manual sound recovery possible |

Record the result of each test as PASS, FAIL or SKIP and the reason. Do not call
this a production-ready release until Windows compilation and manual QA pass.

## Current results

- Source was written and read back; GitHub Actions will run compilation and unit tests on Windows. See the workflow logs for their actual results.
- Core Audio GUIDs and vtable method order reviewed against Microsoft binding source.
- Static project validation: PASS (source inventory, empty dependency map, lockfile, restricted process query, selected API checks and 14 test declarations).
- Rust compilation, Rust tests, executable generation, native visual verification
  and tests of Spotify/Core Audio interactions **remain unverified** in this
  environment because the Rust toolchain and the Windows runtime are unavailable.
