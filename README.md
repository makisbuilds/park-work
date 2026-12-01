# Park Work

**Close the chat. Pick up the work in another agent.**

Park Work is a small, open-source skill for Claude Code, Codex, and OpenCode. It saves the current task to one `PARK.md` per Git worktree. A fresh session can read the note, check what changed, and continue the next step.

```text
Codex       Parked a zero-cap regression test from tasks.md.
Claude Code Resumed, added the test, and parked again. 5 tests passed.
Codex       Matched the diff fingerprint, reran the tests, and closed the task.
```

That round trip ran in a local Git repo, with a fresh Claude Code session in the middle. Both agents used the same file. [See the recorded handoff](examples/round-trip.md). A separate OpenCode test resumed a Codex checkpoint, added a regression test, and parked the result in the same file for Codex to verify.

## Point your agent here

Paste this into Claude Code, Codex, or OpenCode from the project where you want to use Park Work. Replace `<repo URL>` with the link to this repository.

```text
Install Park Work in this project from <repo URL>.
Read AGENTS.md in that repository and follow its install instructions.
```

The agent copies the skill into your project. To install it yourself, use the steps below.

## Install by hand

Clone this repository. In the project where you want to try the skill, copy the entire [`skills/park-work`](skills/park-work/) directory into the appropriate project directory:

| Tool | Copy the skill to | Invoke with |
| --- | --- | --- |
| Claude Code | `.claude/skills/park-work/` | `/park-work` |
| Codex | `.agents/skills/park-work/` | `$park-work` |
| OpenCode | `.opencode/skills/park-work/` | Ask it to use the `park-work` skill |

OpenCode also discovers project skills under `.claude/skills/` and `.agents/skills/`. If Park Work is already installed in either location, use that copy. [OpenCode skill discovery](https://opencode.ai/docs/skills/#discovery)

Start a session in that project. Ask the first agent to park, then open a fresh session in the **same worktree** and ask it to resume:

```text
Park this work. Record the last check and the next concrete action.
```

```text
Resume from PARK.md and continue the next step.
```

When you pause again, use the same command. The current checkpoint is replaced, and the short handoff log stays.

## What goes in the file

- **Goal and next action** so the next session can get started.
- **Worktree, branch, and commit** plus relevant uncommitted changes.
- **Last meaningful check** with the result, its source, and the state it covered when known.
- **Handoff log** with a dated line for each park, resume, or closure.

A branch and commit can stay the same while an unstaged file changes. Park Work asks the next agent to inspect the diff and compare any recorded fingerprints before relying on an earlier check. A parked note references your files, so the next agent needs access to the same checkout or an equivalent copy with those edits.

## Share a handoff that almost worked

If the skill sent an agent to the wrong worktree, lost the next action, or trusted a stale check, open an issue with a small anonymised example. Include what you expected the next agent to do and what it actually did.

[MIT licence](LICENSE)
