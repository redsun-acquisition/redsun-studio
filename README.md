# Redsun Studio

**Status: early development.** Do not use. Expect breaking changes.

Redsun Studio is a desktop application for managing redsun sessions.

## Build and run

Clone with `git clone --recurse-submodules`, so that `vendor/redsun` is present.

You need Rust with the Microsoft C++ build tools that Rust on Windows requires, Node and the WebView2 runtime, which Windows ships.

```bash
npm install
npm run tauri dev
```

Choose a session folder in the window to see the plugins its Python
environment provides. The first build compiles for several minutes.

## Checks

The commands that check a change are listed in `AGENTS.md`.
