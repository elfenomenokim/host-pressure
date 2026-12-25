<div align="center">

<img src="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/logo.svg" width="96" height="96" alt="host-pressure logo: a gauge with its needle near the limit">

# host-pressure

**Is there room for one more job? One command answers ok, busy or overloaded.**

[한국어](https://github.com/elfenomenokim/host-pressure/blob/main/README.ko.md) · [Install](#install) · [First use](#first-use) · [Reference](https://github.com/elfenomenokim/host-pressure/blob/main/docs/reference.md)

[![PyPI](https://img.shields.io/pypi/v/host-pressure)](https://pypi.org/project/host-pressure/) [![tests](https://github.com/elfenomenokim/host-pressure/actions/workflows/tests.yml/badge.svg)](https://github.com/elfenomenokim/host-pressure/actions/workflows/tests.yml) [![license](https://img.shields.io/github/license/elfenomenokim/host-pressure)](https://github.com/elfenomenokim/host-pressure/blob/main/LICENSE)

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/demo/dark.gif">
    <img src="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/demo/light.gif" width="650" alt="One resource line, an ok verdict and repeated readings, recorded with made-up values">
  </picture>
</p>

Three builds are running, something timed out, and you are about to start a fourth. host-pressure reads CPU, memory, load, disk and the operating system's own pressure signal, and tells you whether to go ahead.

Try it:

- `host-pressure` puts CPU, memory, swap and pressure on one line.
- `host-pressure check` answers ok, busy or overloaded, and exits 0, 1 or 2.
- `host-pressure wait --until ok && make` starts your build when there is room (macOS, Linux).

## Why use it

- **You get an answer, not a dashboard.** A verdict with the reason behind it, such as `busy: memory 91% >= 85%`.
- **It reads pressure, not only usage.** macOS memory pressure from the kernel, and Linux pressure stalls (PSI), with no helper programs.
- **Scripts can act on it.** Exit codes, one JSON object, or a line in your status bar with `--format`.
- **It is quick enough for a status bar.** `host-pressure --no-sample` answered in 5 ms on an M5 Pro ([how it was measured](https://github.com/elfenomenokim/host-pressure/blob/main/docs/reference.md#measurements)).
- **You get a CPU number every time.** It compares with your last call, and measures for a moment the first time.

Need to know which process is using the machine? That is `top` or `htop`. Need per-process data inside Python? Use [psutil](https://github.com/elfenomenokim/host-pressure/blob/main/docs/reference.md#host-pressure-vs-psutil).

## Install

```sh
pipx install host-pressure
```

`uv tool install host-pressure` works too, and `pip install host-pressure` inside a virtual environment. No pipx yet? On a Mac: `brew install pipx`. You need Python 3.9 or later. Run on macOS (Apple silicon), Linux (ARM) and Windows 11.

## First use

**1. Install it** as above.

**2. Look at this machine.**

```sh
host-pressure
```

You get one line like `CPU 16% MEM 72% SWAP 1.5G pressure normal`, with your own numbers.

**3. Ask whether to start something.**

```sh
host-pressure check
```

`ok` means go. `busy` or `overloaded` comes with the reason. To see a refusal, lower a limit: `host-pressure check --memory-busy 10`.

**4. Watch it while your job runs.** Ctrl+C stops it.

```sh
host-pressure --watch 1
```

Using a coding agent? Tell it: "Run `host-pressure check` before a heavy build, and wait if it is not ok." There is also a skill file to copy into `.claude/skills/host-pressure/`: [SKILL.md](https://github.com/elfenomenokim/host-pressure/blob/main/skill/host-pressure/SKILL.md).

## Before you use it

- **It is a reading, not a monitor.** It stores only the last CPU counters, sends no alerts, and one `ok` says nothing about the next hour.
- **`n/a` is not zero.** A value the system does not give stays empty. A first call can take about a second.
- **Windows gives less.** No load average or temperature, and its pressure signal covers memory only. The CPU, memory and disk limits still apply.
- **Its memory percentage is not psutil's.** It counts app, wired and compressed memory, as Activity Monitor's "Memory Used" does, so do not copy thresholds from another tool.
- **Intel Macs and x86 Linux are untried.** Packages exist, but we have not run them.

[Options, thresholds, Python library, measurements and all limits](https://github.com/elfenomenokim/host-pressure/blob/main/docs/reference.md) · [Changes](https://github.com/elfenomenokim/host-pressure/blob/main/CHANGELOG.md) · [Contributing](https://github.com/elfenomenokim/host-pressure/blob/main/CONTRIBUTING.md)

---

If it saved you from starting one job too many, a star helps others find it. Wrong reading on your machine? [Open an issue](https://github.com/elfenomenokim/host-pressure/issues).

[MIT](https://github.com/elfenomenokim/host-pressure/blob/main/LICENSE)
