# Arctify — security review

This directory provides a **read-only source review utility**, not a Spotify client,
installer, ad blocker, or safe-to-run verdict for SpotX. It does not change
Microsoft Defender, read Spotify/browser sessions, execute inspected source,
or contact remote services.

## Review scope

- Upstream: SpotX-Official/SpotX.
- Reviewed commit: a583e609ef2daf7702663538082043aa66a6b537.
- 55 text source/configuration files retrieved from that exact snapshot; all 55
  verified against their individual Git blob hashes before review.
- Not included: proprietary login archive, image assets, or other binary content.
  The JSON report describes only the materialized text subset, not the entire
  repository or runtime behavior.

## Results

- 55 reviewed files, 9 files with one or more indicators.
- 24 file/rule indicator groups; 11 are prioritized as high for human review.
- 105 matching rule/line combinations (a line may match more than one rule).
- 10 scanner unit tests passed. These test the scanner, not SpotX.

See [the JSON findings](spotx-source-findings.json) for rule IDs and source line locations. A high indicator is
not proof of exploitation, exfiltration, or malware; source comments and legitimate
uses can match. No raw matching line text, credential contents, or user machine
logs are included.

## Security remediation requirements for maintainers

| Priority | Requirement | Acceptance criteria |
|---|---|---|
| P0 | Remove modifications of endpoint protections. | The software neither adds scanner exclusions nor changes Defender settings. An unexpected detection is investigated and reported; it is never bypassed. |
| P0 | Eliminate access to other applications' authentication/session material. | No request interception, token extraction, cookie access, or replacement of authentication UI. |
| P0 | Remove unsolicited external data transfers. | No remote ingestion of diagnostics, user identifiers, response contents, tokens, cookies, or listening history. Any legitimate data collection is opt-in and documented. |
| P0 | Eliminate remote text evaluation. | No execution of source or content obtained dynamically from mutable branches or mirrors. |
| P0 | Preserve the vendor's application and security integrity. | No removal of digital signatures, replacement of login assets, or modification of client integrity checks. |
| P1 | Make release provenance independently verifiable. | Build from a fixed, reviewed revision; verify trusted signatures or known hashes before any dependency is executed; publish release hashes. |
| P1 | Test safe failure. | Unknown provenance, validation failure or unexpected security configuration stops the relevant operation and reports the reason. |

These are security requirements and review criteria, not an implementation of
service-feature bypasses. Do not treat a version satisfying a subset of them as
safe to install. Rule findings must be interpreted manually.

References:
- https://learn.microsoft.com/en-us/defender-endpoint/configure-contextual-file-folder-exclusions-microsoft-defender-antivirus
- https://learn.microsoft.com/en-us/powershell/scripting/learn/deep-dives/avoid-using-invoke-expression
- https://github.com/SpotX-Official/SpotX/tree/a583e609ef2daf7702663538082043aa66a6b537

## Running the review tool

With Python 3.10+ already installed, from this repository root:

```text
python security-review/scan.py PATH_TO_LOCAL_SOURCE_DIRECTORY_OR_ZIP
python -m unittest discover -s security-review/tests -v
```

Only scan a stable source copy you intentionally selected. The tool does not
extract ZIP files or fetch any code. Exit status 0 means no configured indicator
was found in inspected text, 1 means indicators were found, and 2 means review
was incomplete or there was no supported source. Unsupported binaries and nested
archives are flagged, not inspected. Size limits and nonregular-file checks are
defensive, but the tool is not a sandbox or malware scanner. It deliberately
provides no instructions for modifying the reviewed client.

## Status

This is an independent review artifact. No changes were made to the upstream
SpotX repository or to the user's Spotify installation. The original scanner files have been migrated to main; the repository does not distribute a ready-to-run installer.
