//! End-to-end tests that run the real `vcse` binary against generated
//! fixture saves.

use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use vcsave::SaveFile;

/// A temporary directory removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "vcse-cli-tests-{}-{tag}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes a synthetic save into `dir` and returns its path.
fn fixture(dir: &TempDir) -> PathBuf {
    let path = dir.path().join("GTAVCsf1.b");
    std::fs::write(&path, vcsave::testing::synthetic_bytes()).expect("write fixture");
    path
}

/// Runs `vcse` and returns (stdout, stderr, success).
fn run(args: &[std::ffi::OsString]) -> (String, String, bool) {
    Command::new(env!("CARGO_BIN_EXE_vcse"))
        .args(args)
        .output()
        .map(|out| {
            (
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
                out.status.success(),
            )
        })
        .expect("spawn vcse")
}

fn os(value: &str) -> std::ffi::OsString {
    value.into()
}

#[test]
fn help_exits_zero() {
    for args in [
        vec!["--help"],
        vec!["edit", "--help"],
        vec!["update", "--help"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_vcse"))
            .args(&args)
            .output()
            .expect("spawn vcse");
        assert!(out.status.success(), "vcse {args:?} --help failed");
    }
}

#[test]
fn info_prints_summary() {
    let dir = TempDir::new("info");
    let save = fixture(&dir);
    let (stdout, stderr, ok) = run(&[os("info"), save.clone().into_os_string()]);
    assert!(ok, "info failed: {stderr}");
    assert!(stdout.contains("Money:       $25000"), "got: {stdout}");
    assert!(stdout.contains("Checksum:    OK"), "got: {stdout}");
}

#[test]
fn info_json_is_parseable() {
    let dir = TempDir::new("info-json");
    let save = fixture(&dir);
    let (stdout, stderr, ok) = run(&[os("info"), os("--json"), save.clone().into_os_string()]);
    assert!(ok, "info --json failed: {stderr}");
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("stdout is JSON");
    assert_eq!(value["money"], serde_json::json!(25000));
    assert_eq!(value["packages"][0], serde_json::json!(10));
}

#[test]
fn edit_writes_output_and_preserves_original() {
    let dir = TempDir::new("edit-out");
    let save = fixture(&dir);
    let out = dir.path().join("edited.b");
    let (stdout, stderr, ok) = run(&[
        os("edit"),
        save.clone().into_os_string(),
        os("--money"),
        os("999999"),
        os("--output"),
        out.clone().into_os_string(),
    ]);
    assert!(ok, "edit failed: {stderr}");
    assert!(stdout.contains("money: 25000 -> 999999"), "got: {stdout}");

    let edited = SaveFile::open(&out).expect("edited save parses");
    assert!(edited.checksum_ok());
    assert_eq!(edited.money().unwrap(), 999_999);

    let original = SaveFile::open(&save).expect("original still parses");
    assert_eq!(original.money().unwrap(), 25000);
}

#[test]
fn edit_refuses_implicit_in_place_write() {
    let dir = TempDir::new("edit-refuse");
    let save = fixture(&dir);
    let (_, stderr, ok) = run(&[
        os("edit"),
        save.clone().into_os_string(),
        os("--money"),
        os("1"),
    ]);
    assert!(!ok, "edit without target should fail");
    assert!(stderr.contains("refusing"), "got: {stderr}");
}

#[test]
fn edit_force_writes_in_place() {
    let dir = TempDir::new("edit-force");
    let save = fixture(&dir);
    let (stdout, stderr, ok) = run(&[
        os("edit"),
        save.clone().into_os_string(),
        os("--health"),
        os("150"),
        os("--weapon"),
        os("3=17,500"),
        os("--stat"),
        os("peds-killed-in-game=42"),
        os("--fireproof"),
        os("--force"),
    ]);
    assert!(ok, "edit --force failed: {stderr}");
    assert!(stdout.contains("health: 100 -> 150"), "got: {stdout}");

    let edited = SaveFile::open(&save).expect("save parses after edit");
    assert_eq!(edited.player_health().unwrap(), 150.0);
    assert_eq!(
        edited
            .weapon(3)
            .map(|slot| (slot.weapon, slot.ammo))
            .unwrap(),
        (17, 500)
    );
    assert_eq!(
        edited.stat("peds-killed-in-game").unwrap(),
        vcsave::StatValue::U32(42)
    );
    assert!(edited.fireproof().unwrap());
}

#[test]
fn edit_rejects_bad_save() {
    let dir = TempDir::new("edit-bad");
    let bad = dir.path().join("not-a-save.b");
    std::fs::write(&bad, b"definitely not a save file").unwrap();
    let (_, stderr, ok) = run(&[
        os("edit"),
        bad.into_os_string(),
        os("--money"),
        os("1"),
        os("--force"),
    ]);
    assert!(!ok, "editing garbage should fail");
    assert_ne!(stderr, "");
}

#[test]
fn fix_repairs_corrupted_checksum() {
    let dir = TempDir::new("fix");
    let save = fixture(&dir);
    // Corrupt the trailing checksum dword only.
    let mut bytes = std::fs::read(&save).unwrap();
    let last = bytes.len() - 4;
    bytes[last..].fill(0xAA);
    std::fs::write(&save, &bytes).unwrap();
    assert!(!SaveFile::open(&save).unwrap().checksum_ok());

    let (stdout, stderr, ok) = run(&[os("fix"), save.clone().into_os_string(), os("--force")]);
    assert!(ok, "fix failed: {stderr}");
    assert!(stdout.contains("repairing"), "got: {stdout}");

    let repaired = SaveFile::open(&save).unwrap();
    assert!(repaired.checksum_ok());
    assert_eq!(repaired.money().unwrap(), 25000);
}

#[test]
fn version_flag_matches_manifest() {
    let out = Command::new(env!("CARGO_BIN_EXE_vcse"))
        .arg("--version")
        .output()
        .expect("spawn vcse");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(concat!("vcse ", env!("CARGO_PKG_VERSION"))),
        "got: {stdout}"
    );
}
