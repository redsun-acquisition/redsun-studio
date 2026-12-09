---
name: setting-up
description: Use this skill right after cloning redsun-studio, or when a build fails because the submodule or the dependencies are missing.
compatibility: Needs git, Rust, Node and uv on Windows, and network access to fetch the submodule and the packages.
---

Rules and check commands are in `AGENTS.md`. This skill only puts a fresh clone in a state where they run.

- [ ] Check that `git`, `cargo`, `node` and `uv` each answer `--version`. Tell the person which one is missing and do not install it. Stop there, unless only `uv` is missing: it is needed only for the session folder recipe, so the other steps can go on.
- [ ] Run `git submodule update --init`.
- [ ] Run `npm install`.
- [ ] Run the checks listed under "Build and check" in `AGENTS.md`: the format check, clippy, the workspace tests, `npx tsc --noEmit` and the debug build. Do not run `npm run tauri dev` or the opt-in test that needs a session folder. The first Rust build takes minutes.
- [ ] Offer the optional aids below, one at a time.

## Optional aids

These are tools some contributors use with their coding agent. Each one changes the person's machine and agent settings. None of them changes the repository, and the repository builds and runs without them.

Ask before each install: "Install <name>? It <what it does>." Install only on a yes, and ask again for the next aid. Ask which agent the person uses, because the commands below are for Claude Code unless a line says otherwise. Do not install an aid the person has not agreed to, and do not run an install command from memory; use the ones below.

### rtk

- Shortens the output of shell commands before the agent reads it.
- Repository: `github.com/rtk-ai/rtk`. Licence: Apache-2.0, with one component (the pipeline engine) under BUSL-1.1.
- Install: `winget install rtk-ai.rtk`, then `rtk init -g` to connect it to Claude Code. Restart the agent afterwards.
- Runs a hook that rewrites each shell command the agent runs. It is not a session-start hook.
- `rtk init -g` also offers to set up `rtk-proxy`, a separate daemon under BUSL-1.1 that works on the agent's provider API traffic, not on shell output. The README says `rtk claude` starts it. The person can decline the offer.
- Works with many agents. The README lists the setup command for each.

### humanizer

- A skill that rewrites text so it reads less like AI-written text.
- Repository: `github.com/blader/humanizer`. Licence: MIT.
- Install in Claude Code, as two separate commands: `/plugin marketplace add blader/humanizer`, then `/plugin install humanizer@humanizer`.
- Runs no code at session start; the repository holds a skill file and no hooks.
- Other agents: `npx skills add blader/humanizer --global --agent codex` for Codex, and `npx skills add blader/humanizer --global --agent '*'` for every agent the Skills CLI supports.

### ponytail

- A skill that asks the agent for the smallest change that solves the task.
- Repository: `github.com/DietrichGebert/ponytail`. Licence: MIT.
- Install in Claude Code, as two separate commands: `/plugin marketplace add DietrichGebert/ponytail`, then `/plugin install ponytail@ponytail`.
- Runs Node scripts through hooks at session start, at subagent start and on every prompt. By default it also writes a cost log per task on the machine after every turn; a plugin setting turns that off.
- Other agents: `codex plugin marketplace add DietrichGebert/ponytail` and `codex plugin add ponytail@ponytail` for Codex, then trust its two hooks in `/hooks`. The README lists more.

### caveman

- A skill that asks the agent for short replies.
- Repository: `github.com/JuliusBrussee/caveman`. Licence: Apache-2.0.
- Install in Claude Code: `claude plugin marketplace add JuliusBrussee/caveman && claude plugin install caveman@caveman`.
- Runs Node scripts through hooks at session start, at subagent start, on every prompt and at session end.
- The skill alone, without the local proxy, is `npx skills add JuliusBrussee/caveman -g`. The README's first command, `npx @caveman-ai/cli@latest`, sets up every agent it finds on the machine and the proxy as well, so use the plugin command or the skill-only command above instead.
- Works with Codex, Gemini CLI, OpenCode and others; see its `INSTALL.md`.

## Gotchas

- A clone made without `--recurse-submodules` fails in `redsun-reports` with a missing schema file under `vendor/redsun/schemas`. `git submodule update --init` fixes it.
- Another project named `rtk` exists on crates.io. After installing, `rtk gain` must show a savings summary; anything else means the wrong program.
