# Agent guide

Redsun Studio is a desktop application (Rust core, Tauri 2, Solid 2.0) that
manages redsun sessions. This file holds the rules for agents and
contributors. No other file restates them.

## Repository layout

| Path | Responsibility |
| --- | --- |
| `Cargo.toml` | Cargo workspace root |
| `crates/redsun-reports` | Rust types generated from the redsun report schemas, with real reports under `tests/data/` |
| `crates/studio-core` | runs `python -m redsun plugins` in a session folder with a time limit and returns the report or one named `Failure`; `src/bin/stand_in.rs` is the test stand-in for Python |
| `vendor/redsun` | git submodule of redsun, pinned to commit `65124500` |
| `AGENTS.md` | the rules for agents and contributors |
| `CLAUDE.md` | the single line `@AGENTS.md` |

Later changes add their rows here.

## Build and check

After cloning, run `git submodule update --init`. A clone without its
submodule does not build.

Run `cargo test -p redsun-reports` to parse the saved real reports with the
generated types, and `cargo test -p studio-core` to run the core against a
stand-in program. One more test reads a real session folder and is skipped
unless asked for: `STUDIO_SESSION_FOLDER=<session folder> cargo test -p
studio-core --test real -- --ignored`. Later changes add each command here as
it becomes runnable.

## A session folder to test against

Make it outside the repository, in an empty folder such as `session-a`, with
the redsun commit from `git -C vendor/redsun rev-parse HEAD`:

```bash
uv init --bare --python 3.11
uv add "redsun @ git+https://github.com/redsun-acquisition/redsun@<full commit hash>"
```

Run `uv run --no-sync python -m redsun plugins` in it to get a real report.
`redsun --example` opens a window and prints no report, so write a small
session file for `check`.

## Invariants

- Studio never imports redsun and never parses standard error. It runs the
  `redsun` command and reads the JSON report from standard output.
- Only Rust reads redsun's JSON.
- `src/bindings/studio.ts` and the types of `redsun-reports` are generated.
  Never edit them by hand.
- What differs per platform sits in one function, so another platform adds a
  branch there.
- Every failure is a named case of `Failure` with its own sentence on the
  screen.
- The submodule pin moves in a commit of its own.

## Conventions

- Commits are one line in Conventional Commits form, imperative, with no
  body and no attribution line. Branches are named `<type>/<name>`, with a
  few lowercase words joined by hyphens. Pull request text is a list of
  one-line bullets with no attribution.
- No em or en dashes and no arrow characters in any file. Write `-` and `->`.
- Every test has a one-line doc comment saying what it checks.
- Make the smallest change that fully solves the task.
- Nothing personal in any file, and no `.claude/settings.json` in the
  repository.

## Updating this guide

A change that makes a line here untrue updates the line in the same pull
request.
