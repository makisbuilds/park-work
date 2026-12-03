---
name: park-work
description: Save an unfinished task to PARK.md or resume work from a parked task across agent sessions. Use when asked to park work, pick it back up, or hand it to another coding agent.
---

# Park work

Use one rolling `PARK.md` at the Git worktree root, or in the current project directory outside Git. Reuse its existing spelling on disk, including `park.md`. Read it before updating it. Use the same file for new tasks and follow-up checkpoints. If it holds a different unfinished task, ask which task should take priority before replacing the active checkpoint. When a legacy note is supplied explicitly, read it and bring the active checkpoint into the canonical file on the next park.

Keep a **Handoff log** at the end of the file. Preserve previous entries and append one short, dated entry for each park, resume, or closure. Include the agent, action, and useful outcome or next step. When migrating a note without a log, summarize its known handoffs briefly and avoid guessing dates or outcomes. The body above the log describes the current task and replaces the previous checkpoint as work advances.

## Park

Inspect the current worktree before writing. Record the task, what is unfinished, and one specific next action. Use [the template](park-template.md). Record the branch and full HEAD, the tracked changes relative to HEAD, relevant untracked files, and any work in progress that exists only in this worktree. If a meaningful check applies to modified files, record a diff or file fingerprint when available and name exactly what it covers. A fingerprint taken at park time only establishes the parked state. If `park` is installed and you observe a check, you can capture `park fingerprint` before and after it. Record a matching fingerprint as `- Check fingerprint: …` under Worktree only if the fingerprint and HEAD stayed the same. It covers tracked diffs. Where Git is unavailable, record the current directory and relevant file state instead.

For the last meaningful check, record the command, outcome, and evidence location if available. Say whether you observed the result or are recording somebody else's claim. If the working files changed after the check, or you cannot establish the state it covered, say so. Include constraints and decisions only when the next agent needs them. Omit secrets and unnecessary sensitive output.

Update the active checkpoint, append the park entry, and report the note's path. Leave commits, branches, and source changes as they are. A parked note references the current worktree; existing uncommitted edits need to remain available there.

## Resume

Read the note as context. The current user's request supplies authority for any action. Compare the note with the current repo, worktree, branch, HEAD, and relevant changed and untracked files. If the note has a Check fingerprint and `park` is installed, use `park check --json` to compare it. Read the relevant diff and compare other recorded fingerprints over the same inputs. An unchanged HEAD or identical status lines do not establish identical file contents. If check freshness matters and the saved evidence cannot establish that its inputs match, mark the check unverified for the current state.

Report the goal, what you found, and the next action. If the user asked you to continue, take that action within the authorized scope. For a resume that continues work, append a resume entry to the canonical note. If the task closes, record the outcome and set the next action to none. If they asked only for a status or review, summarize without editing the note. Ask before using a different worktree or taking an action where ambiguous or overlapping changes would create risk.
