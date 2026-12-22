#!/usr/bin/env python3
"""Read-only source indicator review. Never executes or modifies inputs."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import sys
import zipfile

MAX_FILES = 2000
MAX_FILE_BYTES = 2 * 1024 * 1024
MAX_TOTAL_BYTES = 32 * 1024 * 1024
MAX_REPORTED_LINES = 30
CODE_EXTENSIONS = {".ps1", ".psm1", ".psd1", ".bat", ".cmd", ".js", ".mjs", ".cjs", ".ts", ".json", ".yml", ".yaml", ".py", ".rs", ".sh", ".css", ".html", ".xml", ".toml", ".ini"}
CODE_NAMES = {"makefile", "dockerfile"}
NESTED_EXTENSIONS = {".zip", ".spa", ".7z", ".rar", ".exe", ".dll", ".msi", ".jar", ".wasm", ".bin"}
SKIP_DIRS = {".git", ".hg", ".svn", "node_modules", "target", "__pycache__"}
TEXT_ENCODINGS = ("utf-8-sig",)

@dataclass(frozen=True)
class Rule:
    id: str
    severity: str
    description: str
    expression: re.Pattern

def rule(id: str, severity: str, description: str, pattern: str) -> Rule:
    return Rule(id, severity, description, re.compile(pattern, re.IGNORECASE))

RULES = (
    rule("AV-001", "high", "Possible change to endpoint-security exclusions or preferences.",
         r"\b(?:Add-MpPreference|Set-MpPreference|DisableRealtimeMonitoring|ExclusionPath|ExclusionProcess)\b"),
    rule("EXEC-001", "high", "Dynamic evaluation of text as executable code.",
         r"\b(?:Invoke-Expression|iex)\b|(?<![\w.])eval\s*\("),
    rule("NET-001", "review", "Network request/download API; inspect trust and payload.",
         r"\b(?:Invoke-WebRequest|Invoke-RestMethod|DownloadString|DownloadFile|WebClient|curl|wget)\b|\bfetch\s*\("),
    rule("AUTH-001", "high", "Authentication/session data reference; inspect access and destination.",
         r"\bBearer\b|\bAuthorization\b|\b(?:access[_-]?token|refresh[_-]?token|document\.cookie|session[_-]?cookie)\b"),
    rule("AUTH-002", "high", "Possible interception or wrapping of request APIs.",
         r"\b(?:window|globalThis)\.fetch\s*=|\bXMLHttpRequest\.prototype\b"),
    rule("DATA-001", "review", "External telemetry or hosted endpoint reference; inspect consent and payload.",
         r"\btelemetry\b|\b[\w.-]+\.workers\.dev\b|\b[\w.-]+\.vercel\.app\b|\bforms\.gle\b|\bdocs\.google\.com/forms\b"),
    rule("INTEGRITY-001", "high", "Signature-removal or integrity-check modification indicator.",
         r"\b(?:remove|strip|delete)[_ -]?(?:digital[_ -]?)?(?:signature|authenticode)\b|\b(?:disable|bypass)[_ -]?(?:integrity|signature)[_ -]?(?:check|verification)?\b"),
    rule("SUPPLY-001", "review", "Mutable GitHub branch or tag download; compare against a fixed revision.",
         r"\braw\.githubusercontent\.com/[^/\s]+/[^/\s]+/(?:refs/heads/)?(?:main|master|latest)/"),
    rule("PROCESS-001", "review", "Process launch reference; inspect provenance of launched program.",
         r"\b(?:Start-Process|Process\.Start|CreateProcessW|ShellExecuteW)\b"),
    rule("LOGIN-001", "high", "Replacement login archive reference; review against the vendor release.",
         r"\blogin\.spa\b"),
)

def category(path: str) -> str:
    p = PurePosixPath(path)
    if p.suffix.lower() in CODE_EXTENSIONS or p.name.lower() in CODE_NAMES:
        return "text"
    if p.suffix.lower() in NESTED_EXTENSIONS:
        return "opaque"
    return "other"

def link_like(s: os.stat_result) -> bool:
    return stat.S_ISLNK(s.st_mode) or bool(
        getattr(s, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)
    )

def decode_text(data: bytes) -> str:
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16")
    text = data.decode("utf-8-sig")
    if "\0" in text:
        raise UnicodeError("binary or unsupported text encoding")
    return text

class Review:
    def __init__(self) -> None:
        self.findings: list[dict] = []
        self.issues: list[dict] = []
        self.scanned_files = 0
        self.other_files = 0
        self.total_bytes = 0
        self.entries_seen = 0

    def issue(self, path: str, reason: str) -> None:
        self.issues.append({"file": path, "reason": reason})

    def examine(self, name: str, size: int, read_bytes) -> None:
        self.entries_seen += 1
        if self.entries_seen > MAX_FILES:
            raise ValueError("entry limit reached")
        kind = category(name)
        if kind == "opaque":
            self.issue(name, "opaque binary/archive not inspected")
            return
        if kind != "text":
            self.other_files += 1
            return
        if size > MAX_FILE_BYTES or self.total_bytes + size > MAX_TOTAL_BYTES:
            self.issue(name, "source size limit exceeded")
            return
        try:
            data = read_bytes()
            if len(data) != size or len(data) > MAX_FILE_BYTES:
                self.issue(name, "file size changed or exceeded limit")
                return
            self.total_bytes += len(data)
            text = decode_text(data)
        except (OSError, UnicodeError, RuntimeError, zipfile.BadZipFile, NotImplementedError):
            self.issue(name, "unreadable or unsupported source")
            return

        self.scanned_files += 1
        for item in RULES:
            count = 0
            lines = []
            for no, line in enumerate(text.splitlines(), 1):
                if item.expression.search(line):
                    count += 1
                    if len(lines) < MAX_REPORTED_LINES:
                        lines.append(no)
            if count:
                self.findings.append({
                    "file": name, "rule": item.id, "severity": item.severity,
                    "description": item.description, "line_count": count, "lines": lines,
                })

    def summarize(self) -> dict:
        findings = sorted(self.findings, key=lambda x: (x["file"], x["rule"]))
        issues = sorted(self.issues, key=lambda x: (x["file"], x["reason"]))
        return {
            "scanned_source_files": self.scanned_files,
            "unscanned_other_files": self.other_files,
            "review_complete_for_supported_text": not bool(issues),
            "indicator_groups": len(findings),
            "high_indicator_groups": sum(x["severity"] == "high" for x in findings),
            "matching_lines_by_rule": sum(x["line_count"] for x in findings),
            "findings": findings,
            "coverage_issues": issues,
            "limitation": "Pattern-based static review only. No verdict of safety or maliciousness.",
        }

def scan_dir(root: Path, review: Review) -> None:
    def onerror(_error):
        review.issue(".", "directory traversal failure")

    for directory, dirs, files in os.walk(root, followlinks=False, onerror=onerror):
        base = Path(directory)
        safe_dirs = []
        for d in sorted(dirs):
            if d in SKIP_DIRS:
                continue
            p = base / d
            try:
                if link_like(p.lstat()):
                    review.issue(p.relative_to(root).as_posix(), "directory link not followed")
                else:
                    safe_dirs.append(d)
            except OSError:
                review.issue(p.relative_to(root).as_posix(), "directory metadata unavailable")
        dirs[:] = safe_dirs

        for filename in sorted(files):
            p = base / filename
            name = p.relative_to(root).as_posix()
            try:
                info = p.lstat()
                if link_like(info) or not stat.S_ISREG(info.st_mode):
                    review.issue(name, "nonregular file not followed")
                    continue
                def read():
                    # Bounded and read-only. Review a stable local copy, not a mutable live tree.
                    with p.open("rb") as f:
                        return f.read(MAX_FILE_BYTES + 1)
                review.examine(name, info.st_size, read)
            except OSError:
                review.issue(name, "file metadata unavailable")

def safe_zip_name(name: str) -> bool:
    parts = name.split("/")
    return (
        bool(name) and not name.startswith("/") and "\\" not in name
        and not any(p in {"", ".", ".."} or ":" in p for p in parts)
    )

def scan_zip(path: Path, review: Review) -> None:
    with zipfile.ZipFile(path) as archive:
        infos = archive.infolist()
        if len(infos) > MAX_FILES:
            raise ValueError("archive entry limit reached")
        names = set()
        for info in sorted(infos, key=lambda i: i.filename):
            name = info.filename.rstrip("/") if info.is_dir() else info.filename
            if not safe_zip_name(name):
                review.issue(name, "unsafe archive path, not opened")
                continue
            if name.casefold() in names:
                review.issue(name, "duplicate archive path, not opened")
                continue
            names.add(name.casefold())
            kind = stat.S_IFMT(info.external_attr >> 16)
            if info.is_dir():
                continue
            if kind not in (0, stat.S_IFREG):
                review.issue(name, "nonregular archive member, not opened")
                continue
            if info.flag_bits & 1:
                review.issue(name, "encrypted member, not opened")
                continue
            def read():
                with archive.open(info, "r") as f:
                    return f.read(MAX_FILE_BYTES + 1)
            review.examine(name, info.file_size, read)

def scan(path: Path) -> dict:
    review = Review()
    try:
        if link_like(path.lstat()):
            review.issue(".", "root link not followed")
        elif path.is_dir():
            scan_dir(path.resolve(), review)
        elif path.is_file() and path.suffix.lower() == ".zip":
            scan_zip(path, review)
        else:
            review.issue(".", "provide a source directory or ZIP archive")
    except (OSError, ValueError, zipfile.BadZipFile):
        review.issue(".", "input unavailable, malformed, or exceeds review limits")
    return review.summarize()

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    report = scan(args.source)
    print(json.dumps(report, indent=2, ensure_ascii=True))
    if report["coverage_issues"] or report["scanned_source_files"] == 0:
        return 2
    return 1 if report["indicator_groups"] else 0

if __name__ == "__main__":
    sys.exit(main())
