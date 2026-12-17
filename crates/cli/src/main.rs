use anyhow::{Context, Result};
use base64::Engine;
use clap::{Parser, Subcommand};
use codeglitch_core::{analyze, seed_from_source};
use codeglitch_scene::{build_scene, builtin_styles, style_by_name};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "codeglitch",
    version,
    about = "Código → arte generativo SVG. Determinista, offline, sin IA."
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Renderiza un archivo de código como SVG o PNG
    Render {
        /// Archivo de código (o '-' para stdin)
        file: PathBuf,
        /// Estilo visual (bauhaus, glitch, topographic, stained-glass, circuit)
        #[arg(long, default_value = "bauhaus")]
        style: String,
        /// Semilla (default: hash del contenido)
        #[arg(long)]
        seed: Option<String>,
        /// Tamaño (ancho=alto)
        #[arg(long, default_value_t = 1024)]
        size: u32,
        /// Formato de salida: svg | png
        #[arg(long, default_value = "svg")]
        format: String,
        /// Archivo de salida (default: stdout solo en svg)
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Lista los estilos disponibles
    Styles,
    /// Contact-sheet: renderiza varios archivos en una lámina SVG/PNG
    Gallery {
        /// Archivos de código (mínimo 1)
        files: Vec<PathBuf>,
        /// Estilo para todos (o "mix" para variar por archivo)
        #[arg(long, default_value = "bauhaus")]
        style: String,
        /// Tamaño de cada celda
        #[arg(long, default_value_t = 256)]
        cell: u32,
        /// Columnas de la lámina
        #[arg(long, default_value_t = 4)]
        cols: usize,
        /// Salida SVG
        #[arg(short, long)]
        out: PathBuf,
        /// Salida PNG opcional (misma lámina rasterizada)
        #[arg(long)]
        png: Option<PathBuf>,
    },
}

fn read_input(path: &PathBuf) -> Result<String> {
    if path.as_os_str() == "-" {
        use std::io::Read;
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf).context("stdin")?;
        Ok(buf)
    } else {
        std::fs::read_to_string(path).with_context(|| format!("leyendo {}", path.display()))
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Render {
            file,
            style,
            seed,
            size,
            format,
            out,
        } => {
            let source = read_input(&file)?;
            let style_profile = style_by_name(&style).ok_or_else(|| {
                let styles = builtin_styles();
                let names: Vec<&str> = styles.iter().map(|s| s.name.as_str()).collect();
                anyhow::anyhow!(
                    "estilo '{}' no encontrado. Disponibles: {}",
                    style,
                    names.join(", ")
                )
            })?;
            let seed_bytes = seed
                .map(|s| {
                    let h = blake3::hash(s.as_bytes());
                    *h.as_bytes()
                })
                .unwrap_or_else(|| seed_from_source(&source));

            let tokens = analyze(&source);
            let scene = build_scene(&tokens, &style_profile, seed_bytes, size, size);
            let svg = codeglitch_render_svg::render(&scene);

            match format.as_str() {
                "png" => {
                    let p =
                        out.ok_or_else(|| anyhow::anyhow!("--format png requiere -o salida.png"))?;
                    codeglitch_render_png::svg_to_png(&svg, &p)
                        .with_context(|| format!("rasterizando a {}", p.display()))?;
                    eprintln!(
                        "✔ {} · estilo {} · {} formas · {}×{} PNG",
                        p.display(),
                        style_profile.name,
                        scene.shapes.len(),
                        size,
                        size,
                    );
                }
                _ => match out {
                    Some(p) => {
                        std::fs::write(&p, &svg)
                            .with_context(|| format!("escribiendo {}", p.display()))?;
                        eprintln!(
                            "✔ {} ({} bytes) · estilo {} · {} formas · {} glifos · {}×{}",
                            p.display(),
                            svg.len(),
                            style_profile.name,
                            scene.shapes.len(),
                            scene.glyphs.len(),
                            size,
                            size,
                        );
                    }
                    None => println!("{svg}"),
                },
            }
        }
        Cmd::Styles => {
            println!("Estilos disponibles:");
            for s in builtin_styles() {
                println!(
                    "  {} — {} colores, densidad {:.0}%, simetría {:?}",
                    s.name,
                    s.palette.len(),
                    s.density * 100.0,
                    s.symmetry
                );
            }
        }
        Cmd::Gallery {
            files,
            style,
            cell,
            cols,
            out,
            png,
        } => {
            if files.is_empty() {
                anyhow::bail!("gallery necesita al menos un archivo");
            }
            let styles = builtin_styles();
            let n = files.len();
            let rows = n.div_ceil(cols);
            let pad = 8u32;
            let label_h = 22u32;
            let w = cols as u32 * (cell + pad) + pad;
            let h = rows as u32 * (cell + label_h + pad) + pad;
            let mut sheet = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="#141414"/>"##
            );
            for (i, f) in files.iter().enumerate() {
                let source = read_input(f)?;
                let style_profile = if style == "mix" {
                    styles[i % styles.len()].clone()
                } else {
                    style_by_name(&style)
                        .ok_or_else(|| anyhow::anyhow!("estilo '{}' desconocido", style))?
                };
                let seed_bytes = seed_from_source(&source);
                let tokens = analyze(&source);
                let scene = build_scene(&tokens, &style_profile, seed_bytes, cell, cell);
                let svg = codeglitch_render_svg::render(&scene);
                let b64 = base64::engine::general_purpose::STANDARD.encode(svg.as_bytes());
                let col = i % cols;
                let row = i / cols;
                let x = pad + col as u32 * (cell + pad);
                let y = pad + row as u32 * (cell + label_h + pad);
                sheet.push_str(&format!(
                    r#"<image x="{x}" y="{y}" width="{cell}" height="{cell}" href="data:image/svg+xml;base64,{b64}"/>"#,
                ));
                let name = f
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                sheet.push_str(&format!(
                    r##"<text x="{x}" y="{}" font-family="monospace" font-size="11" fill="#aaa">{} · {}</text>"##,
                    y + cell + 15, name, style_profile.name
                ));
            }
            sheet.push_str("</svg>");
            std::fs::write(&out, &sheet)
                .with_context(|| format!("escribiendo {}", out.display()))?;
            eprintln!("✔ lámina {} ({} celdas, {}×{})", out.display(), n, w, h);
            if let Some(p) = png {
                codeglitch_render_png::svg_to_png(&sheet, &p)?;
                eprintln!("✔ PNG {}", p.display());
            }
        }
    }
    Ok(())
}
