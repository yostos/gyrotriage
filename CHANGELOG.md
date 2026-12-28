# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.4.2] - 2026-12-28

### Changed

- Update `telemetry-parser` to 0.4 and `base64` to 0.23, and refresh all other dependencies; scores and recommendations are unchanged apart from rounding-level differences in peak velocity

### Security

- Update `serde_json` and `crossbeam-epoch` (transitive) to versions without known vulnerabilities

## [1.4.1] - 2026-06-04

### Fixed

- **Recommended Smoothness no longer collapses to 15–20 regardless of footage.** `spectrum.rs` combined the three angular-velocity axes in the time domain via RSS (`sqrt(p²+r²+y²)`), which rectifies the signal to non-negative values and injects a large DC offset. That DC inflated total power and drove `shake_power_ratio` toward ~0.07, pinning the derived Smoothness near its 15 floor. Axes are now combined in the frequency domain (per-axis PSD summed bin-by-bin), which is linear and preserves each axis' zero mean, so no spurious DC is introduced. On a synthetic shake-dominated signal the ratio recovers from 0.07 to ~0.99.

## [1.4.0] - 2026-06-04

### Added

- **Analysis range selection (`--in` / `--out`)** — analyze only the segment you actually use on the timeline instead of the whole file (ADR-006). Flight phases (takeoff, cruise, landing) differ in motion characteristics; restricting analysis to the used segment yields more accurate scores and recommended parameters.
  - Accepts source timecode `HH:MM:SS:FF` (as shown in DaVinci Resolve's source viewer), `HH:MM:SS`, `MM:SS`, or fractional seconds.
  - The fps needed to convert the `:FF` field is read automatically from the MP4 container (`telemetry_parser::util::get_video_metadata`); `--fps` overrides it.
  - Default behavior (no options) is unchanged: the whole file is analyzed.
- ADR-006 (analysis range selection).

## [1.3.0] - 2026-06-04

### Changed

- **Recommended parameters now target the Gyroflow OpenFX plugin** ("Adjust parameters" panel; DaVinci Resolve, etc.) instead of the standalone app (ADR-005). Standalone-app parameter sets are no longer supported.
  - Computed: `Smoothness` (plugin value 1–300; the previous `%` value maps unchanged), `Zoom limit` (%), `FOV` (baseline 1.0)
  - Fixed DJI recommendations now shown: `Integration method = None`, `Lens correction = 100`
- Text and HUD-footer output reformatted to the plugin "Adjust parameters" layout.
- Tool positioning rewritten to a plugin-centric workflow (the earlier "pre-stabilize in standalone, then import to Resolve" premise was incorrect).

### Removed

- Standalone-only recommended parameters: `Max smoothness`, `Max smoothness at high velocity`, `Zooming speed` (not exposed by the plugin's single Smoothness slider).

### Added

- ADR-005 (Gyroflow plugin target) and a plugin-parameter feasibility study.

### Docs

- Renamed `docs/architectural-decision.md` → `docs/adr-001-rust-language.md` for ADR naming consistency.

## [1.2.0] - 2026-03-07

### Added

- `--version` / `-V` option to display version information
- Short options for all CLI flags: `-v` (visual), `-o` (output-image), `-s` (sparkline), `-x` (sixel), `-i` (iterm2)
- GitHub Actions workflow to verify release tag matches Cargo.toml version

### Changed

- All user-facing messages (help, errors, hints) localized to English
- Chart header version label now auto-derived from Cargo.toml via `env!("CARGO_PKG_VERSION")`

## [1.1.0-rc] - 2026-03-06

### Changed

- **Gyroflow recommended parameters: complete rewrite** — replaced heuristic smoothness/crop with FFT/PSD-based estimation of 5 Gyroflow parameters:
  - Smoothness (%) — from PSD shake power ratio + RMS angular velocity
  - Max smoothness (s) — from PSD cutoff frequency → time constant τ = 1/(2πfc)
  - Max smoothness at high velocity (s) — from high-velocity cutoff frequency
  - Zoom limit (%) — from smoothness + RMS angular velocity
  - Zooming speed (s) — from coefficient of variation of rolling RMS angular velocity
- Output format updated to show all 5 parameters with Gyroflow-compatible units
- HUD chart footer updated with new parameter display

### Added

- `src/spectrum.rs` — FFT/PSD frequency analysis module (using `rustfft` crate)
- `docs/recommendation-algorithm.ja.md` — detailed algorithm documentation (Japanese)
- `docs/recommendation-algorithm.en.md` — detailed algorithm documentation (English)
- `rustfft` dependency for spectral analysis

### Removed

- Heuristic smoothness mapping (piecewise linear from score)
- Crop parameter (no corresponding Gyroflow parameter exists)

## [0.1.0] - 2026-03-06

### Added

- **Core analysis**: quaternion attitude data extraction from MP4, RMS angular velocity based shake score (0-100)
- **4-level grading**: STABLE / MILD / MODERATE / SEVERE
- **Text output**: file info, score, level, RMS/Peak, per-axis stats, Gyroflow recommendations
- **HUD-style chart** (`--visual` / `--output-image`):
  - 1440x900px PNG, Tokyo Night cool-tone dark background
  - Score gauge (green→cyan→blue→purple→red gradient arc + glow effect)
  - 3-axis radar chart (Pitch/Roll/Yaw)
  - 4 line graphs (Composite/Pitch/Roll/Yaw with glow effect)
  - Conditional footer (Gyroflow parameters shown for MODERATE+ only)
- **Terminal inline display** (`--visual`):
  - Sixel / iTerm2 protocol auto-detection (TERM_PROGRAM / TERM env vars)
  - `--sixel` / `--iterm2` forced override
  - iTerm2: `width=100%` fit
  - Sixel: `ioctl(TIOCGWINSZ)` pixel width detection, aspect-ratio-preserving resize
- **ANSI sparkline** (`--sparkline`): lightweight visualization for SSH/pipe environments
- **Error handling**: shooting condition hints when no motion data found (Neo→4:3 required, Avata→EIS off + FOV Wide)
- **Documentation**: spec, concept, ADR-001–004, telemetry-parser reference

### Supported devices

- DJI Avata / Avata 2 (EIS off, FOV Wide)
- DJI Neo / Neo2 (4:3 aspect ratio)

[Unreleased]: https://github.com/yostos/gyrotriage/compare/v1.4.2...HEAD
[1.4.2]: https://github.com/yostos/gyrotriage/compare/v1.4.1...v1.4.2
[1.4.1]: https://github.com/yostos/gyrotriage/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/yostos/gyrotriage/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/yostos/gyrotriage/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/yostos/gyrotriage/compare/v1.1.0-rc...v1.2.0
[1.1.0-rc]: https://github.com/yostos/gyrotriage/compare/v0.1.0...v1.1.0-rc
[0.1.0]: https://github.com/yostos/gyrotriage/releases/tag/v0.1.0
