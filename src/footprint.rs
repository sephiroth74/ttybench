//! The GPU's memory in a process's footprint, of Apple's `footprint`: the
//! footprint that the kernel tells counts the memory of the process's GPU
//! too, its surfaces and its buffers, which `footprint -j` tells apart by
//! category, so that a terminal's memory without its GPU's compares of its
//! own data alone.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde::Deserialize;

/// The GPU's memory of each process of `pids` that `footprint` could read,
/// in bytes; a process that it cannot read, of another account, is left
/// out, as the kernel tells nothing of its memory either.
pub fn gpu_bytes(pids: &[libc::pid_t]) -> Result<BTreeMap<libc::pid_t, u64>, String> {
    if pids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let json = TempFile::new();
    let output = Command::new("/usr/bin/footprint")
        .arg("-j")
        .arg(&json.0)
        .args(pids.iter().map(ToString::to_string))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|error| format!("footprint: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "footprint failed: {}",
            stderr.lines().next().unwrap_or("no message")
        ));
    }
    let text =
        fs::read_to_string(&json.0).map_err(|error| format!("footprint's output: {error}"))?;
    parse(&text)
}

/// The GPU's memory of each process that `footprint -j`'s output tells.
fn parse(json: &str) -> Result<BTreeMap<libc::pid_t, u64>, String> {
    let output: Output =
        serde_json::from_str(json).map_err(|error| format!("footprint's output: {error}"))?;
    Ok(output
        .processes
        .into_iter()
        .map(|process| {
            let gpu = process
                .categories
                .iter()
                .filter(|(name, _)| is_gpu(name))
                .map(|(_, category)| category.dirty)
                .sum::<u64>();
            (process.pid, gpu * output.bytes_per_unit)
        })
        .collect())
}

/// Whether a category of `footprint` holds the GPU's memory: IOSurface's
/// and IOAccelerator's, the GPU's carveout, and what the graphics ledger
/// counts, such as the GPU's memory that the process owns without mapping
/// it.
fn is_gpu(category: &str) -> bool {
    category.starts_with("IOAccelerator")
        || category.starts_with("IOSurface")
        || category.starts_with("GPU ")
        || category.ends_with("(graphics)")
}

/// What ttybench reads of `footprint -j`'s output.
#[derive(Deserialize)]
struct Output {
    #[serde(rename = "bytes per unit")]
    bytes_per_unit: u64,
    processes: Vec<Process>,
}

/// A process of `footprint -j`'s output.
#[derive(Deserialize)]
struct Process {
    pid: libc::pid_t,
    categories: BTreeMap<String, Category>,
}

/// A category of a process's footprint.
#[derive(Deserialize)]
struct Category {
    /// Its share of the footprint, its compressed memory too.
    dirty: u64,
}

/// A file for `footprint` to write, removed as it goes.
struct TempFile(PathBuf);

impl TempFile {
    fn new() -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!("ttybench-footprint-{}-{n}.json", std::process::id());
        Self(std::env::temp_dir().join(name))
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        // None, of a `footprint` that failed before it wrote it.
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `footprint -j`'s output of the Finder and of a shell, a few
    /// categories each, which add up to each one's footprint.
    const OUTPUT: &str = r#"{
      "unit": "byte",
      "bytes per unit": 1,
      "processes": [{
        "name": "Finder",
        "pid": 31308,
        "footprint": 182347776,
        "categories": {
          "Malloc Small": {"dirty": 159072256, "swapped": 0, "clean": 0},
          "CoreAnimation": {"dirty": 13512704, "swapped": 0, "clean": 0},
          "IOAccelerator (graphics)": {"dirty": 5750784, "swapped": 4702208, "clean": 0},
          "Owned physical footprint (unmapped) (graphics)": {"dirty": 2965504, "swapped": 720896, "clean": 0},
          "IOSurface": {"dirty": 966656, "swapped": 212992, "clean": 0},
          "IOAccelerator": {"dirty": 65536, "swapped": 0, "clean": 0},
          "GPU Carveout (reserved)": {"dirty": 0, "swapped": 0, "clean": 0},
          "IOKit": {"dirty": 14336, "swapped": 0, "clean": 0}
        }
      }, {
        "name": "zsh",
        "pid": 17340,
        "footprint": 2769352,
        "categories": {
          "Malloc Small": {"dirty": 2720200, "swapped": 0, "clean": 0}
        }
      }],
      "errors": [],
      "warnings": []
    }"#;

    #[test]
    fn each_process_s_gpu_memory_is_its_gpu_categories() {
        let gpu = parse(OUTPUT).unwrap();
        assert_eq!(gpu.len(), 2);
        assert_eq!(gpu[&31308], 5_750_784 + 2_965_504 + 966_656 + 65_536);
        assert_eq!(gpu[&17340], 0);
    }

    #[test]
    fn the_sizes_are_of_the_output_s_unit() {
        let pages = OUTPUT.replace(r#""bytes per unit": 1"#, r#""bytes per unit": 16384"#);
        assert_eq!(parse(&pages).unwrap()[&31308], 9_748_480 * 16_384);
    }

    #[test]
    fn the_gpu_s_categories_are_told_apart() {
        for name in [
            "IOAccelerator",
            "IOAccelerator (graphics)",
            "IOSurface",
            "GPU Carveout (reserved)",
            "Owned physical footprint (unmapped) (graphics)",
        ] {
            assert!(is_gpu(name), "{name}");
        }
        for name in [
            "Malloc Small",
            "CoreAnimation",
            "IOKit",
            "CG Image",
            "mapped file",
        ] {
            assert!(!is_gpu(name), "{name}");
        }
    }

    #[test]
    fn its_own_process_is_read_and_another_account_s_left_out() {
        let own = libc::pid_t::try_from(std::process::id()).unwrap();
        // launchd, of root, which `footprint` cannot read.
        let gpu = gpu_bytes(&[own, 1]).unwrap();
        assert!(gpu.contains_key(&own), "{gpu:?}");
        assert!(!gpu.contains_key(&1), "{gpu:?}");
    }
}
