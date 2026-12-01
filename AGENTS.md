# Install Park Work for the user

Apply these instructions when the user asks to install or update Park Work. Their current project is the install target unless they name a different destination. Reading this repository by itself does not request an install.

1. Identify the target project and agent. Install for the current agent by default. Install for multiple agents if requested. Use the Git worktree root, or the project directory if it is outside Git.
2. Find [the skill directory](skills/park-work/) in this repository. If working from a link, check out the linked source in a temporary location or retrieve the files from the same revision. Use the ref the user specified, if any.
3. Copy the skill directory, including [SKILL.md](skills/park-work/SKILL.md) and the [park template](skills/park-work/park-template.md), into the appropriate project path.

   | Agent | Destination |
   | --- | --- |
   | Claude Code | `.claude/skills/park-work/` |
   | Codex | `.agents/skills/park-work/` |
   | OpenCode | `.opencode/skills/park-work/` |

   OpenCode also reads project skills in `.claude/skills/` and `.agents/skills/`. Reuse a compatible copy if available. For a combined installation, add the Claude Code or Codex copy first so OpenCode can reuse it.

4. If the destination already matches the source, report that it is installed. If it differs, preserve it unless the user asked to update the existing installation. Use a personal skills directory only when the user requests an installation across projects.
5. Verify the two installed files match the source. Tell the user the destination and how to invoke it in a fresh session. Use `/park-work` in Claude Code or `$park-work` in Codex. In OpenCode, ask it to use the `park-work` skill.

Installation only copies the skill files. Create or edit the project's `PARK.md` when the user asks to park or resume work.
