<div align="center">
  <img src="assets/logo/sorndi-lockup-horizontal-white.svg" alt="SornDi — Plan less. Teach better." width="420">
  <p><strong>Local-first teacher workspace for Windows, Linux, and macOS.</strong></p>
  <p>
    <img alt="License" src="https://img.shields.io/badge/license-MIT-1F6E4E?style=flat-square">
    <img alt="Version" src="https://img.shields.io/badge/version-0.3.0-1C1915?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square">
    <img alt="Offline" src="https://img.shields.io/badge/works-offline-1F6E4E?style=flat-square">
  </p>
</div>

# SORNDI (สอนดี) v0.3.0

SORNDI is a desktop app for teachers written in Rust. It runs offline on Windows, Linux, and macOS, stores everything in one local JSON file, and ships with a bundled Thai font (`NotoSansThai-Regular.ttf`) so older school computers render Thai text without installing extra system fonts.

There are no user accounts, no cloud sync, and no telemetry. Attendance, scorebook math, lesson plans, classroom tools, and exports all run on the teacher's computer.

## What is included

- Connected classroom records for classes, rosters, lessons, teaching sessions, attendance, assessments, scores, daily record templates, and quizzes.
- Attendance rules that keep untouched rows as "Not recorded" instead of marking them absent, plus date-range checks, holiday blocks, and a correction history log.
- Weighted scorebook math that excludes missing and excused entries instead of counting them as zero, maps totals onto the Thai 0-4 grading scale, and requires a teacher note when overriding a grade.
- Offline quiz scoring (single or multi-select, all-or-nothing or clamped partial credit) stored as aggregate class tallies without per-student answer histories.
- Offline Thai BE 2551 6-step lesson-plan prompt builder that outputs plain text you copy into any AI chat. SORNDI makes no network calls and stores no API keys.
- Classroom tools: countdown timer, non-repeating student picker, balanced team splitter, and a class money-collection tracker with receipt text.
- Local HTML exports for a printable scoreboard (with teacher signature lines) and a classroom link hub.
- Optional behaviour points and a 20-star tracker, turned off by default in Settings (`behaviour_points_enabled = false`).

## Installation

Prebuilt desktop archives are published automatically on the [GitHub Releases page](https://github.com/Tulip9ZZZA/sorndi/releases) whenever a `v*` tag is pushed. The `v0.3.0` release is built for Windows, Linux, and macOS from the Rust source.

### Windows (primary target)

1. Open [Releases](https://github.com/Tulip9ZZZA/sorndi/releases) and download `sorndi-windows-x86_64.zip` from the latest release.
2. Double-click `sorndi-app.exe`.
3. Because the binary is not code-signed yet, Windows SmartScreen may show a blue warning the first time you open it. Click **More info**, then **Run anyway**.

No installer, runtime, or internet connection is needed. To make it easy to open later, right-click `sorndi-app.exe` and choose **Pin to Start** or **Create shortcut**.

### Linux

1. Download `sorndi-linux-x86_64.tar.gz` from Releases and extract it:
   ```bash
   tar -xzf sorndi-linux-x86_64.tar.gz
   chmod +x sorndi-app
   ./sorndi-app
   ```
2. Your desktop needs OpenGL drivers and either X11 or Wayland (standard on Ubuntu, Debian, Fedora, and Mint desktop installs).

### macOS

1. Download the archive for your Mac from Releases:
   - Apple Silicon (M1, M2, M3, M4): `sorndi-macos-apple-silicon.tar.gz`
   - Intel Mac: `sorndi-macos-intel.tar.gz`
2. Extract it and run it from Terminal or Finder:
   ```bash
   tar -xzf sorndi-macos-apple-silicon.tar.gz
   chmod +x sorndi-app
   ./sorndi-app
   ```
3. Because the binary is not notarized with an Apple Developer certificate, macOS Gatekeeper may block the first launch. Either right-click `sorndi-app` and choose **Open**, or clear the quarantine flag once:
   ```bash
   xattr -dr com.apple.quarantine ./sorndi-app
   ```

## Building from source

Install Rust from [rustup.rs](https://rustup.rs/) (Rust 1.85+ / edition 2024).

### Linux build dependencies (Debian / Ubuntu)

```bash
sudo apt-get update
sudo apt-get install -y libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev
```

Windows and macOS do not need extra system packages beyond standard Visual Studio C++ Build Tools (Windows) or Xcode Command Line Tools (`xcode-select --install` on macOS).

### Build and run

```bash
git clone <your-repo-url>
cd sorndi
cargo run --release -p sorndi-app
```

To produce a standalone binary without launching it:

```bash
cargo build --release -p sorndi-app
```

The binary lands in `target/release/sorndi-app` (or `target\release\sorndi-app.exe` on Windows).

## Where your data lives

SORNDI writes one JSON file (`sorndi-store.json`) using your operating system's standard app-data folder:

- Windows: `%LOCALAPPDATA%\sorndi\sorndi\data\sorndi-store.json`
- Linux: `~/.local/share/sorndi/sorndi-store.json`
- macOS: `~/Library/Application Support/com.sorndi.sorndi/sorndi-store.json`

To back up your records, copy that file to a USB drive or school folder. To restore or migrate from a SORNDI v2 JSON backup, replace `sorndi-store.json` with your v2 backup file before opening the app; SORNDI reads all 11 v2 collections and preserves unknown fields without dropping records.

Exported HTML files (`scoreboard.html` and `link-hub.html`) are saved in the same folder next to `sorndi-store.json`.

## Running checks and tests

Run the full verification script:

```bash
./scripts/verify.sh
```

Or run each step directly:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The test suite covers the 15 v2 parity checks, zero-loss v2 backup migration, Thai glyph coverage in both Proportional and Monospace fonts, attendance and grading rules, quiz scoring, offline prompt generation, local HTML exports, and EN/TH string-table parity.

## Project layout

- `crates/sorndi-core`: Pure domain logic with zero GUI dependencies.
- `crates/sorndi-app`: Desktop shell built on `eframe` and `egui` (`0.38.1`, glow renderer).
- `assets/fonts/`: Bundled `NotoSansThai-Regular.ttf` and its `OFL.txt` license.
- `docs/`: Reconstructed feature matrix (`FEATURES.md`), slice plan (`SLICE-PLAN.md`), and clean-room reference notes (`evidence/reverse-eng/`).

## License

SORNDI is released under the MIT License (`LICENSE`). The bundled `NotoSansThai-Regular.ttf` font is licensed under the SIL Open Font License 1.1 (`assets/fonts/OFL.txt`).
