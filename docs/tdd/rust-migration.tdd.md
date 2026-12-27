# TDD Evidence Report — Full-Stack Pure-Rust Migration (`taskia`)

- **Date:** 2026-12-27
- **Source Architecture Plan:** [`docs/architecture-rust-migration.md`](../architecture-rust-migration.md)
- **Methodology:** ECC `tdd-workflow`, `rust-testing`, `rust-patterns`, `security-review`, `verification-loop`
- **Git Backup Tag:** `pre-rust-migration` (`893d46a`)

## 1. User Journeys Validated

1. As an athlete, I can register/login (including seamless migration of legacy Django PBKDF2-SHA256 accounts to Argon2id), refresh JWT tokens, and persist my coach preferences.
2. As a user, I can manage habits (boolean/numeric, specific days, reminders, SLA thresholds), toggle or increment series, and inspect my 7-day rolling SLA compliance & dashboard summary.
3. As a collaborator, I can share single habits or entire `[PlanName]` folders and automatically inherit collaborators when adding new habits to a shared plan.
4. As a disciplined performer, sequential challenges (e.g. Brian Tracy 21 Days) automatically reset to Day 1 if a prior scheduled day was missed.
5. As a learner and bio-hacker, I can run clinical GAD-7/Burnout assessments, SLA-vs-Anxiety correlation, Anki SRS flashcard reviews (accent-insensitive), 9-level RPG Skill Tree, Grill Me 3P validation, Breathing state machines, and deep program search across 13 official programs.
6. As an operator, all API traffic enforces security headers (`nosniff`, `X-Frame-Options: DENY`), parameterized SQLx queries, and sliding-window rate limits (`429 Too Many Requests`), while serving the compiled Rust WASM PWA + OpenAPI/Swagger UI from a single binary.

## 2. TDD RED -> GREEN Checkpoint Evidence

| Stage | Commit | Command | Result |
| :--- | :--- | :--- | :--- |
| `taskia-shared` RED | `7797420` | `cargo test -p taskia-shared` | `FAILED. 0 passed; 44 failed` (`not yet implemented`) |
| `taskia-shared` GREEN | `f49e458` | `cargo test -p taskia-shared && cargo clippy -p taskia-shared --all-targets -- -D warnings && cargo check -p taskia-shared --target wasm32-unknown-unknown` | `ok. 48 passed; 0 failed` (87.48% line cov) — TDD caught substring bug `"no "` matching `"entreno"` in Grill Me validator! |
| `taskia-server` RED | `a1a3aee` | `cargo test -p taskia-server` | `FAILED. 0 passed; 5 failed` (`404` on unimplemented routes) |
| `taskia-server` GREEN | `fabb48e` | `cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` | `ok. 57 passed; 0 failed` (48 shared + 2 unit + 7 async HTTP integration) |
| `taskia-web` WASM Build | `af06c5b` | `cargo clippy -p taskia-web --target wasm32-unknown-unknown -- -D warnings && trunk build --release` | `0 warnings`, Tailwind CSS v4 + `wasm-bindgen` + `wasm-opt -Oz` -> `✅ success` |
| ECC `rust-reviewer` Fixes | `d18d932` | `cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` | Fixed 4 HIGH findings (ephemeral JWT secret, `spawn_blocking` password hashing, owner-only habit mutation, bounded rate limiter) |
| ECC `security-reviewer` Fixes | HEAD | `cargo test --workspace && cargo llvm-cov --workspace --exclude taskia-web --summary-only --fail-under-lines 80` | `ok. 58 passed; 0 failed` (**83.32%** line cov) — Enforced `is_active` check in `AuthUser`, verified-JWT rate limiting, owner-only `share_plan`, and 128-char password bound |

## 3. Test Specification Matrix

| # | Guarantee Proven | Test Target | Type | Result |
|---|---|---|---|---|
| 1 | Daily, specific-days (`0..=6`), and sequential `day_offset` scheduling | `taskia_shared::sla::tests::*` | unit + `rstest` | PASS |
| 2 | 7-day rolling SLA bounded `[0, 100]` for all subsets | `taskia_shared::sla::tests::sla_rate_always_bounded_between_0_and_100` | `proptest` | PASS |
| 3 | Accent-insensitive search normalization has zero uppercase ASCII | `taskia_shared::sla::tests::normalized_search_has_no_uppercase_ascii` | `proptest` | PASS |
| 4 | 9-level RPG Skill Tree XP routing + Brian Tracy 1.5x bonus | `taskia_shared::skill_tree::tests::*` | unit | PASS |
| 5 | GAD-7 & Burnout severity thresholds + SLA-Anxiety relief correlation | `taskia_shared::anxiety::tests::*` | unit + `rstest` | PASS |
| 6 | 20-card Anki deck filtering & SRS Again/Good queue transitions | `taskia_shared::anki::tests::*` | unit | PASS |
| 7 | Grill Me 3P 4-rule validation (with word-boundary `"no"` check) | `taskia_shared::vision::tests::*` | unit | PASS |
| 8 | 16-badge catalog uniqueness & unlock evaluator | `taskia_shared::badges::tests::*` | unit | PASS |
| 9 | Box 4-4-4-4, Physiological Sigh, 4-7-8 state machine transitions | `taskia_shared::breathing::tests::*` | unit + `rstest` | PASS |
| 10 | All 13 official programs embedded & accent-insensitive deep search | `taskia_shared::programs::tests::*` | unit | PASS |
| 11 | Argon2id hashing + legacy Django PBKDF2-SHA256 verification & rehash | `taskia_server::auth::password::tests::*` | unit | PASS |
| 12 | Full Auth lifecycle (`/register`, `/login`, `/refresh`, `/me`, PBKDF2 upgrade) | `api_integration_test::auth_register_login_refresh_and_me_preferences_flow` + `habit_patch_delete_and_legacy_django_password_upgrade` | integration | PASS |
| 13 | Coaches, 13 seeded programs, JSON `/inject/`, and `/enroll/` | `api_integration_test::coaches_and_programs_catalog_inject_and_enroll` | integration | PASS |
| 14 | Habits CRUD, IDOR isolation (404), owner-only share (403), `share_plan`, auto-inheritance, numeric step, metrics | `api_integration_test::habits_crud_toggle_sharing_plan_inheritance_and_metrics` | integration | PASS |
| 15 | Strict 21-day sequential program auto-reset on missed prior day | `api_integration_test::sequential_program_auto_resets_when_previous_day_missed` | integration | PASS |
| 16 | OpenAPI 3.1.0 schema, Swagger UI, Health check, Security headers, 429 rate limit | `api_integration_test::openapi_schema_swagger_docs_and_health_endpoints_work` + `rate_limiting_blocks_burst_traffic_with_429` | integration | PASS |
| 17 | Deactivated user lockout (`401`), forged Bearer token rate-limit isolation, owner-only `share_plan` (`404`), password max length (`400`) | `api_integration_test::security_controls_block_deactivated_users_forged_tokens_and_plan_resharing` | integration | PASS |

## 4. Coverage Summary (`cargo llvm-cov`)

Command: `cargo llvm-cov --workspace --exclude taskia-web --summary-only --fail-under-lines 80`
- **Line Coverage:** **83.32%** (`4161` lines, `694` missed — passes `--fail-under-lines 80` gate)
- **Region Coverage:** **80.82%** (`3842` regions)
- **Known Gap:** `crates/taskia-web` compiles to `wasm32-unknown-unknown` and is verified via `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, `trunk build --release`, and live full-stack E2E smoke test serving `index.html`, `manifest.webmanifest`, and `*.wasm` from `taskia-server`.

## 5. ECC Multi-Agent Audit Summary

| Agent | Focus | Findings Remediated | Final Status |
|---|---|---|---|
| `ecc-rust-reviewer` | Ownership, concurrency, clippy pedantic, unsafe, authz | Ephemeral CSPRNG fallback JWT secret, `spawn_blocking` password hashing, owner-only habit PUT/PATCH/DELETE, bounded rate limiter | **RESOLVED** |
| `ecc-security-reviewer` | OWASP Top 10, SQLi, JWT, authz, DoS | `AuthUser` enforces `users.is_active == 1`, rate limiter verifies JWT signature before keying `auth:{user_id}`, `share_plan` restricts to `h.user_id = ?`, password bounded `6..=128` chars | **RESOLVED** |

