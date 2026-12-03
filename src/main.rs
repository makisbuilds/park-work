use serde_json::json;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "Usage: park check [--json]\n       park fingerprint";

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("park: {error}");
            ExitCode::from(3)
        }
    }
}

fn run() -> Result<u8> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [arg] if arg == "--help" || arg == "-h" => {
            println!("{USAGE}");
            return Ok(0);
        }
        [arg] if arg == "fingerprint" => {
            println!("{}", fingerprint(&worktree()?)?);
            return Ok(0);
        }
        [arg] if arg == "check" => {}
        [arg, option] if arg == "check" && option == "--json" => {}
        _ => return Err(USAGE.into()),
    }

    let root = worktree()?;
    let note_path = find_note(&root)?;
    let note = fs::read_to_string(&note_path)?;
    let worktree_section = section(&note, "Worktree");
    let next_action = section(&note, "Next action").filter(|body| !body.is_empty());

    let branch = git_text(&root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let head = git_text(&root, &["rev-parse", "HEAD"])?;
    let recorded_path = field(worktree_section, "Path");
    let recorded_branch = field(worktree_section, "Branch");
    let recorded_head = field(worktree_section, "HEAD").filter(|value| {
        value.len() == head.len() && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    let recorded_fingerprint =
        field(worktree_section, "Check fingerprint").filter(|value| valid_fingerprint(value));
    let current_fingerprint = recorded_fingerprint
        .map(|_| fingerprint(&root))
        .transpose()?;

    let path_moved = recorded_path
        .filter(|path| Path::new(path).is_absolute())
        .is_some_and(|path| Path::new(path) != root);
    let branch_changed = recorded_branch.is_some_and(|value| value != branch);
    let head_changed = recorded_head.is_some_and(|value| value != head);
    let fingerprint_changed = recorded_fingerprint
        .zip(current_fingerprint.as_deref())
        .is_some_and(|(recorded, current)| recorded != current);

    let mut reasons = Vec::new();
    if path_moved {
        reasons.push("The worktree path differs from the handoff.");
    }
    if branch_changed {
        reasons.push("The branch differs from the handoff.");
    }
    if head_changed {
        reasons.push("HEAD differs from the handoff.");
    }
    if fingerprint_changed {
        reasons.push("The staged or unstaged tracked diff changed since the recorded check.");
    }
    let changed = !reasons.is_empty();
    if recorded_branch.is_none() || recorded_head.is_none() {
        reasons.push("The handoff lacks a branch or full HEAD.");
    }
    if recorded_fingerprint.is_none() {
        reasons.push("The handoff has no supported check fingerprint.");
    }

    let (status, exit_code, summary) = if changed {
        (
            "changed",
            1,
            "The earlier check is unverified for this worktree state.",
        )
    } else if reasons.is_empty() {
        (
            "match",
            0,
            "Branch, HEAD, and tracked-diff fingerprint match the handoff. Other check inputs may have changed.",
        )
    } else {
        (
            "unverified",
            2,
            "The handoff contains insufficient evidence to match an earlier check.",
        )
    };

    if args.len() == 2 {
        println!(
            "{}",
            json!({
                "status": status,
                "note": note_path.file_name().and_then(|name| name.to_str()),
                "branch": branch,
                "head": head,
                "recorded_fingerprint": recorded_fingerprint,
                "current_fingerprint": current_fingerprint,
                "fingerprint_scope": "staged and unstaged tracked diffs",
                "reasons": reasons,
                "next_action": next_action,
            })
        );
    } else {
        for reason in reasons {
            println!("{reason}");
        }
        println!("{summary}");
        if let Some(action) = next_action {
            let safe_action: String = action
                .chars()
                .filter(|character| !character.is_control() || matches!(character, '\n' | '\t'))
                .collect();
            println!("\nNext action:\n{safe_action}");
        }
    }

    Ok(exit_code)
}

fn worktree() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    Ok(PathBuf::from(git_text(
        &cwd,
        &["rev-parse", "--show-toplevel"],
    )?))
}

fn find_note(root: &Path) -> Result<PathBuf> {
    for name in ["PARK.md", "park.md"] {
        let path = root.join(name);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => return Ok(path),
            Ok(_) => return Err(format!("{} is not a regular file", path.display()).into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Err(format!("no PARK.md in {}", root.display()).into())
}

fn section<'a>(note: &'a str, name: &str) -> Option<&'a str> {
    let heading = format!("## {name}");
    let mut start = None;
    let mut offset = 0;
    for line in note.split_inclusive('\n') {
        let trimmed = line.trim_end();
        if let Some(start) = start {
            if trimmed.starts_with("## ") {
                return Some(note[start..offset].trim());
            }
        } else if trimmed == heading {
            start = Some(offset + line.len());
        }
        offset += line.len();
    }
    start.map(|start| note[start..].trim())
}

fn field<'a>(section: Option<&'a str>, label: &str) -> Option<&'a str> {
    let prefix = format!("- {label}:");
    let rest = section?
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(&prefix))?
        .trim_start();
    if let Some(quoted) = rest.strip_prefix('`') {
        return quoted.split_once('`').map(|(value, _)| value);
    }
    let value = match label {
        "HEAD" => rest.split_whitespace().next()?,
        _ => rest.trim_end(),
    };
    (!value.is_empty()).then_some(value)
}

fn valid_fingerprint(fingerprint: &str) -> bool {
    let Some((staged, unstaged)) = fingerprint
        .strip_prefix("git-v1:")
        .and_then(|rest| rest.split_once(':'))
    else {
        return false;
    };
    matches!(staged.len(), 40 | 64)
        && staged.len() == unstaged.len()
        && staged
            .bytes()
            .chain(unstaged.bytes())
            .all(|byte| byte.is_ascii_hexdigit())
}

fn fingerprint(root: &Path) -> Result<String> {
    let args = [
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--no-renames",
        "--no-relative",
        "--binary",
        "--full-index",
        "--ignore-submodules=none",
        "--submodule=short",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        "--diff-algorithm=myers",
        "--no-indent-heuristic",
    ];
    let mut staged_args = args.to_vec();
    staged_args.extend(["--cached", "HEAD", "--"]);
    let mut unstaged_args = args.to_vec();
    unstaged_args.push("--");
    let staged = git_hash(root, &git_output(root, &staged_args)?)?;
    let unstaged = git_hash(root, &git_output(root, &unstaged_args)?)?;
    Ok(format!("git-v1:{staged}:{unstaged}"))
}

fn git(root: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("--no-optional-locks").current_dir(root);
    command
}

fn git_output(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = git(root).args(args).output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {}: {}", args[0], stderr.trim()).into());
    }
    Ok(output.stdout)
}

fn git_text(root: &Path, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8(git_output(root, args)?)?
        .trim_end_matches(['\r', '\n'])
        .to_owned())
}

fn git_hash(root: &Path, bytes: &[u8]) -> Result<String> {
    let mut process = git(root)
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = process
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing git stdin"))?;
    let written = input.write_all(bytes);
    drop(input);
    let output = process.wait_with_output()?;
    written?;
    if !output.status.success() {
        return Err("git hash-object failed".into());
    }
    Ok(String::from_utf8(output.stdout)?.trim_end().to_owned())
}
