# AGENTS.md

## Set up for a user

Goal: `host-pressure check` runs on the user's machine and tells scripts whether it has room (exit 0 ok, 1 busy, 2 overloaded).

1. Check what is present.
   - `uname -s` prints `Darwin`, `Linux` or a Windows shell name; all three are supported.
   - `uv --version` prints a version. If not: `curl -LsSf https://astral.sh/uv/install.sh | sh`, then `export PATH="$HOME/.local/bin:$PATH"` (or open a new shell). On Windows use `powershell -c "irm https://astral.sh/uv/install.ps1 | iex"`.
2. Install: `uv tool install host-pressure`. It ends with `Installed 1 executable: host-pressure`; `host-pressure --version` prints `host-pressure 0.1.6` or newer. No Rust or compiler is needed (the wheel carries the binary). `uv tool update-shell` puts `~/.local/bin` on PATH for later shells.
3. Nothing in this setup needs the person. Thresholds are optional: ask only if they want different limits ("CPU가 몇 %를 넘으면 바쁘다고 볼까요?"), then pass `--cpu-busy` etc. or write `~/.config/host-pressure/config.json`.
4. Prove it: `host-pressure` prints one line like `CPU 16% MEM 72% SWAP 1.5G pressure normal`, then `host-pressure check; echo $?` prints `ok` and `0` on an idle machine. `busy: ...` with `1` or `overloaded: ...` with `2` is also a working answer: it names the reading that crossed the limit.
5. If it fails, in this order:
   - `host-pressure: command not found`: `~/.local/bin` is not on PATH (step 1).
   - CPU shows `n/a` on the first call: no CPU baseline exists yet; run it again, or pass `--sample 0.5` to measure inside one call.
   - A permission error on the state directory: pass `--state-dir /tmp/host-pressure` (it holds only CPU baselines).
   - Checks inside a container report the container's view only; say so rather than trusting the number for the host.

## Layout

- `src/host_pressure/_core.py`: Python OS readers and CPU baseline storage.
- `src/host_pressure/cli.py`: command parsing, output, check, wait, watch.
- `src/host_pressure/verdict.py`: thresholds and verdict rules.
- `src/host_pressure/formatting.py`: text and template rendering.
- `rust/src/`: native CLI and readers; `win.rs` owns Windows calls.
- `rust/parity.sh`: comparison with the Python reference.
- `docs/demo/`: synthetic-input recording, tapes, and media.
- `docs/bench/`: saved measurements and benchmark runners.
- `public.json`: public export allowlist and repository metadata.

## Commands

Run from the repository root:

```sh
cargo build --release --locked --manifest-path rust/Cargo.toml
PYTHONPATH=src python3 -m host_pressure --help
bash rust/parity.sh
python3 -m compileall -q src
```

The parity script compares field shapes for changing readings, then exit codes,
formatting and error paths. It is not a proof of every platform's sensors.
No separate linter is configured. Keep the existing formatting in each file.

## Changes

- Keep Python and Rust flags, JSON fields, exit codes and threshold rules aligned.
- Keep the CPU baseline path and JSON format compatible between editions.
- Use a consumer ID for each independent caller; do not share its sampling interval.
- A missing CPU reading stays null, never zero. Preserve the distinction between
  baseline and explicit-sample readings.
- The default CLI may sample when its baseline has no usable counter delta.
  `--no-sample` must not wait. `--watch` repeats until interrupted.
- Keep unknown configuration keys and template fields as errors. Only the two
  swap limits may be `off`/`none`/`null`; every other threshold is a number.
- Resolve the home directory as Python's `Path.home()` does (`USERPROFILE` on
  Windows) and treat an empty path environment variable as unset.
- Validate `--sample` in every mode: a negative or non-finite window is a usage
  error, never `CPU n/a` with exit 0.
- Keep unavailable thermal, battery and pressure readings explicit.
- Preserve platform limits in both READMEs. A wheel build is not a live sensor test.
- Benchmarks must name the command: the default sampling path and `--no-sample`
  measure different behavior. Preserve raw runs when updating the table.

## Demo and release

- `docs/demo/fixture.py` replaces only the Python reader for recording. Never
  install it as the real command or describe its numbers as host measurements.
- Record with a dedicated headless shell via `docs/demo/record.sh`; never let
  VHS launch the user's normal browser. Keep names and home paths out of frames.
- Keep README.md, README.ko.md, pyproject description and public.json aligned.
- Export new assets explicitly in public.json. Do not bump a version or publish
  packages without the maintainer's release instruction.

## Code Review Rules

A change is a real defect when it:

- leaves Python and Rust apart on a flag, JSON field, exit code or threshold rule.
- turns an unavailable CPU, thermal, battery or pressure reading into zero or a guess.
- makes `--no-sample` wait, or lets `--watch` stop repeating.
- ignores an unknown configuration key or template field instead of failing, or lets a non-swap threshold be off/null.
- resolves the home directory or a path environment variable differently from Python.
- accepts a negative or non-finite `--sample` in default or `--watch` mode.
- breaks reading a baseline file written by the previous version, or changes its JSON format.
- shares one sampling interval across consumers that asked for independent IDs.
- claims platform support from a wheel build or from a demo fixture instead of a live sensor read.

Not defects: wording, formatting, comment style, requested extra tests, or a renamed helper.
