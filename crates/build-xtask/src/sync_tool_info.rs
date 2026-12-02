//! `cargo xtask sync-tool-info [--check]`: copies
//! `../gateway-client/crates/gateway-types/src/tool.rs` verbatim into
//! `crates/runvil-plugin-sdk/src/tool_info.rs`, or with `--check` verifies
//! that the two files match byte for byte.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Relative path from the parent workspace directory to the canonical source.
const UPSTREAM_SOURCE: &str = "gateway-client/crates/gateway-types/src/tool.rs";
/// Relative path from this repository's root to the synced SDK copy.
const LOCAL_DEST: &str = "crates/runvil-plugin-sdk/src/tool_info.rs";

/// Copies `tool.rs` into `tool_info.rs`, or with `--check` verifies they match.
pub(crate) fn run(root: &Path, args: &[String]) -> ExitCode {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => {
            eprintln!("usage: cargo xtask sync-tool-info [--check]");
            return ExitCode::from(2);
        }
    };
    let Some(source_path) = upstream_path(root) else {
        eprintln!(
            "error: cannot locate parent directory of {}",
            root.display()
        );
        return ExitCode::FAILURE;
    };
    let source = match read_lf(&source_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("error: cannot read {}: {error}", source_path.display());
            return ExitCode::FAILURE;
        }
    };
    let dest_path = root.join(LOCAL_DEST);
    if check {
        return match read_lf(&dest_path) {
            Ok(committed) if committed == source => {
                println!("{LOCAL_DEST} matches {UPSTREAM_SOURCE}");
                ExitCode::SUCCESS
            }
            Ok(_) => {
                eprintln!(
                    "error: {LOCAL_DEST} differs from ../{UPSTREAM_SOURCE}: run `cargo xtask sync-tool-info`"
                );
                ExitCode::FAILURE
            }
            Err(error) => {
                eprintln!("error: cannot read {LOCAL_DEST}: {error}");
                ExitCode::FAILURE
            }
        };
    }
    match fs::write(&dest_path, source) {
        Ok(()) => {
            println!("wrote {LOCAL_DEST}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: cannot write {LOCAL_DEST}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Resolves `../gateway-client/crates/gateway-types/src/tool.rs` from `root`.
fn upstream_path(root: &Path) -> Option<PathBuf> {
    root.parent().map(|parent| parent.join(UPSTREAM_SOURCE))
}

/// Reads `path` as UTF-8 text and normalizes any CRLF line endings to LF.
fn read_lf(path: &Path) -> Result<Vec<u8>, std::io::Error> {
    let text = fs::read_to_string(path)?;
    Ok(text.replace("\r\n", "\n").into_bytes())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{LOCAL_DEST, UPSTREAM_SOURCE, read_lf, upstream_path};

    #[test]
    fn tool_info_matches_sibling_gateway_types_when_present() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("workspace root exists");
        let dest_path = root.join(LOCAL_DEST);
        assert!(dest_path.is_file(), "{LOCAL_DEST} must exist");
        let Some(source_path) = upstream_path(root) else {
            return;
        };
        if !source_path.is_file() {
            return;
        }
        let source = fs::read(&source_path).expect("sibling tool.rs is readable");
        let committed = fs::read(&dest_path).expect("local tool_info.rs is readable");
        assert_eq!(
            read_lf(&source_path).expect("sibling tool.rs is UTF-8"),
            read_lf(&dest_path).expect("local tool_info.rs is UTF-8"),
            "{LOCAL_DEST} drifted from ../{UPSTREAM_SOURCE}: run `cargo xtask sync-tool-info`"
        );
        assert_eq!(
            committed, source,
            "{LOCAL_DEST} must match ../{UPSTREAM_SOURCE} byte for byte"
        );
    }

    #[test]
    fn read_lf_normalizes_crlf_and_preserves_lf() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("sync-tool-info-test-{}.txt", std::process::id()));
        fs::write(&path, b"one\r\ntwo\nthree\r\n").expect("temp file writes");
        let normalized = read_lf(&path).expect("temp file reads");
        let _removed = fs::remove_file(&path);
        assert_eq!(normalized, b"one\ntwo\nthree\n");
    }
}
