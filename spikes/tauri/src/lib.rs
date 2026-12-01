//! Shared helpers for the S7 probes: where they keep their throwaway state and
//! how they report results.

use std::path::{Path, PathBuf};

/// Directory holding the probe database, results and logs.
///
/// `S7_DATA_DIR` overrides it; otherwise it is a temporary directory, so a
/// probe run never writes inside the checkout.
pub fn data_dir() -> PathBuf {
    let dir = std::env::var_os("S7_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("s7-tauri-spike"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// A SQLite URL for `path`, with the forward slashes SQLx expects.
pub fn sqlite_url(path: &Path) -> String {
    format!("sqlite:{}", path.display().to_string().replace('\\', "/"))
}

/// Writes one results document, overwriting the previous run.
pub fn write_results(name: &str, contents: &[u8]) -> PathBuf {
    let path = data_dir().join(format!("{name}.json"));
    if let Err(err) = std::fs::write(&path, contents) {
        eprintln!("could not write {}: {err}", path.display());
    }
    path
}

/// Appends one line to a probe log, ignoring a missing directory.
pub fn log_line(path: &Path, line: &str) {
    use std::io::Write as _;

    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}
