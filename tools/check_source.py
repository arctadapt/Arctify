"""Conservative source inventory and configuration checks. Not a malware scanner."""
from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]
manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
assert manifest.get("dependencies") == {}, "unexpected dependencies"
assert "build-dependencies" not in manifest and "dev-dependencies" not in manifest
assert manifest["package"]["publish"] is False
assert lock["version"] == 4
assert lock["package"] == [{"name": "arctify", "version": "0.1.0"}]
assert not (ROOT / "build.rs").exists()

source_files = sorted((ROOT / "src").glob("*.rs"))
assert {p.name for p in source_files} == {"lib.rs", "main.rs", "audio.rs", "ui.rs"}
code = "\n".join(p.read_text(encoding="utf-8") for p in source_files)
blocked_patterns = [
    r"\bstd::net\b", r"\bstd::process::Command\b", r"\breqwest\b",
    r"\bTcpStream\b", r"\bUdpSocket\b", r"\bCreateProcessW\b",
    r"\bShellExecuteW\b", r"\bWriteProcessMemory\b", r"\bReadProcessMemory\b",
    r"\bCreateRemoteThread\b", r"\bVirtualAllocEx\b", r"\bRegSetValueExW\b",
    r"\bWinHttpSendRequest\b", r"\bInternetOpenW\b", r"\bAdd-MpPreference\b",
    r"\bPROCESS_ALL_ACCESS\b", r"\bstd::fs\b",
]
for pattern in blocked_patterns:
    assert not re.search(pattern, code), f"unexpected source pattern: {pattern}"

assert 'OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)' in code
assert 'const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;' in code
assert 'DEVICE_STATE_ACTIVE, &mut raw' in code
assert 'E_RENDER, DEVICE_STATE_ACTIVE' in code
assert 'matches_spotify(&path)' in code
assert '#![forbid(unsafe_code)]' in (ROOT / "src/lib.rs").read_text()
assert 'SetMute' in code and 'SetMasterVolume' in code
assert sum(1 for line in (ROOT / "tests/policy.rs").read_text().splitlines()
           if line.strip() == "#[test]") == 14
assert not list(ROOT.glob("**/*.exe")) or (ROOT / "target").is_dir()
print("PASS: source inventory, empty dependency set, lockfile, restricted process-query flags,")
print("      expected Core Audio adapter, no selected prohibited APIs, 14 test declarations.")
print("NOTE: This does not compile/test Rust, inspect runtime behavior, or prove safety.")
