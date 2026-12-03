use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static FIXTURES: AtomicUsize = AtomicUsize::new(0);

struct Repo(PathBuf);

impl Repo {
    fn new() -> Self {
        let id = FIXTURES.fetch_add(1, Ordering::Relaxed);
        let repo =
            Self(std::env::temp_dir().join(format!("park-work-test-{}-{id}", std::process::id())));
        fs::create_dir(&repo.0).unwrap();
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("retry.txt", "1000\n");
        repo.git(&["add", "retry.txt"]);
        repo.git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-qm",
            "original",
        ]);
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn write(&self, path: &str, contents: &str) {
        fs::write(self.0.join(path), contents).unwrap();
    }

    fn park(&self, dir: &Path, args: &[&str], expected: i32) -> Output {
        let output = Command::new(env!("CARGO_BIN_EXE_park"))
            .args(args)
            .current_dir(self.0.join(dir))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(expected), "{output:?}");
        output
    }

    fn note(&self, fingerprint: Option<&str>) {
        let head = self.git(&["rev-parse", "HEAD"]);
        let mut note = format!(
            "# Parked work\n\n## Worktree\n\n- Branch: main\n- HEAD: `{}`\n",
            head.trim()
        );
        if let Some(fingerprint) = fingerprint {
            note.push_str(&format!("- Check fingerprint: `{fingerprint}`\n"));
        }
        note.push_str(
            "\n## Next action\n\nReview retry.txt.\nThen rerun the test.\n\n## Handoff log\n",
        );
        self.write("park.md", &note);
    }

    fn fingerprint(&self) -> String {
        let output = self.park(Path::new("."), &["fingerprint"], 0);
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn check_json(&self, dir: &str, expected: i32) -> Value {
        let output = self.park(Path::new(dir), &["check", "--json"], expected);
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn detects_changed_contents_even_when_head_and_status_stay_identical() {
    let repo = Repo::new();
    repo.write("retry.txt", "900\n");
    let parked_fingerprint = repo.fingerprint();
    repo.note(Some(&parked_fingerprint));
    fs::create_dir(repo.0.join("nested")).unwrap();
    let parked_status = repo.git(&["status", "--short"]);
    let parked_head = repo.git(&["rev-parse", "HEAD"]);
    let matching = repo.check_json("nested", 0);
    assert_eq!(matching["status"], "match");
    assert!(matching["note"]
        .as_str()
        .unwrap()
        .eq_ignore_ascii_case("PARK.md"));
    assert_eq!(matching["current_fingerprint"], parked_fingerprint);
    assert_eq!(
        matching["next_action"],
        "Review retry.txt.\nThen rerun the test."
    );

    repo.write("retry.txt", "100\n");
    assert_eq!(repo.git(&["status", "--short"]), parked_status);
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), parked_head);
    let changed = repo.check_json(".", 1);
    assert_eq!(changed["status"], "changed");
    assert_ne!(changed["current_fingerprint"], parked_fingerprint);
}

#[test]
fn detects_a_staged_change_hidden_by_the_worktree_copy() {
    let repo = Repo::new();
    let before = repo.fingerprint();
    repo.note(Some(&before));
    repo.write("retry.txt", "200\n");
    repo.git(&["add", "retry.txt"]);
    repo.write("retry.txt", "1000\n");
    assert!(repo.git(&["diff", "HEAD"]).is_empty());
    assert_eq!(repo.check_json(".", 1)["status"], "changed");
}

#[test]
fn missing_check_evidence_is_unverified_and_saved_actions_are_not_executed() {
    let repo = Repo::new();
    repo.note(None);
    let mut note = fs::read_to_string(repo.0.join("park.md")).unwrap();
    note = note.replace("Review retry.txt.", "`touch was-executed`");
    repo.write("park.md", &note);
    let unverified = repo.check_json(".", 2);
    assert_eq!(unverified["status"], "unverified");
    assert!(unverified["current_fingerprint"].is_null());
    assert!(unverified["next_action"]
        .as_str()
        .unwrap()
        .contains("touch was-executed"));
    assert!(!repo.0.join("was-executed").exists());

    repo.git(&["switch", "-qc", "different"]);
    assert_eq!(repo.check_json(".", 1)["status"], "changed");
}
