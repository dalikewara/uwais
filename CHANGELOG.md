# Changelogs

## 2026

- **v2.2.0** (2026-12-25 - 2026-12-26)
  - Refactored `release.yml`, code and structure
  - Improved Windows installer and app version
  - Switched the license to **Apache-2.0**
  - Created `release-linux.sh`, `release-macos.sh`, and `release-windows.sh`
  - Added SHA256 checksums (`SHA256SUMS-*.txt`) and GitHub Build Provenance Attestations to releases
  - Embedded Windows PE version metadata into `uwais.exe` via `build.rs`
  - Upgraded GitHub Actions in `release.yml` to Node.js 24 compatible versions
  - Fixed macOS release archive binary naming (`release-macos.sh`) and archive matching in `install.sh`
  - Used explicit `unsigned-windows` naming for Windows release binaries and installer
  - Enhanced `push.sh` to automatically use the current active Git branch
  - Added PE version metadata and `AppId` to the Windows installer (`release-windows.sh`) and removed unused `once_cell` dependency
  - Updated `README.md`

- **v2.1.0 - v2.1.10** (2026-05-30 - 2026-08-01)
  - Fixed Windows installer
  - Removed unecessary comments
  - Updated some scripts

- **v2.0.8** (2026-02-14)
  - Fixed node & typescript hyper express binding

- **v2.0.7** (2026-02-14)
  - Fixed some issues

- **v2.0.3 - v2.0.6** (2026-01-12 - 2026-01-25)
  - Fixed Linux & MacOS update command process
  - Fixed some issues

- **v1.2.0 - v2.0.2** (2026-01-11)
  - Updated `README`
  - Added backward compatibility scripts for the Rust upgrade
  - Completed rewrite in Rust
  - Fixed some issues

## 2025

- **v1.1.1 - v1.1.2** (2025-04-07)
  - Enhanced `install.sh` script and `update` command
  - Updated `uwais` version

- **v1.1.0** (2025-01-02)
  - Added support for Node.js
  - Changed some codes

## 2024

- **v1.0.7** (2024-12-28)
  - Fixed some sentences

- **v1.0.0 - v1.0.6** (2024-12-26 - 2024-12-27)
  - Initial release
