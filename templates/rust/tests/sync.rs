//! Runs the built adapter the way the daemon does: input document on stdin, lines on stdout.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

fn run(input: &Value) -> (i32, Vec<Value>, String) {
	let mut child = Command::new(env!("CARGO_BIN_EXE_text-notes"))
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.unwrap();
	child
		.stdin
		.take()
		.unwrap()
		.write_all(input.to_string().as_bytes())
		.unwrap();
	let output = child.wait_with_output().unwrap();
	let lines = String::from_utf8(output.stdout)
		.unwrap()
		.lines()
		.map(|line| serde_json::from_str(line).unwrap())
		.collect();
	(
		output.status.code().unwrap_or(-1),
		lines,
		String::from_utf8(output.stderr).unwrap(),
	)
}

fn upserts(lines: &[Value]) -> Vec<String> {
	lines
		.iter()
		.filter(|l| l["upsert"] == "note")
		.map(|l| l["external_id"].as_str().unwrap().to_string())
		.collect()
}

#[test]
fn syncs_only_what_changed_and_reports_deletions() {
	let dir = tempdir();
	std::fs::write(dir.join("a.txt"), "one two").unwrap();
	std::fs::write(dir.join("b.txt"), "three").unwrap();
	std::fs::write(dir.join("c.md"), "skipped").unwrap();
	let input = |cursor: Option<&str>| {
		json!({ "contract": 1, "config": { "folder": dir.display().to_string() }, "cursor": cursor })
	};

	let (code, lines, _) = run(&input(None));
	assert_eq!(code, 0);
	assert_eq!(upserts(&lines), ["a.txt", "b.txt"]);
	let a = lines.iter().find(|l| l["external_id"] == "a.txt").unwrap();
	assert_eq!(a["fields"]["title"], "a");
	assert_eq!(a["fields"]["words"], 2);
	let cursor = lines.last().unwrap()["cursor"].as_str().unwrap().to_string();

	// Nothing changed: no records, the same cursor.
	let (_, again, _) = run(&input(Some(&cursor)));
	assert!(upserts(&again).is_empty());

	std::fs::remove_file(dir.join("b.txt")).unwrap();
	let (_, after, _) = run(&input(Some(&cursor)));
	assert!(after
		.iter()
		.any(|l| l["delete"] == "note" && l["external_id"] == "b.txt"));
	assert!(after.last().unwrap().get("cursor").is_some(), "cursor last");
}

#[test]
fn a_missing_folder_is_an_input_error() {
	let (code, lines, stderr) = run(&json!({ "contract": 1, "config": { "folder": "/no/such/folder" } }));
	assert_eq!(code, 2);
	assert!(lines.is_empty());
	assert!(stderr.contains("is not a folder"), "{stderr}");
	let (code, _, stderr) = run(&json!({ "contract": 2, "config": {} }));
	assert_eq!(code, 2);
	assert!(stderr.contains("contract 1"), "{stderr}");
}

fn tempdir() -> std::path::PathBuf {
	let dir = std::env::temp_dir().join(format!(
		"text-notes-test-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.unwrap()
			.as_nanos()
	));
	std::fs::create_dir_all(&dir).unwrap();
	dir
}
