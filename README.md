# TASKIA — The High-Performance & Bio-Hacking Operating System (100% Pure Rust ⚡🦀)

> **No es otro to-do list ni un tracker pasivo de hábitos.**  
> **TASKIA v2.0** es un **Sistema Operativo de Rendimiento, SLAs de Hábitos y Bio-Hacking**, migrado **100% a Rust** (Backend nativo + Frontend WebAssembly PWA + Motor de Dominio Compartido, cero Python, cero Node.js).

---

## 🏗️ Arquitectura Cargo Workspace (3 Crates Pure-Rust)

```text
taskia/
├── Cargo.toml                     # Workspace Rust Edition 2024 (unsafe_code = forbid, clippy::pedantic)
├── data/taskia.db                 # Base SQLite migrada con datos reales y seed oficial
├── docs/
│   ├── architecture-rust-migration.md
│   └── tdd/rust-migration.tdd.md  # Reporte de evidencia TDD (ECC Step 8)
└── crates/
    ├── taskia-shared/             # Dominio, DTOs, Motor SLA 7D, RPG Skill Tree, GAD-7/Burnout, Anki SRS, Vision 3P + Grill Me, 16 Logros, Respiración, 13 Programas
    ├── taskia-server/             # Axum 0.8 + Tokio + SQLx SQLite + Argon2id (con upgrade transparente desde PBKDF2 Django) + JWT + Swagger UI + Rate Limiting + Hosting SPA/PWA
    └── taskia-web/                # Leptos 0.7 CSR WebAssembly (wasm32-unknown-unknown) + web-sys Web Audio 528Hz/432Hz/Binaural + Canvas 2D + Vibration + TTS + 7 Temas Tailwind v4 + PWA Offline-First
```

---

## 🚀 Características Completas

- **📊 Motor SLA Rodante de 7 Días:** Consistencia por umbrales configurables (50%–100%, default 85%), estado Saludable vs En Riesgo, y reinicio estricto automático para retos secuenciales (Reto 21 Días de Brian Tracy).
- **👥 Colaboración & Planes Compartidos:** Compartir hábitos individuales (`POST /api/habits/{id}/share/`), planes completos (`POST /api/habits/share_plan/`) y herencia automática de colaboradores al crear nuevas tareas dentro de un `[Plan]`.
- **🧬 Bio-Hacking & Respiración Táctica:** Entrenador guiado con orbe dinámico (Box Breathing 4-4-4-4, Suspiro Fisiológico Huberman, Método 4-7-8) + síntesis Web Audio API nativa (`528Hz / 432Hz / 396Hz / 352Hz`) y temporizador de descanso inter-series (`45s / 60s`).
- **🧠 Hub de Ansiedad & Neuro-Calm (Protocolo Impulse):** Evaluaciones clínicas GAD-7 (7 preguntas) y Burnout (5 preguntas), Check-in diario (1–10 + síntomas + detonantes), correlación SLA vs Ansiedad, rescate SOS (`5-4-3-2-1`, Suspiro 60s, Reencuadre cognitivo) y 3 juegos Zen (`Zen Bubble Pop`, `Color Harmony`, `Trazado Zen ∞` en HTML5 Canvas + tono 432Hz modulado).
- **🇬🇧 Anki SRS Interactivo:** 20 flashcards tácticas de inglés con búsqueda sin tildes, pronunciación nativa Web Speech API (`en-US`), modo Shadowing, audio 528Hz y calificación SRS (`Repetir / Difícil / Bien / Fácil`).
- **🌳 Árbol RPG de 9 Niveles & 16 Logros:** XP distribuido en 4 pilares (`Fuerza`, `Cognición`, `Zen`, `Disciplina`) hasta *Migatte no Gokui (Ultra Instinto)* + tarjeta compartible Mastery.
- **🧭 Vision Board 3P & Grill Me Wizard:** Interrogatorio en 4 pasos con crítica determinista de Fórmula 3P (*Presente, Positivo, Personal + Métrica*), puente de tracción diaria a hábitos en vivo y editor de las 10 Metas Oficiales de Brian Tracy.
- **🥋 7 Temas de Élite + Offline-First PWA:** `dark`, `light`, `saiyan`, `saiyan-light`, `emerald`, `dracula`, `cyberpunk`, cola de sincronización offline y portabilidad mediante respaldo JSON (exportar/importar).

---

## ⚡ Puesta en Marcha Rápida (Solo Rust)

### Requisitos
- `rustc` + `cargo` (Edition 2024) + target `wasm32-unknown-unknown`
- `trunk` (compila WASM + Tailwind CSS v4 sin Node.js)

### 1. Compilar Frontend WebAssembly (PWA)
```bash
cd crates/taskia-web
trunk build --release
```

### 2. Ejecutar Servidor Único (API + Swagger UI + Frontend WASM)
```bash
TASKIA_JWT_SECRET="cambia-este-secreto-en-produccion" \
cargo run --release -p taskia-server
```
- **App PWA en Vivo:** `http://localhost:8000/`
- **Swagger UI:** `http://localhost:8000/api/docs/`
- **OpenAPI 3.1 JSON:** `http://localhost:8000/api/schema/`
- **Health Check:** `http://localhost:8000/api/health/`

### 3. Modo Desarrollo con Hot-Reload del Frontend
```bash
# Terminal 1: Backend API
cargo run -p taskia-server

# Terminal 2: Frontend WASM con proxy automático a :8000/api
cd crates/taskia-web && trunk serve
```

---

## 🧪 Tests, Lints y Cobertura (ECC Standards)

```bash
# Formato y Clippy estricto (warnings = errors, unsafe = forbid)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p taskia-web --target wasm32-unknown-unknown -- -D warnings

# Suite completa (unit + rstest + proptest + HTTP integration tests)
cargo test --workspace

# Cobertura de líneas (umbral ECC >= 80%)
cargo llvm-cov --workspace --exclude taskia-web --fail-under-lines 80
```

---

## 🌐 Despliegue en Producción (Render + GitHub Pages)

- **Backend API (Render Docker):** configurado con [`Dockerfile`](Dockerfile) y [`render.yaml`](render.yaml) (`healthCheckPath: /api/health/`, soporta `PORT` de Render y `TASKIA_JWT_SECRET`).
- **Frontend WASM PWA (GitHub Pages):** el workflow [`.github/workflows/deploy-gh-pages.yml`](.github/workflows/deploy-gh-pages.yml) compila `crates/taskia-web` con `trunk build --release --public-url /taskia/` apuntando a `TASKIA_API_URL=https://taskia-mt3l.onrender.com/api` y publica automáticamente en la rama `gh-pages`.

> **Nota de migración:** El historial previo en Python/Django + React queda respaldado en el tag Git `pre-rust-migration`. Los datos existentes de SQLite (`Joshua`, 38 hábitos y registros) fueron migrados a `data/taskia.db` con verificación transparente de hashes PBKDF2-SHA256 y actualización automática a Argon2id al iniciar sesión.
