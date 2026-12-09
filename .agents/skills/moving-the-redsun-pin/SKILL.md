---
name: moving-the-redsun-pin
description: Use this skill when redsun-studio has to read a newer redsun, for example after redsun changed a report or moved its schema files.
compatibility: Needs git, Rust, Node and uv on Windows, and network access to fetch redsun.
---

Rules and check commands are in `AGENTS.md`, including the invariant that the pin moves in a commit that holds the pin and only the changes the move needs. Work on a branch named by the convention there.

- [ ] Check out the new commit in `vendor/redsun`: `git -C vendor/redsun fetch`, then `git -C vendor/redsun checkout <commit>`.
- [ ] Open `crates/redsun-reports/src/lib.rs`. If redsun moved a schema file under `vendor/redsun/schemas`, fix the three `schema` paths there.
- [ ] Make a session folder at the new commit with the recipe in `AGENTS.md`. In it, save the three reports again into `crates/redsun-reports/tests/data/`, as `plugins.json`, `describe.json` and `check.json`:
  - `uv run --no-sync python -m redsun plugins`
  - `uv run --no-sync python -m redsun describe redsun`
  - `uv run --no-sync python -m redsun check <session file>`
- [ ] Regenerate `src/bindings/studio.ts` with the command in `AGENTS.md`.
- [ ] Run the workspace tests and `npx tsc --noEmit`, as listed in `AGENTS.md`.
- [ ] Where a type changed, update `src/messages.ts` or the screen in `src/`. Walk the screen with the `running-the-app` skill.
- [ ] In `AGENTS.md`, change the commit named in the `vendor/redsun` row of the layout table.
- [ ] Commit the pin, the saved reports, the bindings and the edits they needed as one commit, with nothing unrelated in it. The pin is not committed alone because the workspace would not build between two commits.

## Gotchas

- A new named type in the plugins schema must be added by hand to the list of types in `crates/studio-core/tests/bindings.rs`. The test writes only the types on that list, so `tsc` otherwise fails with `Cannot find name`.
- The saved reports must come from the same commit as the pin. A session folder made at an older commit saves old reports, and the tests still pass against the old types.
- A report that no longer parses means its shape changed, and the screen needs a look. Do not edit the saved file to make it parse.
- `redsun describe` can exit with code 1 and still print a full report on standard output. That is not a failure; save the output.
- `redsun --example` opens a window and prints no report. Write a small session file by hand for `check`; `vendor/redsun/docs/reference/command-line.md` describes the commands.
- Save each report with a redirect in Git Bash. Windows PowerShell 5.1 writes UTF-16, which the parser rejects.
