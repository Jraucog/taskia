# ADR-001: Full-Stack Pure-Rust Migration of Taskia

## Context

Taskia originally ran as a two-language stack:
- **Backend:** Python 3.12 + Django 6 + DRF + SimpleJWT + SQLite (`backend/`)
- **Frontend:** TypeScript + React 19 + Vite PWA + Tailwind CSS (`frontend/`)

This split duplicated domain logic across Python and TypeScript (SLA calculations, scheduling rules, program catalogs, search normalization), incurred runtime overhead, and lacked compile-time API contract verification.

## Decision

Migrate 100% of Taskia to a **3-crate Pure-Rust Cargo Workspace** (`edition = "2024"`, `unsafe_code = "forbid"`):

```
taskia/
├── Cargo.toml                     # Workspace root + strict ECC Clippy lints
├── crates/
│   ├── taskia-shared/             # Shared domain models, DTOs, SLA, Skill Tree, Anxiety, Anki, Vision/GrillMe, Badges, Breathing, Coaches, 13 Default Programs
│   ├── taskia-server/             # Axum 0.8 + Tokio + SQLx (SQLite) + Argon2id (with transparent Django PBKDF2-SHA256 upgrade) + JWT + OpenAPI Swagger UI + Rate Limiting + Static PWA Hosting
│   └── taskia-web/                # Leptos 0.7 CSR WebAssembly (wasm32-unknown-unknown) + web-sys Web Audio / Canvas / Haptics / SpeechSynthesis / LocalStorage Sync + 7 Themes + PWA
└── docs/
    ├── architecture-rust-migration.md
    └── tdd/rust-migration.tdd.md
```

## Key Architectural Guarantees

1. **Zero Duplication, Compile-Time Contracts:** `taskia-shared` compiles identically on `x86_64` native (server) and `wasm32-unknown-unknown` (browser). All API DTOs use exact `snake_case` JSON parity.
2. **Legacy Data Preservation:** Existing Django SQLite data (`Joshua`, 38 habits, logs) is migrated seamlessly into `data/taskia.db`. Legacy `pbkdf2_sha256` Django password hashes verify transparently and auto-upgrade to Argon2id on first login.
3. **100% Feature Parity:**
   - 7-day rolling SLA engine, strict sequential program auto-reset (Brian Tracy 21d), habit sharing & plan sharing with collaborator auto-inheritance
   - 13 official programs (including Impulse Anxiety Protocol) + JSON Program Injector
   - 9-level RPG Skill Tree (4 pillars: Physical, Cognitive, Zen, Discipline)
   - Anxiety Hub: GAD-7 & Burnout clinical assessments, daily check-ins, SLA-vs-Anxiety correlation engine, Grounding 5-4-3-2-1 + 60s Sigh + Reframing SOS, Zen Bubble Pop, Color Harmony, Canvas Zen Path Tracing (`∞`)
   - Breathing Trainer (Box 4-4-4-4, Physiological Sigh, 4-7-8) + Web Audio 528Hz/432Hz/396Hz/352Hz synthesis
   - Anki Interactive SRS Flashcards (20 cards, TTS, shadowing, keyboard shortcuts, accent-insensitive search)
   - Vision Board 3P, Grill Me 4-step adversarial coach, Brian Tracy 10 Goals reference editor
   - 7 complete CSS themes (`dark`, `light`, `cyberpunk`, `emerald`, `dracula`, `saiyan`, `saiyan-light`)
   - Offline-first localStorage cache, pending sync queue, JSON backup export/import, PWA manifest & Service Worker
4. **ECC Engineering Standards:**
   - Strictly TDD (`RED -> GREEN -> REFACTOR`) with `#[test]`, `rstest`, `proptest`, and async HTTP integration tests (`cargo llvm-cov` >= 80% coverage)
   - Zero `unsafe`, zero production `unwrap()`/`expect()`, `thiserror` typed errors, parameterized SQLx queries, Argon2id + JWT, rate limiting, security headers
   - Multi-agent ECC verification (`ecc-rust-reviewer`, `ecc-security-reviewer`, 6-phase `verification-loop`)
