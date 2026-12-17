//! `codeglitch-scene`: modelo de la escena visual antes de renderizar.
//!
//! Una escena es un conjunto de capas (fondo, rejilla, formas, glifos, ruido).
//! Todo se genera a partir de una semilla determinista + tokens del código.

use codeglitch_core::Token;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Perfil de estilo visual (cargado desde TOML o embebido).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleProfile {
    pub name: String,
    /// Paleta de 5-7 colores en hex.
    pub palette: Vec<String>,
    /// Densidad de elementos (0..1).
    pub density: f64,
    /// Grosor de línea base.
    pub stroke_width: f64,
    /// Simetría: none | bilateral | radial.
    pub symmetry: Symmetry,
    /// Fondo: color sólido o gradiente.
    pub background: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Symmetry {
    None,
    Bilateral,
    Radial,
}

/// Una escena completa lista para renderizar.
#[derive(Debug, Clone)]
pub struct Scene {
    pub width: u32,
    pub height: u32,
    pub background: String,
    pub shapes: Vec<Shape>,
    pub glyphs: Vec<Glyph>,
    pub grid: Option<Grid>,
    pub noise_alpha: f64,
}

#[derive(Debug, Clone)]
pub enum Shape {
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
        fill: String,
        stroke: Option<String>,
        stroke_width: f64,
    },
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: String,
        opacity: f64,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke: String,
        width: f64,
    },
    Arc {
        cx: f64,
        cy: f64,
        r: f64,
        start_deg: f64,
        sweep_deg: f64,
        stroke: String,
        width: f64,
    },
    Polyline {
        points: Vec<(f64, f64)>,
        stroke: String,
        width: f64,
    },
}

#[derive(Debug, Clone)]
pub struct Glyph {
    pub ch: char,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub color: String,
    pub opacity: f64,
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub cols: u32,
    pub rows: u32,
    pub stroke: String,
    pub width: f64,
    pub opacity: f64,
}

/// Construye una escena desde tokens + estilo + semilla.
pub fn build_scene(
    tokens: &[Token],
    style: &StyleProfile,
    seed: [u8; 32],
    width: u32,
    height: u32,
) -> Scene {
    match style.name.as_str() {
        "topographic" => build_topographic(tokens, style, seed, width, height),
        "stained-glass" => build_stained_glass(tokens, style, seed, width, height),
        "circuit" => build_circuit(tokens, style, seed, width, height),
        _ => build_generic(tokens, style, seed, width, height),
    }
}

/// Escena genérica (bauhaus/glitch): formas variadas + simetría opcional.
fn build_generic(
    tokens: &[Token],
    style: &StyleProfile,
    seed: [u8; 32],
    width: u32,
    height: u32,
) -> Scene {
    let mut rng = ChaCha8Rng::from_seed(seed);
    let palette = &style.palette;
    let pick = |rng: &mut ChaCha8Rng| -> &String { &palette[rng.gen_range(0..palette.len())] };

    let mut shapes = Vec::new();
    let mut glyphs = Vec::new();

    // nº de formas proporcional a nº de tokens (densidad del estilo)
    let n_tokens = tokens.len().max(1);
    let n_shapes = ((n_tokens as f64 * style.density).min(200.0)) as usize;

    for _ in 0..n_shapes {
        let cx = rng.gen_range(0.0..width as f64);
        let cy = rng.gen_range(0.0..height as f64);
        let color = pick(&mut rng).clone();
        match rng.gen_range(0..4) {
            0 => shapes.push(Shape::Circle {
                cx,
                cy,
                r: rng.gen_range(4.0..40.0),
                fill: color.clone(),
                stroke: Some(pick(&mut rng).clone()),
                stroke_width: style.stroke_width,
            }),
            1 => shapes.push(Shape::Rect {
                x: cx,
                y: cy,
                w: rng.gen_range(10.0..120.0),
                h: rng.gen_range(10.0..120.0),
                fill: color.clone(),
                opacity: rng.gen_range(0.3..0.9),
            }),
            2 => shapes.push(Shape::Line {
                x1: cx,
                y1: cy,
                x2: rng.gen_range(0.0..width as f64),
                y2: rng.gen_range(0.0..height as f64),
                stroke: color.clone(),
                width: style.stroke_width * rng.gen_range(0.5..2.0),
            }),
            _ => shapes.push(Shape::Arc {
                cx,
                cy,
                r: rng.gen_range(20.0..100.0),
                start_deg: rng.gen_range(0.0..360.0),
                sweep_deg: rng.gen_range(30.0..180.0),
                stroke: color.clone(),
                width: style.stroke_width,
            }),
        }

        // simetría bilateral: reflejar algunos elementos
        if style.symmetry == Symmetry::Bilateral && rng.gen_bool(0.5) {
            if let Some(last) = shapes.last().cloned() {
                let mirrored = match last {
                    Shape::Circle {
                        cx,
                        cy,
                        r,
                        fill,
                        stroke,
                        stroke_width,
                    } => Shape::Circle {
                        cx: width as f64 - cx,
                        cy,
                        r,
                        fill,
                        stroke,
                        stroke_width,
                    },
                    Shape::Rect {
                        x,
                        y,
                        w,
                        h,
                        fill,
                        opacity,
                    } => Shape::Rect {
                        x: width as f64 - x - w,
                        y,
                        w,
                        h,
                        fill,
                        opacity,
                    },
                    other => other,
                };
                shapes.push(mirrored);
            }
        }
    }

    // glifos: caracteres de los propios tokens
    let glyph_tokens: Vec<&Token> = tokens
        .iter()
        .filter(|t| {
            t.text.chars().count() == 1
                && t.text
                    .chars()
                    .next()
                    .map(|c| c.is_alphanumeric() || "+-*/=<>(){}[]".contains(c))
                    .unwrap_or(false)
        })
        .take(80)
        .collect();
    for t in glyph_tokens {
        if let Some(ch) = t.text.chars().next() {
            glyphs.push(Glyph {
                ch,
                x: rng.gen_range(0.0..width as f64),
                y: rng.gen_range(0.0..height as f64),
                size: rng.gen_range(10.0..28.0),
                color: pick(&mut rng).clone(),
                opacity: rng.gen_range(0.3..0.8),
            });
        }
    }

    // rejilla opcional
    let grid = if style.density > 0.6 {
        Some(Grid {
            cols: 12,
            rows: 12,
            stroke: pick(&mut rng).clone(),
            width: 0.5,
            opacity: 0.15,
        })
    } else {
        None
    };

    Scene {
        width,
        height,
        background: style.background.clone(),
        shapes,
        glyphs,
        grid,
        noise_alpha: 0.04,
    }
}

/// Topográfico: curvas de nivel concéntricas alrededor de varios centros.
fn build_topographic(
    _tokens: &[Token],
    style: &StyleProfile,
    seed: [u8; 32],
    width: u32,
    height: u32,
) -> Scene {
    let mut rng = ChaCha8Rng::from_seed(seed);
    let palette = &style.palette;
    let mut shapes = Vec::new();
    let centers = 2 + rng.gen_range(0..3);
    for _ in 0..centers {
        let cx = rng.gen_range(0.15..0.85) * width as f64;
        let cy = rng.gen_range(0.15..0.85) * height as f64;
        let rings = 6 + rng.gen_range(0..10);
        let mut r = 12.0;
        for i in 0..rings {
            let color = &palette[i % palette.len()];
            shapes.push(Shape::Arc {
                cx,
                cy,
                r,
                start_deg: rng.gen_range(0.0..360.0),
                sweep_deg: rng.gen_range(120.0..360.0),
                stroke: color.clone(),
                width: style.stroke_width * rng.gen_range(0.6..1.4),
            });
            r += rng.gen_range(14.0..34.0);
        }
    }
    Scene {
        width,
        height,
        background: style.background.clone(),
        shapes,
        glyphs: Vec::new(),
        grid: None,
        noise_alpha: 0.02,
    }
}

/// Vitral: mosaico de celdas con bordes oscuros gruesos.
fn build_stained_glass(
    _tokens: &[Token],
    style: &StyleProfile,
    seed: [u8; 32],
    width: u32,
    height: u32,
) -> Scene {
    let mut rng = ChaCha8Rng::from_seed(seed);
    let palette = &style.palette;
    let mut shapes = Vec::new();
    let cols = 6 + rng.gen_range(0..4);
    let rows = 6 + rng.gen_range(0..4);
    let cw = width as f64 / cols as f64;
    let ch = height as f64 / rows as f64;
    for ix in 0..cols {
        for iy in 0..rows {
            let color = &palette[rng.gen_range(0..palette.len())];
            shapes.push(Shape::Rect {
                x: ix as f64 * cw + 2.0,
                y: iy as f64 * ch + 2.0,
                w: cw - 4.0,
                h: ch - 4.0,
                fill: color.clone(),
                opacity: rng.gen_range(0.75..0.95),
            });
        }
    }
    // los bordes oscuros los añade el render: estilo usa stroke_width alto en grid
    Scene {
        width,
        height,
        background: "#101010".into(),
        shapes,
        glyphs: Vec::new(),
        grid: Some(Grid {
            cols,
            rows,
            stroke: "#101010".into(),
            width: style.stroke_width * 2.5,
            opacity: 1.0,
        }),
        noise_alpha: 0.0,
    }
}

/// Circuito: pistas ortogonales en L + pads circulares, paleta PCB.
fn build_circuit(
    tokens: &[Token],
    style: &StyleProfile,
    seed: [u8; 32],
    width: u32,
    height: u32,
) -> Scene {
    let mut rng = ChaCha8Rng::from_seed(seed);
    let palette = &style.palette;
    let mut shapes = Vec::new();
    let n_traces = (tokens.len().max(4) as f64 * style.density).min(60.0) as usize;
    for _ in 0..n_traces {
        let x = rng.gen_range(0.0..width as f64);
        let y = rng.gen_range(0.0..height as f64);
        let horiz = rng.gen_bool(0.5);
        let len = rng.gen_range(40.0..width as f64 / 2.0);
        let (x2, y2) = if horiz { (x + len, y) } else { (x, y + len) };
        let color = &palette[rng.gen_range(0..palette.len())];
        // pista en L: dos segmentos ortogonales
        let mid = if horiz {
            (x + len * 0.5, y + rng.gen_range(-60.0..60.0))
        } else {
            (x + rng.gen_range(-60.0..60.0), y + len * 0.5)
        };
        shapes.push(Shape::Polyline {
            points: vec![(x, y), mid, (x2, y2)],
            stroke: color.clone(),
            width: style.stroke_width * 1.5,
        });
        // pad al final
        shapes.push(Shape::Circle {
            cx: x2,
            cy: y2,
            r: rng.gen_range(3.0..7.0),
            fill: color.clone(),
            stroke: Some(palette[0].clone()),
            stroke_width: 1.0,
        });
    }
    Scene {
        width,
        height,
        background: style.background.clone(),
        shapes,
        glyphs: Vec::new(),
        grid: Some(Grid {
            cols: 16,
            rows: 16,
            stroke: palette[0].clone(),
            width: 0.4,
            opacity: 0.12,
        }),
        noise_alpha: 0.0,
    }
}

/// Estilo bauhaus embebido por defecto.
pub fn bauhaus() -> StyleProfile {
    StyleProfile {
        name: "bauhaus".into(),
        palette: vec![
            "#e63946".into(),
            "#f4a261".into(),
            "#e9c46a".into(),
            "#2a9d8f".into(),
            "#264653".into(),
            "#f1faee".into(),
        ],
        density: 0.5,
        stroke_width: 2.0,
        symmetry: Symmetry::Bilateral,
        background: "#1a1a2e".into(),
    }
}

/// Estilo glitch embebido.
pub fn glitch() -> StyleProfile {
    StyleProfile {
        name: "glitch".into(),
        palette: vec![
            "#00ff41".into(),
            "#ff00ff".into(),
            "#00ffff".into(),
            "#ffff00".into(),
            "#ff0040".into(),
        ],
        density: 0.8,
        stroke_width: 1.0,
        symmetry: Symmetry::None,
        background: "#0d0d0d".into(),
    }
}

/// Estilo topográfico: curvas de nivel sobre fondo tierra.
pub fn topographic() -> StyleProfile {
    StyleProfile {
        name: "topographic".into(),
        palette: vec![
            "#8d6e63".into(),
            "#a1887f".into(),
            "#6d4c41".into(),
            "#c0a080".into(),
            "#5d4037".into(),
        ],
        density: 0.9,
        stroke_width: 1.6,
        symmetry: Symmetry::None,
        background: "#f5efe6".into(),
    }
}

/// Estilo vitral: celdas de color con plomo negro.
pub fn stained_glass() -> StyleProfile {
    StyleProfile {
        name: "stained-glass".into(),
        palette: vec![
            "#e63946".into(),
            "#f4a261".into(),
            "#e9c46a".into(),
            "#2a9d8f".into(),
            "#457b9d".into(),
            "#9b5de5".into(),
            "#f15bb5".into(),
        ],
        density: 1.0,
        stroke_width: 2.0,
        symmetry: Symmetry::None,
        background: "#101010".into(),
    }
}

/// Estilo circuito impreso: pistas verdes sobre fondo PCB oscuro.
pub fn circuit() -> StyleProfile {
    StyleProfile {
        name: "circuit".into(),
        palette: vec![
            "#00e676".into(),
            "#69f0ae".into(),
            "#00c853".into(),
            "#b9f6ca".into(),
            "#ffd600".into(),
        ],
        density: 0.7,
        stroke_width: 1.2,
        symmetry: Symmetry::None,
        background: "#0a1f0a".into(),
    }
}

/// Lista de estilos embebidos.
pub fn builtin_styles() -> Vec<StyleProfile> {
    vec![
        bauhaus(),
        glitch(),
        topographic(),
        stained_glass(),
        circuit(),
    ]
}

pub fn style_by_name(name: &str) -> Option<StyleProfile> {
    builtin_styles().into_iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeglitch_core::analyze;

    #[test]
    fn scene_is_deterministic() {
        let tokens = analyze("fn main() { let x = 42; }");
        let style = bauhaus();
        let seed = [1u8; 32];
        let a = build_scene(&tokens, &style, seed, 800, 800);
        let b = build_scene(&tokens, &style, seed, 800, 800);
        assert_eq!(a.shapes.len(), b.shapes.len());
        assert_eq!(a.glyphs.len(), b.glyphs.len());
    }

    #[test]
    fn different_seed_different_scene() {
        let tokens = analyze("fn foo() {}");
        let style = bauhaus();
        let a = build_scene(&tokens, &style, [1u8; 32], 400, 400);
        let b = build_scene(&tokens, &style, [2u8; 32], 400, 400);
        assert_ne!(a.shapes.len(), b.shapes.len());
    }
}
