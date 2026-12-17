//! `codeglitch-render-svg`: convierte una `Scene` en un documento SVG.

use codeglitch_scene::{Glyph, Scene, Shape};

/// Renderiza la escena como SVG autocontenido.
pub fn render(scene: &Scene) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#,
        w = scene.width,
        h = scene.height
    ));

    // fondo
    s.push_str(&format!(
        r#"<rect width="{w}" height="{h}" fill="{bg}"/>"#,
        w = scene.width,
        h = scene.height,
        bg = esc(&scene.background)
    ));

    // rejilla
    if let Some(g) = &scene.grid {
        let cw = scene.width as f64 / g.cols as f64;
        let ch = scene.height as f64 / g.rows as f64;
        s.push_str(&format!(
            r#"<g stroke="{}" stroke-width="{}" opacity="{}">"#,
            esc(&g.stroke),
            g.width,
            g.opacity
        ));
        for i in 1..g.cols {
            let x = i as f64 * cw;
            s.push_str(&format!(
                r#"<line x1="{x:.1}" y1="0" x2="{x:.1}" y2="{h}"/>"#,
                h = scene.height
            ));
        }
        for i in 1..g.rows {
            let y = i as f64 * ch;
            s.push_str(&format!(
                r#"<line x1="0" y1="{y:.1}" x2="{w}" y2="{y:.1}"/>"#,
                w = scene.width
            ));
        }
        s.push_str("</g>");
    }

    // formas
    for shape in &scene.shapes {
        s.push_str(&render_shape(shape));
    }

    // glifos
    s.push_str(r#"<g font-family="ui-monospace, Menlo, monospace" font-weight="700">"#);
    for g in &scene.glyphs {
        s.push_str(&render_glyph(g));
    }
    s.push_str("</g>");

    s.push_str("</svg>");
    s
}

fn render_shape(shape: &Shape) -> String {
    match shape {
        Shape::Circle {
            cx,
            cy,
            r,
            fill,
            stroke,
            stroke_width,
        } => {
            let stroke_attr = stroke
                .as_ref()
                .map(|c| format!(r#" stroke="{}" stroke-width="{:.1}""#, esc(c), stroke_width))
                .unwrap_or_default();
            format!(
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{}"{stroke_attr}/>"#,
                esc(fill)
            )
        }
        Shape::Rect {
            x,
            y,
            w,
            h,
            fill,
            opacity,
        } => format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{}" opacity="{opacity:.2}"/>"#,
            esc(fill)
        ),
        Shape::Line {
            x1,
            y1,
            x2,
            y2,
            stroke,
            width,
        } => format!(
            r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{}" stroke-width="{width:.1}"/>"#,
            esc(stroke)
        ),
        Shape::Arc {
            cx,
            cy,
            r,
            start_deg,
            sweep_deg,
            stroke,
            width,
        } => {
            let start = start_deg.to_radians();
            let end = (start_deg + sweep_deg).to_radians();
            let x1 = cx + r * start.cos();
            let y1 = cy + r * start.sin();
            let x2 = cx + r * end.cos();
            let y2 = cy + r * end.sin();
            let large = if *sweep_deg > 180.0 { 1 } else { 0 };
            format!(
                r#"<path d="M {x1:.1} {y1:.1} A {r:.1} {r:.1} 0 {large} 1 {x2:.1} {y2:.1}" fill="none" stroke="{}" stroke-width="{width:.1}"/>"#,
                esc(stroke)
            )
        }
        Shape::Polyline {
            points,
            stroke,
            width,
        } => {
            let pts: Vec<String> = points
                .iter()
                .map(|(x, y)| format!("{x:.1},{y:.1}"))
                .collect();
            format!(
                r#"<polyline points="{}" fill="none" stroke="{}" stroke-width="{width:.1}"/>"#,
                pts.join(" "),
                esc(stroke)
            )
        }
    }
}

fn render_glyph(g: &Glyph) -> String {
    format!(
        r#"<text x="{x:.1}" y="{y:.1}" font-size="{size:.1}" fill="{color}" opacity="{op:.2}">{ch}</text>"#,
        x = g.x,
        y = g.y,
        size = g.size,
        color = esc(&g.color),
        op = g.opacity,
        ch = esc(&g.ch.to_string()),
    )
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeglitch_core::analyze;
    use codeglitch_scene::{bauhaus, build_scene};

    #[test]
    fn svg_is_well_formed() {
        let tokens = analyze("fn main() { let x = 42; }");
        let style = bauhaus();
        let scene = build_scene(&tokens, &style, [7u8; 32], 800, 800);
        let svg = render(&scene);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("<circle") || svg.contains("<rect") || svg.contains("<line"));
    }

    #[test]
    fn deterministic_svg() {
        let tokens = analyze("struct Foo { x: i32 }");
        let style = bauhaus();
        let a = render(&build_scene(&tokens, &style, [3u8; 32], 400, 400));
        let b = render(&build_scene(&tokens, &style, [3u8; 32], 400, 400));
        assert_eq!(a, b);
    }
}
