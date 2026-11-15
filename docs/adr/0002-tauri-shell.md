# ADR 0002 — Tauri v2 shell with a Rust core

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-001
- **Supersedes:** —

## Context

Requirements: a desktop application for Windows, Linux and macOS; UI built with shadcn/ui and Tailwind CSS; backend written in Rust; a single binary-friendly delivery model; strict separation between UI and core logic.

## Decision

Use **Tauri v2** as the desktop shell.

- The UI is a React 19 + TypeScript 5 application bundled by Vite, rendered in the OS WebView (WebView2 / WKWebView / WebKitGTK).
- The core is a Rust crate that owns all game logic, persistence and platform integration.
- The two sides communicate exclusively through Tauri commands (request/response) and Tauri events (push).
- OS-specific behaviour is isolated in `src-tauri/src/platform/{windows,linux,macos}/` behind traits declared in `core::traits`.
- Tauri capabilities are deny-by-default and declared per window in `src-tauri/capabilities/`.

## Consequences

**Positive**

- Rust is a first-class host process, not a sidecar.
- Small binaries and native WebView rendering on all three targets.
- The IPC boundary is explicit and greppable, which is exactly the feature boundary the architecture needs.
- Native window/menu/tray APIs are available without extra runtime.

**Negative**

- Rendering depends on the OS WebView; behaviour differences are a real risk and are the User's to verify.
- Rust + WebView toolchain per OS must be installed on each development machine.
- Capability manifests must be maintained for every new privileged command.

## Rules enforced

1. `src-tauri/src/core` and `features/*/domain` must not import `tauri::` except in `commands/`, `app/` and `core::events`.
2. The UI never performs filesystem, database or process work directly.
3. New privileged access requires a capability entry and an ADR.
4. `platform/` is the only place with OS-conditional code.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Electron | Node backend contradicts the "backend in Rust" requirement |
| Pure Rust GUI (egui/iced) | Contradicts the shadcn/ui + Tailwind requirement |
| Rust sidecar spawned from a Node shell | Two runtimes, two lifecycles, no benefit |
