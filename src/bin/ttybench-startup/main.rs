//! `ttybench-startup`: how fast a terminal starts. Each round launches the
//! terminal running the payload, and measures, from the launch, the time
//! to its window on screen, as the window server lists it, and to the
//! payload's `ready`, once the terminal ran it; then quits it, and pauses.
//!
//! Of `--floor`, each round launches `ttybench-floor` too, the least app
//! that shows a window, as the terminal launches, by `open` of its bundle
//! or of its executable, and measures it to its window alike, before the
//! terminal in a round and after it in the next: its time is the floor of
//! the Mac's state that round, which the terminal's window less it, the
//! gap, leaves out.
//!
//! Of `--first-frame`, each round is recorded in Instruments' Metal System
//! Trace of every process, of `xctrace`, Xcode's, from before its first
//! launch: the display's own record of the surfaces that it showed tells
//! the first frame of the terminal's processes, and of the floor's, which
//! then presents a frame of a Metal layer as the terminal presents its
//! own, from each one's launch. A terminal whose frames the display's
//! record names not, as the floor's window of AppKit's drawing alone was
//! not, is told so, of no first frame. The trace is removed once read.
//!
//! ```text
//! ttybench-startup --terminal <name> [--terminals <file>] [--feature <name>] [--rounds <n>]
//!                  [--pause <seconds>] [--season <n>] [--floor [--floor-bundle <app>]]
//!                  [--first-frame] [--session <folder>]
//! ```

use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime};

use ttybench::cli::{self, Args};
use ttybench::clock::now_ns;
use ttybench::config::Terminal;
use ttybench::payload::{self, Payload};
use ttybench::results::{self, Record, Session};
use ttybench::xctrace::{self, Recording, Table, Target};
use ttybench::{floor, stats, terminal};

/// How long a round waits for the window and the payload.
const TIMEOUT: Duration = Duration::from_secs(30);

/// How often a round looks for the window.
const POLL: Duration = Duration::from_millis(5);

/// How long a terminal takes to quit, at most.
const QUIT: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("ttybench-startup: {why}");
            ExitCode::FAILURE
        }
    }
}

/// A round's times from the launch, in milliseconds: to the window, and to
/// the payload's `ready`; the grid that the payload got; the floor's time
/// to its window, of `--floor`; and the first frames, the terminal's and
/// the floor's, of `--first-frame`.
struct Round {
    window_ms: f64,
    ready_ms: f64,
    grid: (u64, u64),
    floor_ms: Option<f64>,
    first_frame_ms: Option<f64>,
    floor_first_frame_ms: Option<f64>,
}

/// A launch: when, by the wall clock, which a trace's times start from, and
/// the processes that it made.
struct Launch {
    at: SystemTime,
    pids: Vec<libc::pid_t>,
}

/// The template of a first frame's recording.
const TEMPLATE: &str = "Metal System Trace";

/// The free bytes that a first frame's recording asks for, at least.
const FREE: u64 = 1 << 30;

/// How long a first frame's recording lasts at most, which the round ends
/// sooner.
const RECORDING: Duration = Duration::from_secs(120);

/// How long a first frame's recording takes to record the display's
/// surfaces once `xctrace` tells that it records: a launch sooner showed
/// none of its first frames in the trace.
const RECORDING_SETTLE: Duration = Duration::from_secs(3);

fn run() -> Result<(), String> {
    let args = Args::parse(
        std::env::args().skip(1),
        &[
            "terminal",
            "terminals",
            "feature",
            "rounds",
            "pause",
            "season",
            "session",
            "floor-bundle",
        ],
        &["floor", "first-frame"],
    )?;
    let first_frame = args.flag("first-frame");
    let (name, terminal) = cli::terminal(&args)?;
    let rounds: usize = args.number("rounds", 10)?;
    let pause = Duration::from_secs_f64(args.number("pause", 2.0)?);
    let season: usize = args.number("season", 0)?;
    let session = Session::open(std::path::Path::new(
        args.value("session").unwrap_or("ttybench-session"),
    ))
    .map_err(|error| format!("the session's folder: {error}"))?;
    let binary = payload::binary()?;
    let home = std::env::home_dir().unwrap_or_else(std::env::temp_dir);
    let floor = if args.flag("floor") {
        let bundle = match args.value("floor-bundle") {
            Some(bundle) => std::path::PathBuf::from(bundle),
            None => floor::cached_bundle(&floor::binary()?)
                .map_err(|error| format!("the floor's bundle: {error}"))?,
        };
        let mut floor = floor::terminal_of(&terminal, &bundle);
        if first_frame {
            // Its frame on the display, as the terminal's.
            floor.env.insert("TTYBENCH_FLOOR_METAL".into(), "1".into());
        }
        Some(floor)
    } else {
        if args.value("floor-bundle").is_some() {
            return Err("--floor-bundle takes --floor".to_owned());
        }
        None
    };
    let trace_path =
        std::env::temp_dir().join(format!("ttybench-startup-{}.trace", std::process::id()));
    if first_frame {
        let folder = std::env::temp_dir();
        let free =
            xctrace::free_bytes(&folder).map_err(|error| format!("the free space: {error}"))?;
        if free < FREE {
            return Err(format!(
                "{} holds {} MiB free, of {} at least for a trace",
                folder.display(),
                free >> 20,
                FREE >> 20
            ));
        }
    }
    let mut measured = Vec::new();
    for at in 0..season + rounds {
        let seasoning = at < season;
        // A round measured of its first frames, from before its first
        // launch to its last's quit.
        let recording = (first_frame && !seasoning)
            .then(|| Recording::start(TEMPLATE, Target::All, RECORDING, &trace_path))
            .transpose()?;
        if recording.is_some() {
            thread::sleep(RECORDING_SETTLE);
        }
        let mut floor_ms = None;
        let mut floor_launch = None;
        // The floor before the terminal in even rounds and after it in odd
        // ones, so that neither is always the first after a pause.
        let floor_first = at % 2 == 0;
        if let (Some(floor), true) = (&floor, floor_first) {
            let (ms, launch) = floor_round(floor, &binary, &home)?;
            (floor_ms, floor_launch) = (Some(ms), Some(launch));
            thread::sleep(pause);
        }
        let (mut round, launch) = round(&name, &terminal, &binary, &home)?;
        if let (Some(floor), false) = (&floor, floor_first) {
            thread::sleep(pause);
            let (ms, launch) = floor_round(floor, &binary, &home)?;
            (floor_ms, floor_launch) = (Some(ms), Some(launch));
        }
        round.floor_ms = floor_ms;
        if let Some(recording) = recording {
            let trace = recording.stop()?;
            let began = xctrace::start(trace.path())?;
            let surfaces = xctrace::table(trace.path(), "displayed-surfaces-interval")?;
            round.first_frame_ms = first_frame_ms(&surfaces, began, &launch);
            round.floor_first_frame_ms = floor_launch
                .as_ref()
                .and_then(|floor| first_frame_ms(&surfaces, began, floor));
            if round.first_frame_ms.is_none() {
                eprintln!(
                    "{name} showed no frame that the display's record names as its own: no \
                     first frame of it this round"
                );
            }
        }
        eprintln!(
            "{name} {} {}/{}: window {:.1} ms, ready {:.1} ms{}{}{}",
            if seasoning { "season" } else { "round" },
            if seasoning { at + 1 } else { at - season + 1 },
            if seasoning { season } else { rounds },
            round.window_ms,
            round.ready_ms,
            round
                .floor_ms
                .map_or_else(String::new, |ms| format!(", floor {ms:.1} ms")),
            round
                .first_frame_ms
                .map_or_else(String::new, |ms| format!(", first frame {ms:.1} ms")),
            round
                .floor_first_frame_ms
                .map_or_else(String::new, |ms| format!(
                    ", the floor's first frame {ms:.1} ms"
                )),
        );
        if !seasoning {
            measured.push(round);
        }
        thread::sleep(pause);
    }
    let version = results::app_version(&terminal.app);
    let grid = measured.last().map_or((0, 0), |round| round.grid);
    let mut conditions = serde_json::Map::new();
    if let Some(feature) = cli::feature(&args) {
        conditions.insert("feature".into(), feature.into());
    }
    conditions.insert("rounds".into(), rounds.into());
    conditions.insert("season".into(), season.into());
    conditions.insert("pause_s".into(), pause.as_secs_f64().into());
    conditions.insert("cols".into(), grid.0.into());
    conditions.insert("rows".into(), grid.1.into());
    if first_frame {
        // Every process recorded meanwhile, which slows the Mac a little:
        // its figures compare with a session's of `--first-frame` alone.
        conditions.insert("first_frame".into(), true.into());
    }
    let mut metrics = vec![
        (
            "window_ms",
            measured
                .iter()
                .map(|round| round.window_ms)
                .collect::<Vec<_>>(),
        ),
        (
            "ready_ms",
            measured.iter().map(|round| round.ready_ms).collect(),
        ),
    ];
    if floor.is_some() {
        metrics.push((
            "floor_window_ms",
            measured.iter().filter_map(|round| round.floor_ms).collect(),
        ));
        metrics.push((
            "window_gap_ms",
            measured
                .iter()
                .filter_map(|round| round.floor_ms.map(|floor| round.window_ms - floor))
                .collect(),
        ));
    }
    if first_frame {
        metrics.push((
            "first_frame_ms",
            measured
                .iter()
                .filter_map(|round| round.first_frame_ms)
                .collect(),
        ));
        if floor.is_some() {
            metrics.push((
                "floor_first_frame_ms",
                measured
                    .iter()
                    .filter_map(|round| round.floor_first_frame_ms)
                    .collect(),
            ));
            metrics.push((
                "first_frame_gap_ms",
                measured
                    .iter()
                    .filter_map(|round| Some(round.first_frame_ms? - round.floor_first_frame_ms?))
                    .collect(),
            ));
        }
    }
    for (metric, samples) in metrics {
        if let Some(summary) = stats::summary(&samples) {
            println!(
                "{name} {metric}: median {:.1} ms, p95 {:.1} ms, of {} rounds",
                summary.median, summary.p95, summary.count
            );
        }
        session
            .append(&Record {
                tool: "startup".into(),
                terminal: name.clone(),
                version: version.clone(),
                metric: metric.into(),
                unit: "ms".into(),
                samples,
                conditions: conditions.clone(),
                cycle: None,
            })
            .map_err(|error| format!("the session's records: {error}"))?;
    }
    Ok(())
}

/// A round: the terminal launched running the payload at rest, its window
/// and its `ready` waited for, then quit.
fn round(
    name: &str,
    terminal: &Terminal,
    binary: &std::path::Path,
    home: &std::path::Path,
) -> Result<(Round, Launch), String> {
    let payload =
        Payload::new(binary, &["rest"]).map_err(|error| format!("the payload: {error}"))?;
    let at = SystemTime::now();
    let started = now_ns();
    let launched = terminal::launch(name, terminal, payload.command(), home, &[])
        .map_err(|error| format!("{name} does not launch: {error}"))?;
    let mut window = None;
    let mut ready = None;
    let deadline = started + u64::try_from(TIMEOUT.as_nanos()).unwrap_or(u64::MAX);
    while (window.is_none() || ready.is_none()) && now_ns() < deadline {
        if window.is_none() && launched.window().is_some() {
            window = Some(now_ns());
        }
        if ready.is_none()
            && let Some(event) = payload.next(POLL)
            && event["event"] == "ready"
        {
            ready = Some(event);
        }
    }
    let pids = launched.tree();
    launched
        .quit(QUIT)
        .map_err(|error| format!("{name} does not quit: {error}"))?;
    let (Some(window), Some(ready)) = (window, ready) else {
        return Err(format!(
            "{name} showed {} within {} s",
            if window.is_none() {
                "no window"
            } else {
                "no ready payload"
            },
            TIMEOUT.as_secs()
        ));
    };
    let ms = |at: u64| at.saturating_sub(started) as f64 / 1e6;
    Ok((
        Round {
            window_ms: ms(window),
            ready_ms: ms(ready["time_ns"].as_u64().unwrap_or(0)),
            grid: (
                ready["cols"].as_u64().unwrap_or(0),
                ready["rows"].as_u64().unwrap_or(0),
            ),
            floor_ms: None,
            first_frame_ms: None,
            floor_first_frame_ms: None,
        },
        Launch { at, pids },
    ))
}

/// A round of the floor `floor`, launched as the terminal is, of a payload
/// that it never runs, so that a launch by `open` gives it a script as the
/// terminal's does: the time from the launch to its window, in
/// milliseconds, and the launch; then quit.
fn floor_round(
    floor: &Terminal,
    binary: &std::path::Path,
    home: &std::path::Path,
) -> Result<(f64, Launch), String> {
    let payload =
        Payload::new(binary, &["rest"]).map_err(|error| format!("the payload: {error}"))?;
    let at = SystemTime::now();
    let started = now_ns();
    let launched = terminal::launch("floor", floor, payload.command(), home, &[])
        .map_err(|error| format!("the floor does not launch: {error}"))?;
    // The window looked for as often as the terminal's is.
    let deadline = started + u64::try_from(TIMEOUT.as_nanos()).unwrap_or(u64::MAX);
    let mut window = None;
    while window.is_none() && now_ns() < deadline {
        if launched.window().is_some() {
            window = Some(now_ns());
        } else {
            thread::sleep(POLL);
        }
    }
    let pids = launched.tree();
    launched
        .quit(QUIT)
        .map_err(|error| format!("the floor does not quit: {error}"))?;
    let window = window
        .ok_or_else(|| format!("the floor showed no window within {} s", TIMEOUT.as_secs()))?;
    Ok((
        window.saturating_sub(started) as f64 / 1e6,
        Launch { at, pids },
    ))
}

/// The time from `launch` to the first frame of its processes that the
/// display showed, of a trace that began at `began` and its surfaces
/// `surfaces`, in milliseconds; none of no frame of theirs.
fn first_frame_ms(surfaces: &Table, began: SystemTime, launch: &Launch) -> Option<f64> {
    let from = offset(began, launch.at);
    first_shown(surfaces, &launch.pids, from).map(|at| at.saturating_sub(from) as f64 / 1e6)
}

/// Where `at` falls in a trace that began at `began`, in nanoseconds.
fn offset(began: SystemTime, at: SystemTime) -> u64 {
    at.duration_since(began).map_or(0, |since| {
        u64::try_from(since.as_nanos()).unwrap_or(u64::MAX)
    })
}

/// When the display first showed a frame of one of the processes `pids`
/// from `from` on, of the trace's surfaces `surfaces`, whose labels name
/// each surface's frames as `Surface 294 (lokyr (25540):Frame 2:Surface
/// 291/…)`: none of no frame of theirs, as the record names none of a
/// window of AppKit's drawing alone.
fn first_shown(surfaces: &Table, pids: &[libc::pid_t], from: u64) -> Option<u64> {
    let (start, label) = (surfaces.column("start")?, surfaces.column("event-label")?);
    let marks: Vec<String> = pids.iter().map(|pid| format!("({pid}):Frame ")).collect();
    surfaces
        .rows
        .iter()
        .filter_map(|row| {
            let at = row[start].number()?;
            let text = row[label].fmt.as_deref()?;
            (at >= from && marks.iter().any(|mark| text.contains(mark.as_str()))).then_some(at)
        })
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ttybench::xctrace::Cell;

    fn cell(text: &str) -> Cell {
        Cell {
            text: Some(text.into()),
            fmt: Some(text.into()),
        }
    }

    #[test]
    fn a_first_frame_is_the_first_surface_of_its_processes_from_its_launch() {
        let surfaces = Table {
            columns: ["start", "event-label"].map(String::from).to_vec(),
            rows: vec![
                // Another process's, and the window server's own.
                vec![
                    cell("100"),
                    cell("Surface 1 (Code Helper (9):Frame 5:Surface 2)"),
                ],
                vec![cell("150"), cell("Surface 917")],
                // A frame of the terminal's before its launch, of a copy
                // that ran before: not its.
                vec![
                    cell("180"),
                    cell("Surface 3 (lokyr (40):Frame 9:Surface 4)"),
                ],
                // Its first, composed with another app's, then its next.
                vec![
                    cell("300"),
                    cell(
                        "Surface 294 (lokyr (40):Frame 2:Surface 291/Code Helper (9):Frame 6:Surface 5)",
                    ),
                ],
                vec![
                    cell("320"),
                    cell("Surface 6 (lokyr (40):Frame 3:Surface 7)"),
                ],
            ],
        };
        assert_eq!(first_shown(&surfaces, &[41, 40], 200), Some(300));
        // A process of no frame of its own, as AppKit's drawing alone.
        assert_eq!(first_shown(&surfaces, &[77], 0), None);
        // A pid that another's holds as its prefix is not it.
        assert_eq!(first_shown(&surfaces, &[4], 0), None);
    }
}
