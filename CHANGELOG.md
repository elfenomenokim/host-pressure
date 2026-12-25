# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses `MAJOR.MINOR.PATCH`.

## [0.1.7] - 2026-12-26

### Changed

- Rewrote both READMEs around one question and a first use in four steps. Options, thresholds, the Python library, measurements and limits moved to `docs/reference.md` and `docs/ko/reference.md`.
- New package, repository and social preview descriptions.

### Fixed

- A build of the public source no longer asks for a module file that the package does not ship.

## [0.1.6] - 2026-11-20

### Fixed

- The Python edition printed `-0` for a negative zero in a reason; it now prints `0`
  like the Rust edition.

### Changed

- Tests run on Ubuntu, macOS and Windows in CI; the Python/Rust parity check no longer
  depends on the host's load and memory.

## [0.1.5] - 2026-11-19

### Added

- "host-pressure vs psutil" in README.md and README.ko.md: what psutil returns,
  the four things this command adds, which to use, a matched memory-percentage
  example, and a saved 30-run measurement (`docs/bench/m5-psutil.json`) with
  `docs/bench/psutil_read.py` as its runner. Documentation only; no command,
  flag, JSON field or threshold changed.

## [0.1.4] - 2026-11-18

### Fixed

- Rust finds the home directory as Python does (`USERPROFILE` on Windows, `HOME` elsewhere) and
  treats an empty `XDG_*` or `HOST_PRESSURE_*` path as unset, so both editions share the config
  file and CPU baselines on Windows.
- `off`, `none` and `null` disable only `swap_busy_gb` and `swap_overloaded_gb`. Any other threshold
  set to null or to a non-number is a usage error instead of a `TypeError` at verdict time.
- The default and `--watch` modes validate `--sample`; a negative, `nan` or `inf` window exits 64
  with the same message as Python instead of printing `CPU n/a` with exit 0.

## [0.1.3] - 2026-11-18

### Fixed

- `host-pressure check --json --no-sample` and `--json --sample N` are accepted in that order; the
  Rust command no longer stops parsing at `--json`.
- `--watch --json` writes one compact JSON object per line, as the README states, instead of a
  pretty-printed multi-line object.
- Configuring `psi_memory_busy` or `psi_memory_overloaded` now changes the Linux verdict; the fixed
  PSI thresholds no longer override the configured ones.

## [0.1.2] - 2026-11-18

### Fixed

- `--version` reports the package version from `Cargo.toml` (0.1.1 binaries printed 0.1.0).

## [0.1.1] - 2026-11-18

### Fixed

- The Rust renderer accepts the same `--format` grammar as the Python edition.

## [0.1.0] - 2026-11-17

### Added

- Python module and Rust binary that read CPU load, memory, swap and pressure without a
  subprocess, on macOS, Linux and Windows.
- `check` verdicts with configurable thresholds, `--no-sample` for status bars, `--watch`, and
  `--json` output.
- Saved measurements for the M5 Pro, an OCI A1 aarch64 host and Windows 11.
