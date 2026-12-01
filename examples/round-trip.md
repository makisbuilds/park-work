# One task across two agents

This is a condensed account of the local Park Work demo. The worktree path and Git IDs are omitted.

The feature was an optional maximum retry delay. Claude Code first implemented the cap. Codex resumed the work, made negative caps raise `ValueError`, and recorded a follow-up in `tasks.md`.

> Add a unit test for an explicit zero cap. Call `retry_delay_ms(10, max_seconds=0)` and assert that the result is zero. Run the full suite, then mark this task complete.

Codex parked the follow-up in the worktree's existing `PARK.md`. A fresh Claude Code session opened that note and the task list, matched the recorded feature diff fingerprint, and ran the four existing tests. It added the boundary test:

```python
def test_zero_cap_returns_zero(self):
    self.assertEqual(retry_delay_ms(10, max_seconds=0), 0)
```

Claude Code ran the suite, checked off the task, and updated the same `PARK.md` for Codex. Codex independently matched the new feature diff fingerprint, reviewed the changes, ran all five tests, and recorded closure. `git diff --check` passed. Work stayed uncommitted throughout the round trip.

## Handoff log excerpt

- 2026-12-01 · Codex · Parked the zero-cap test from `tasks.md`.
- 2026-12-01 · Claude Code · Resumed from a matching checkpoint. Four tests passed before the edit.
- 2026-12-01 · Claude Code · Added the test, checked off the task, and parked for Codex. Five tests passed.
- 2026-12-01 · Codex · Verified the new diff and five passing tests, then closed the handoff.
