# Demo recording

Run from the repository root with Python 3, ffmpeg, and `vhs-safe` on PATH.
`vhs-safe` runs VHS v2, which renders frames itself and starts no browser or
ttyd. Before 2026-12-09 it ran a patched VHS v0.12.1 because stock v0.12.1
opened Google Chrome; that build is no longer used.

```sh
HEADLESS_SHELL=/path/to/dedicated/headless_shell bash docs/demo/record.sh
```

The tapes use Catppuccin Latte/Mocha, 1200×620, 18-point text, and 45 ms typing.
The script runs the two recordings sequentially and extracts each final frame.
Inspect both PNGs before publishing. If `pgrep -f 'vhs-'` reports anything,
identify it and clean up only processes this recording started.

`fixture.py` supplies synthetic kernel readings to the actual Python CLI.
Its values are demonstration inputs, not measured performance. The installed
command and library are unchanged.

`docs/social.png` is drawn from `docs/social.json`, not from these recordings.
