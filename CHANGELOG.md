# Changelog

Every change that you can notice, newest first, of the format of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

### Added

- `beside`'s `to = "system"`: its keys and the flood's command go through the window server to the app in front, for an app that takes its shortcuts of a keyboard's events alone, as iTerm2 does of its ⌘D, which a key posted to its process split not.
- A terminal's `args`, of a launch by `"open"`: the arguments that its app gets after `--args`, as `-ApplePersistenceIgnoreState YES`, which keeps a Mac app from opening its saved windows beside the measured one; a feature's `args` of such a terminal come after them, where they were refused.

### Fixed

- `latency --flood` waits for the pane beside to show its shell, up to 5 seconds, before it types the flood's command: a terminal that opens the pane slower, or a shell whose profile starts slower, lost the command, and the flood told no `yes`.

## [0.3.0] - 2026-11-30

### Added

- `memory`'s footprint without the GPU's memory, `footprint_without_gpu_mib`: each process's footprint less what Apple's `footprint` counts of its GPU (IOSurface, IOAccelerator, the graphics ledger), so that terminals compare of their own data alone.
- `startup --first-frame`: the first frame that the display showed of the terminal and of the floor, of Instruments' Metal System Trace of every process recorded from before each round's launches, and their gap, `first_frame_ms`, `floor_first_frame_ms` and `first_frame_gap_ms`; the floor presents one frame of a Metal layer of `TTYBENCH_FLOOR_METAL`.
- `scroll`'s frame time on the CPU, `frame_cpu_ms`: the terminal's processes' CPU time over the scroll, of every thread, divided by the frames that showed the text moved; and `scroll --text wide`, its lines of ideographs, two cells each, of the payload's `lines --text wide`.
- `throughput --text numbers`: the lines of `seq 1 <count>`, 10 000 000 by default of `--count`, short lines whose newlines and scrolls cost more than their bytes.

## [0.2.0] - 2026-11-25

### Added

- ttybench on crates.io: `cargo install ttybench` installs the dispatcher and every tool side by side.
- `startup --floor`: the least app that shows a window, `ttybench-floor`, launched beside each round as the terminal launches, and the terminal's window less the floor's of the same round, `window_gap_ms`, out of which what slows both alike drops, as the Mac's state from a day to the next; a session's `season` seasons the floor too.
- A style file, `style.toml`, of a session or of `--style`: which charts are drawn and of which metrics, their width, font and colors, each terminal's own color, the report's columns, their titles and the metrics' units, and each metric's statistic of the A/B.

### Changed

- An A/B compares the wakeups at rest of their means, whose medians are often 0 of both copies.
- One package, `ttybench`, of a library and every tool's binary, in place of fifteen; the binaries' names and their command lines stay as they were.
- It builds with Rust 1.88 or later, and refuses at its build another system than macOS.

## [0.1.0] - 2026-11-24

### Added

- Terminals described in a TOML file of your own: how each launches with a command, its environment, its quit, the keys of a pane beside it, and its features.
- `startup`, `idle`, `memory` and `throughput`: the time to a window and to a command, the CPU, wakeups and power at rest, the memory's footprint, and the rate of printing plain, colored and wide text.
- `latency`: a key's press to the frame that shows it, through ScreenCaptureKit, at every phase of the refresh or at one, and beside a pane that floods.
- `scroll`: the frames that show the text moved, of a trackpad's scroll or a wheel's.
- `gpu`: the terminal's and WindowServer's GPU time, and the system's GPU of `powermetrics`.
- `frames` and `motion`: each frame's GPU time and the display's record of what it showed, and a window dragged or resized, of Instruments' traces.
- `run`: a session of terminals and tools in balanced orders, seasoned, resumable, a feature's runs skipped where a terminal lacks it.
- `report`: each metric's tables of medians and bootstrap intervals, the A/B of two copies of a terminal, and budgets.
- `charts`: SVG charts of each metric, the latency's distribution, the frames in time, the GPU and the A/B, a static page of the report and its charts, and the history of a terminal along its versions.

[Unreleased]: https://github.com/sephiroth74/ttybench/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.3.0
[0.2.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.2.0
[0.1.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.1.0
