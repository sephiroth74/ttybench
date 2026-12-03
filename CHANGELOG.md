# Changelog

Every change that you can notice, newest first, of the format of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org).

## [0.4.1] - 2026-12-03

### Fixed

- `latency` keeps the typed line's band 4 pixels off the window's edges, where the window server draws the window's rim and rounds its corners: a line that starts at the window's left edge took in the rim, which the system draws anew as a window's title changes, and failed the second of no key of a terminal that names its program in its title. That failure tells the line's band and where the change was.

## [0.4.0] - 2026-12-03

### Added

- `ttybench run` stops a session of budgets once they are decided: after each cycle from `min-cycles`, 2 by default, it ends the session where every budget's 95 % interval lies wholly within its limits or wholly past one, which more cycles would not change; `--all-cycles` runs every cycle, and the report tells the cycles that ran and why the session stopped. `ttybench report <folder> --decided` tells it in JSON.

### Changed

- `motion` records Instruments' Display instrument alone, where it recorded Animation Hitches of every process: a round takes some 30 seconds rather than three and a half minutes, its trace some ten megabytes a second rather than a gigabyte for three seconds, and the recording no longer holds the window server, which halved a drag's frames. The CPU of the terminal and of WindowServer is the kernel's count, 0.3 seconds after the motion starts and before it ends; `motion` asks for 1 GiB free, not 4.

### Fixed

- `latency` waits for the terminal's window to be still, a second of no change, 10 seconds at most, before it looks for the typed line: a terminal that marks a program that has just printed, as a spinner in its title, widened the line's band to the titlebar, whose change of no key then failed the round.

## [0.3.2] - 2026-12-01

### Added

- A style's terminals' labels, `terminals.<name>.label`, as `iTerm2`, in place of their names in every chart; `focus`, the terminal that the charts are about, in its color and of a bold label, the others gray; `order = "value"`, each chart of bars sorted by its median, the best first; and each metric's charts' `titles` and `subtitles`.

### Fixed

- The space before a bar's 95th percentile and before the GPU's WindowServer share, which some renderers dropped, as `30.3· p95 30.5`.

## [0.3.1] - 2026-11-30

### Added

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

[0.4.1]: https://github.com/sephiroth74/ttybench/releases/tag/v0.4.1
[0.4.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.4.0
[0.3.2]: https://github.com/sephiroth74/ttybench/releases/tag/v0.3.2
[0.3.1]: https://github.com/sephiroth74/ttybench/releases/tag/v0.3.1
[0.3.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.3.0
[0.2.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.2.0
[0.1.0]: https://github.com/sephiroth74/ttybench/releases/tag/v0.1.0
