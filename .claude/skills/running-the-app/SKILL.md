---
name: running-the-app
description: Use this skill when a change to the redsun-studio window has to be seen working, or when asked to run, start or screenshot the application.
compatibility: Needs Rust, Node and uv on Windows with the WebView2 runtime, and a person to use the system folder dialog.
---

Rules and commands are in `AGENTS.md`. The screen has no automated tests, so this walk is the check.

- [ ] Make three folders outside the repository: `session-a`, a session folder with redsun, from the recipe in `AGENTS.md`; `session-b`, made with the same commands without the `uv add` line and followed by `uv sync`, so it has an environment and no redsun; and an empty folder.
- [ ] Run `npm run tauri dev`. It does not return, so start it in the background. The first build compiles Tauri and takes minutes.
- [ ] Walk each state below with the button "Choose a session folder", and compare what the window shows.

| Pick | The window shows |
| --- | --- |
| `session-a` | The folder path, then `redsun` with its version, then a table with at least one plugin and its entries listed under group headings. |
| `session-b` | `redsun could not start in this folder's environment. It may not be installed, or a package it needs may be missing or broken.` with Python's message below it. |
| The empty folder | `This folder has no Python environment. Redsun Studio looked for` and the path of the Python it looked for. |
| Cancel the dialog while a report is shown | The report stays as it was. |
| `session-a`, then at once the empty folder | The empty folder's result stays, even though `session-a` answers later. |
| Any folder, in a release build | No console window flashes while the folder is read. |
| An error that is none of the five named failures | `Redsun Studio could not read this folder.` with the error below it. |
| A report that lists refusals | The heading `Refused` with a table of kind, where and message. When the report has no plugins, the plugins table is not drawn. |

- [ ] Stop the application and the dev server. Confirm that port 1420 is free.
- [ ] For a pull request, take a screenshot of the report and of one failure.

## Gotchas

- The console window check needs a release build. A debug build, which is what `npm run tauri dev` runs, has a console of its own, so a child process shares it and nothing flashes whether or not the code hides the window. Build with `npm run tauri build -- --no-bundle`, which builds in release mode, and start `target/release/redsun-studio.exe`.
- The system folder dialog needs a person. An agent cannot click it; ask the person to pick the folders and to say what the window shows.
- The last state cannot come from a folder. To see it, temporarily make `src/App.tsx` call a Tauri command that does not exist; the detail then reads `Command <name> not found`. Undo the edit afterwards.
- The refusals state cannot come from a real folder either. To see it, temporarily make `src/App.tsx` use a hard-coded report in place of the `invoke` result, with one or two entries in `refusals`, once with a plugin and once with `plugins` empty. Undo the edit afterwards.
- The failures `command_failed`, `timed_out` and `output_not_readable` need a redsun that misbehaves. The tests in `crates/studio-core/tests/run.rs` cover them with a stand-in program, so the walk does not.
