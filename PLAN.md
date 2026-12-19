# CodeGlitch — PLAN.md

- **Estado:** v0.1.0 — Fase 0-1 completadas ✅ (2026-12-12)
- **Base:** derivado de `codetune` (misma filosofía y stack)
- **Carpeta:** `/home/victor/muis/codeglitch/`

## 1. Resumen

CodeGlitch convierte código fuente en **arte generativo**: composiciones SVG/PNG deterministas donde cada token aporta forma, color, posición y repetición. Misma entrada + misma semilla ⇒ misma imagen. Sin IA, sin red, sin ejecutar el código. El hermano visual de codetune: misma tubería de tokenización, otro medio de salida.

## 2. Estado actual (2026-12-19, verificado)

| Componente | Estado |
|---|---|
| PLAN.md | ✅ Mejorado |
| Workspace Cargo (5 crates) | ✅ Completo |
| `codeglitch-core` (path-dep codetune-core + seed blake3) | ✅ Completo |
| `codeglitch-scene` (5 estilos: bauhaus, glitch, topographic, stained-glass, circuit + ChaCha8) | ✅ Completo |
| `codeglitch-render-svg` | ✅ Completo |
| `codeglitch-render-png` (resvg, byte-determinista) | ✅ Completo |
| CLI `render --format svg|png`, `styles`, `gallery` (contact-sheet SVG/PNG, estilo `mix`) | ✅ Completo |
| Tests (20 pasando) | ✅ Completo |
| README.md | ✅ Completo |
| Servidor + Web | ⏳ Fase 2 |

## 3. Problema / oportunidad

Las identidades visuales de proyectos dev (avatares de GitHub, identicons) son triviales y no reflejan el contenido del código. No existe una herramienta local que convierta un archivo fuente en una pieza visual única, reproducible y exportable. Mercado: camisetas/pósters de devs, portadas de proyectos, banners de README.

## 4. Objetivos

- Tokenizar con capas idénticas a codetune (exacto → categoría → defecto) vía path-dep.
- Generar **SVG** (vectorial, editable) y **PNG** (rasterizado vía resvg) deterministas.
- Estilos visuales como reglas TOML (`rules/*.toml`): `bauhaus`, `glitch`, `topographic`, `stained-glass`, `circuit`.
- CLI + UI web local con editor y galería de resultados.

### No objetivos
- No modelos de IA / difusión.
- No animación en v1 (GIF/MP4 quizá en v2).
- No ejecución del código de entrada.

## 5. Principios

1. Determinista (semilla explícita o derivada del hash del archivo — `blake3`).
2. Offline y sin GPU.
3. La salida debe ser *bonita por defecto*: pocos estilos bien curados > muchos mediocres.

## 6. Arquitectura

```
código ──▶ codeglitch-core (tokens + reglas, path-dep a codetune-core)
              │
              ▼
        codeglitch-scene (tokens → capas: fondo, rejilla, glifos, paleta, ruido)
              │
       ┌──────┴───────┐
       ▼              ▼
   SVG directo    resvg → PNG
       │              │
   CLI / Axum ──▶ Web React (preview + descarga)
```

Crates: `core`, `scene`, `render-svg`, `render-png`, `cli`, `server`.

## 7. Roadmap detallado

### ✅ Fase 0 — Fundamentos (completada)
- [x] **T001** Workspace Cargo: 4 crates
- [x] **T002** Path-dep a `codetune-core`
- [x] **T003** `codeglitch-core`: tokens + seed blake3 + category_counts
- [x] **T004** `codeglitch-scene`: Scene/Shape/Glyph/Grid + ChaCha8Rng
- [x] **T005** `render-svg`: 2 estilos embebidos (bauhaus, glitch)
- [x] **T006** Tests determinismo (mismo seed ⇒ mismo SVG)

### ✅ Fase 1 parcial — CLI (completada)
- [x] **T009** CLI `render` + `styles` con flags `--style/--seed/--size/-o`
- [x] **T010** `codeglitch styles` funcional
- [x] **T012** Tests de integración CLI (5 tests)
- [x] **T007** `render-png`: resvg → PNG
- [x] **T008** 3 estilos más: topographic, stained-glass, circuit
- [x] **T011** `codeglitch gallery <dir>`

### 📋 Fase 2 — Web
- [ ] **T013** Servidor Axum (`POST /api/render` → SVG/PNG)
- [ ] **T014** Web React: editor CodeMirror + preview vivo + sliders (densidad, simetría, semilla)
- [ ] **T015** Descarga SVG/PNG/data-URI

### 📋 Fase 3 — Polish
- [ ] **T016** Poster mode (A3 300 DPI)
- [x] **T017** README + docs + ejemplos
- [x] **T018** `cargo clippy -D warnings`, `cargo fmt --check` (verificado 2026-12-19)

## 8. Stack

| Pieza | Elección |
|---|---|
| Tokenización | `codetune-core` (path dep) |
| PRNG | `rand` + `rand_chacha` (ChaCha) con semilla fija |
| Ruido | `noise` crate (Perlin/Simplex/Worley) |
| SVG | Construcción manual con String (sin deps pesadas) |
| PNG | `resvg` + `tiny-skia` |
| Paleta | `palette` crate (armonías HSL) |
| Hash | `blake3` |
| CLI | `clap` 4 |
| Web | React 19 + Vite + Tailwind 4 (plantilla codetune/web) |
| Servidor | `axum` 0.8 + `tokio` 1 + `tower-http` 0.6 |
| Errores | `thiserror` 2 / `anyhow` 1 |

## 9. Estructura de archivos objetivo

```
codeglitch/
├── Cargo.toml
├── crates/
│   ├── core/           # tokens + hash
│   ├── scene/          # modelo Scene, Layer, StyleProfile
│   ├── render-svg/     # SVG emitter
│   ├── render-png/     # resvg wrapper
│   ├── cli/            # binario
│   └── server/         # axum (fase 2)
├── rules/
│   ├── bauhaus.toml
│   ├── glitch.toml
│   ├── topographic.toml
│   └── stained-glass.toml
├── examples/
│   └── reference.rs
├── web/                # fase 2
└── PLAN.md
```

## 10. Dependencias con otros proyectos muis

| Proyecto | Relación |
|---|---|
| `codetune` | **Path-dep obligatoria**: tokenización y reglas |
| `reporadio` | Usa codeglitch para generar la portada del álbum |
| `readme-ring` | Hermano visual: anillo de métricas vs retrato de código |

## 11. Definition of Done (v0.1.0)

- [x] Render determinista (hash estable entre ejecuciones)
- [ ] 4 estilos con calidad "colgable en pared"
- [ ] SVG + PNG válidos, < 100 ms render local
- [x] CLI funcional: `render`, `styles`, `gallery`
- [x] `cargo test` ≥ 8 tests, clippy limpio

## 12. Riesgos

- Resultados "feos" en archivos pequeños → fallback a patrones pre-curados.
- Coste de PNG grande → límite 4096²; SVG siempre barato.
- Saturación de color → paletas HSL con L/S acotadas.

## 13. Referencias

- resvg: https://github.com/linebender/resvg
- noise-rs: https://github.com/Razaekel/noise-rs
- Base: `/home/victor/muis/codetune`
