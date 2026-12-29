# Third-party notices

CoreTuner is distributed under the MIT License (see [LICENSE](LICENSE)).
This file summarizes the third-party crates linked into the Windows release build and
the license obligations that travel with them. It was prepared on 2026-12-29 from
`cargo tree -e normal --target x86_64-pc-windows-msvc --format "{p}|{l}"`.

## Direct dependencies

| Crate | Version | License | Source |
|---|---|---|---|
| tauri | 2.x | MIT OR Apache-2.0 | https://crates.io/crates/tauri |
| serde | 1.x | MIT OR Apache-2.0 | https://crates.io/crates/serde |
| serde_json | 1.x | MIT OR Apache-2.0 | https://crates.io/crates/serde_json |
| windows | 0.61.x | MIT OR Apache-2.0 | https://crates.io/crates/windows |
| pinyin | 0.11.x | MIT | https://crates.io/crates/pinyin |

Build-only dependencies (`tauri-build`) are not part of the distributed executable; they are
listed by the same command when `-e normal,build` is used.

## MPL-2.0 dependencies (file-level copyleft)

The Windows dependency tree contains unmodified Mozilla Public License 2.0 crates. MPL-2.0
is file-level copyleft: it does not require CoreTuner itself to be relicensed, but the MPL
license text and access to the covered source files must be preserved when distributing
binaries.

- cssparser 0.37.0 — MPL-2.0
- cssparser-macros 0.7.1 — MPL-2.0
- dtoa-short 0.3.5 — MPL-2.0
- option-ext 0.2.0 — MPL-2.0
- selectors 0.38.0 — MPL-2.0

Source for each crate: `https://crates.io/crates/<name>/<version>`. The MPL-2.0 license
text: https://www.mozilla.org/MPL/2.0/. A complete dependency list for a given commit can
be regenerated with the `cargo tree` command above.

## Other runtime dependencies

All other crates in the Windows release tree use permissive licenses (MIT, Apache-2.0,
BSD-2-Clause, BSD-3-Clause, ISC, Unlicense, Zlib, Unicode-3.0, CC0-1.0, or combinations
thereof). No GPL, AGPL, or LGPL dependency was found in the release dependency tree on
2026-12-29. Re-run the license inventory before every release; a change in the dependency
graph must be reviewed before shipping.

## Reference-only material

Arke (https://github.com/Koimsurai/Arke, version 0.15.2, commit `00edfa5`,
AGPL-3.0-only with additional section 7 terms) was read as a design reference for search
behavior. **No Arke source code, icons, screenshots, documentation text, or third-party
components are included in CoreTuner.** The whitelist search filter and scan changes in
CoreTuner are an independent implementation; see
[docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md](docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md).

## Upstream source

CoreTuner (formerly Coreflow) is a derivative of [VuloB1/coreflow](https://github.com/VuloB1/coreflow)
(`main` commit `1428cf7`), used under the MIT License, Copyright (c) 2026 VuloB1.
The original copyright and MIT permission notice are retained in [LICENSE](LICENSE);
attribution is kept in [README.md](README.md). See
[docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md](docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md) §10
for the upstream source review and the current file-by-file provenance summary.
