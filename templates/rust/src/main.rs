//! Text notes: one WingDrive note per .txt file at the top of a folder (contract 1).
//!
//! A template for compiled adapters. It does what every adapter does:
//!
//! - reads its input document (config, cursor) as JSON on stdin,
//! - prints records only for what changed since the last sync, using the cursor,
//! - prints deletions itself, because the daemon never notices that a file is gone,
//! - prints the cursor last,
//! - exits with status 2 and a message on stderr for a problem the user can fix.
//!
//! `cargo build --release` builds it; `bin/text-notes` (the `entry` in adapter.toml) is where the
//! daemon and `wing adapter test` run it from. See README.md.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde_json::{json, Map, Value};

const CONTRACT: u64 = 1;
const CURSOR_VERSION: u64 = 1;
const MAX_BODY: usize = 200_000;

/// A problem the user can fix: printed on stderr, exit status 2.
#[derive(Debug, PartialEq)]
struct InputError(String);

/// Size and modification time (nanoseconds) of a file at the last sync, by name.
type Known = BTreeMap<String, (u64, u128)>;

fn main() {
	let mut input = String::new();
	if let Err(error) = std::io::stdin().read_to_string(&mut input) {
		eprintln!("cannot read stdin: {error}");
		std::process::exit(2);
	}
	let stdout = std::io::stdout();
	let mut out = stdout.lock();
	match run(&input, &mut out) {
		Ok(()) => {
			let _ = out.flush();
		}
		Err(InputError(message)) => {
			let _ = out.flush();
			eprintln!("{message}");
			std::process::exit(2);
		}
	}
}

/// One run: parses the input document and prints the contract lines to `out`.
fn run(input: &str, out: &mut impl Write) -> Result<(), InputError> {
	let payload: Value = serde_json::from_str(input)
		.map_err(|e| InputError(format!("stdin is not JSON: {e}")))?;
	if payload.get("contract").and_then(Value::as_u64) != Some(CONTRACT) {
		return Err(InputError(format!(
			"expected a contract {CONTRACT} input document on stdin"
		)));
	}
	// Detect mode asks for suggested config values; this adapter has none to offer.
	if payload.get("mode").and_then(Value::as_str) == Some("detect") {
		return Ok(());
	}
	let folder = folder(&payload)?;
	let known = read_cursor(payload.get("cursor").and_then(Value::as_str));
	sync(&folder, &known, out)
}

/// The `folder` config field, with `~` expanded, which must be a folder.
fn folder(payload: &Value) -> Result<PathBuf, InputError> {
	let value = payload
		.get("config")
		.and_then(|c| c.get("folder"))
		.and_then(Value::as_str)
		.ok_or_else(|| InputError("folder is required".into()))?;
	let path = match value.strip_prefix("~/") {
		Some(rest) => std::env::var_os("HOME")
			.map(|home| PathBuf::from(home).join(rest))
			.unwrap_or_else(|| PathBuf::from(value)),
		None => PathBuf::from(value),
	};
	if !path.is_dir() {
		return Err(InputError(format!("{} is not a folder", path.display())));
	}
	Ok(path)
}

/// The files of the last sync, or none when the cursor is missing or from another version, so a
/// format change starts a full sync.
fn read_cursor(raw: Option<&str>) -> Known {
	let Some(state) = raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok()) else {
		return Known::new();
	};
	if state.get("v").and_then(Value::as_u64) != Some(CURSOR_VERSION) {
		return Known::new();
	}
	let mut known = Known::new();
	if let Some(files) = state.get("files").and_then(Value::as_object) {
		for (name, value) in files {
			let size = value.get(0).and_then(Value::as_u64);
			let modified = value
				.get(1)
				.and_then(Value::as_str)
				.and_then(|s| s.parse().ok());
			if let (Some(size), Some(modified)) = (size, modified) {
				known.insert(name.clone(), (size, modified));
			}
		}
	}
	known
}

fn emit(out: &mut impl Write, line: Value) {
	// A closed stdout means the daemon stopped reading; there is nobody left to tell.
	let _ = writeln!(out, "{line}");
}

fn sync(folder: &Path, known: &Known, out: &mut impl Write) -> Result<(), InputError> {
	let entries = std::fs::read_dir(folder)
		.map_err(|e| InputError(format!("cannot read {}: {e}", folder.display())))?;
	let mut paths: Vec<PathBuf> = entries
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "txt"))
		.collect();
	paths.sort();

	let mut files = Known::new();
	for path in &paths {
		let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
			continue;
		};
		let Ok(meta) = path.metadata() else {
			continue;
		};
		let modified = meta
			.modified()
			.ok()
			.and_then(|t| t.duration_since(UNIX_EPOCH).ok())
			.unwrap_or_default();
		let state = (meta.len(), modified.as_nanos());
		files.insert(name.to_string(), state);
		if known.get(name) != Some(&state) {
			emit(
				out,
				json!({ "upsert": "note", "external_id": name, "fields": note(path, modified.as_secs()) }),
			);
		}
	}
	for name in known.keys().filter(|name| !files.contains_key(*name)) {
		emit(out, json!({ "delete": "note", "external_id": name }));
	}

	emit(
		out,
		json!({ "log": "info", "message": format!("{} notes in {}", files.len(), folder.display()) }),
	);
	let mut state = Map::new();
	state.insert("v".into(), json!(CURSOR_VERSION));
	// Nanoseconds do not fit a JSON number exactly, so they travel as text.
	let saved: Map<String, Value> = files
		.iter()
		.map(|(name, (size, modified))| (name.clone(), json!([size, modified.to_string()])))
		.collect();
	state.insert("files".into(), Value::Object(saved));
	emit(out, json!({ "cursor": Value::Object(state).to_string() }));
	Ok(())
}

/// The fields of one note.
fn note(path: &Path, modified_secs: u64) -> Value {
	let bytes = std::fs::read(path).unwrap_or_default();
	let text = String::from_utf8_lossy(&bytes);
	let body: String = text.chars().take(MAX_BODY).collect();
	json!({
		"title": path.file_stem().and_then(|s| s.to_str()).unwrap_or_default(),
		"body": body,
		"words": text.split_whitespace().count(),
		"modified": rfc3339(modified_secs),
	})
}

/// `secs` since the Unix epoch as an RFC 3339 UTC time, without a date library.
fn rfc3339(secs: u64) -> String {
	let days = secs / 86_400;
	let rest = secs % 86_400;
	// Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
	let z = days as i64 + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z.rem_euclid(146_097);
	let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = doy - (153 * mp + 2) / 5 + 1;
	let month = if mp < 10 { mp + 3 } else { mp - 9 };
	let year = yoe + era * 400 + i64::from(month <= 2);
	format!(
		"{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}+00:00",
		rest / 3_600,
		rest % 3_600 / 60,
		rest % 60
	)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn dates_are_rfc3339() {
		assert_eq!(rfc3339(0), "1970-01-01T00:00:00+00:00");
		assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00+00:00");
		assert_eq!(rfc3339(1_764_806_400 + 3_723), "2025-12-04T01:02:03+00:00");
	}

	#[test]
	fn a_cursor_from_another_version_starts_over() {
		assert!(read_cursor(None).is_empty());
		assert!(read_cursor(Some("not json")).is_empty());
		assert!(read_cursor(Some(r#"{"v":2,"files":{"a.txt":[1,"2"]}}"#)).is_empty());
		let known = read_cursor(Some(r#"{"v":1,"files":{"a.txt":[1,"2"]}}"#));
		assert_eq!(known.get("a.txt"), Some(&(1, 2)));
	}
}
