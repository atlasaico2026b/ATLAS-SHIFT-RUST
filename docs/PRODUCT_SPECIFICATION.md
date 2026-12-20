# ATLAS SHIFT 2.0 — Product Specification

## Project Overview
ATLAS SHIFT 2.0 is a complete rewrite of the ATLAS SHIFT application in Rust, providing a modern, offline-first, Windows desktop application for HR operations management. The application manages employees, 12-hour day/night shifts, missions, leave, vehicles, gas detectors, notes/actions, reports, and settings.

## Core Directives
1. **Preserve the original** ATLAS SHIFT application at `C:\ATLAS-SHIFT-66` — never modify, overwrite, or destroy it.
2. **Full functional parity** — all existing capabilities must be reimplemented in the new version.
3. **Modern UI/UX** — professional, Persian-first, complete RTL support, responsive layouts.
4. **Offline-first** — all data lives on the user's device; backup and restore must work without a backend.
5. **Windows desktop** — Tauri 2 or equivalent desktop integration.
6. **Persian (Farsi) and RTL** — complete interface in Persian, right-to-left layout throughout.
7. **Data portability** — migration from existing data, export formats not locked to the new app.

## Architecture Decision
- **Language**: Rust for application core and business logic
- **Desktop framework**: Tauri 2 (web technologies + Rust backend) or equivalent
- **Frontend**: TypeScript/HTML/CSS with Persian/RTL support
- **Database**: SQLite with IndexedDB fallback for local persistence
- **Build**: cargo-tauri for Windows packaging

## Target Platform
- Windows 10/11 desktop application
- Offline-capable (no runtime CDN, no external font/icon fetches, no server calls)
- Persian RTL user interface
- 12-hour shift worker operations

---
*This specification is a living document. Update as requirements are confirmed and implementation progresses.*