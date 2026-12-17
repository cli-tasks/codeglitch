# CodeGlitch 🎨

> Tu código como arte. Convierte archivos fuente en **SVG generativo determinista** — misma entrada + misma semilla ⇒ misma imagen. Sin IA, sin red, sin ejecutar el código.

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

## ¿Qué hace?

Tokeniza tu código (vía `codetune-core`) y cada token aporta forma, color, posición y glifos. Genera composiciones SVG listas para pósters, portadas de repo o banners.

```
$ codeglitch render main.rs --style bauhaus --size 1024 -o art.svg
✔ art.svg (34 KB) · estilo bauhaus · 305 formas · 80 glifos · 1024×1024

$ codeglitch render main.rs --style circuit --format png -o art.png
✔ art.png · estilo circuit · 120 formas · 512×512 PNG

$ codeglitch gallery a.rs b.rs c.rs --style mix -o sheet.svg --png sheet.png
✔ lámina sheet.svg (3 celdas) · ✔ PNG sheet.png
```

## Quickstart

```bash
cargo install --path crates/cli

# Render básico SVG (semilla = hash del archivo)
codeglitch render src/main.rs -o art.svg

# PNG vía resvg
codeglitch render src/lib.rs --style circuit --format png -o poster.png --size 2048

# Estilo específico + semilla explícita (reproducible)
codeglitch render src/lib.rs --style glitch --seed 42 --size 2048 -o poster.svg

# Contact-sheet de varios archivos ("mix" = un estilo distinto por archivo)
codeglitch gallery src/*.rs --style mix --cols 4 -o gallery.svg --png gallery.png

# Listar estilos disponibles
codeglitch styles

# Desde stdin
cat main.rs | codeglitch render - --style bauhaus
```

## Estilos

| Estilo | Qué genera | Ideal para |
|---|---|---|
| `bauhaus` | formas geométricas variadas, simetría bilateral | pósters, portadas |
| `glitch` | formas densas neón sobre negro | arte digital, banners |
| `topographic` | curvas de nivel concéntricas, fondo tierra | mapas, texturas |
| `stained-glass` | mosaico de celdas con borde plomo | vitrales, rejillas |
| `circuit` | pistas ortogonales en L + pads, verde PCB | circuitos, tech |

## CLI

```
codeglitch render <archivo> [--style S] [--seed N] [--size PX] [--format svg|png] [-o out]
codeglitch styles
codeglitch gallery <archivos...> [--style S|mix] [--cell PX] [--cols N] -o sheet.svg [--png sheet.png]
```

## Principios

1. **Determinista** — semilla explícita o hash blake3 del contenido.
2. **Offline y sin GPU** — solo CPU, sin dependencias de sistema.
3. **Bonito por defecto** — estilos curados, no aleatorios sin control.

## Desarrollo

```bash
cargo test          # 17 tests
cargo run -p codeglitch-cli -- render ../codetune/examples/reference.rs --style bauhaus -o /tmp/art.svg
cargo run -p codeglitch-cli -- gallery ../codetune/crates/*/src/lib.rs --style mix -o /tmp/sheet.svg --png /tmp/sheet.png
```

5 crates: `core` (tokens vía codetune-core), `scene` (modelo + PRNG ChaCha8 + 5 estilos), `render-svg`, `render-png` (resvg), `cli`.

Ver [PLAN.md](PLAN.md) para roadmap (web en fase 2).

## Licencia

Dual MIT OR Apache-2.0.

---

*Hermano visual de [codetune](../codetune) y [readme-ring](../readme-ring) en el ecosistema muis. reporadio usará codeglitch para portadas de álbum.*

### Layout de repos

Este repo depende de los crates de [`codetune`](https://github.com/muisdev/codetune) mediante rutas relativas (`../codetune/crates/...`). Para compilar, clona ambos repos lado a lado:

```bash
git clone https://github.com/muisdev/codetune.git
git clone https://github.com/muisdev/codeglitch.git
cd codeglitch && cargo test --workspace
```

La CI hace lo mismo (checkout de `muisdev/codetune` como directorio hermano).
