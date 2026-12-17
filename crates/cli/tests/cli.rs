use assert_cmd::Command;
use predicates::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn render_svg_from_file() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "fn main() {{ let x = 42; println!(\"{{x}}\"); }}").unwrap();
    let mut cmd = Command::cargo_bin("codeglitch").unwrap();
    cmd.arg("render")
        .arg(f.path())
        .arg("--style")
        .arg("bauhaus");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("<svg"))
        .stdout(predicate::str::contains("</svg>"));
}

#[test]
fn render_is_deterministic() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "struct Foo;").unwrap();
    let out1 = Command::cargo_bin("codeglitch")
        .unwrap()
        .arg("render")
        .arg(f.path())
        .arg("--seed")
        .arg("42")
        .output()
        .unwrap();
    let out2 = Command::cargo_bin("codeglitch")
        .unwrap()
        .arg("render")
        .arg(f.path())
        .arg("--seed")
        .arg("42")
        .output()
        .unwrap();
    assert_eq!(out1.stdout, out2.stdout);
}

#[test]
fn styles_list() {
    let mut cmd = Command::cargo_bin("codeglitch").unwrap();
    cmd.arg("styles");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("bauhaus"))
        .stdout(predicate::str::contains("glitch"));
}

#[test]
fn unknown_style_fails() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "fn x() {{}}").unwrap();
    let mut cmd = Command::cargo_bin("codeglitch").unwrap();
    cmd.arg("render")
        .arg(f.path())
        .arg("--style")
        .arg("nonexistent");
    cmd.assert().failure();
}

#[test]
fn render_to_file() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "fn foo() {{ return 1; }}").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("art.svg");
    let mut cmd = Command::cargo_bin("codeglitch").unwrap();
    cmd.arg("render")
        .arg(f.path())
        .arg("-o")
        .arg(&out)
        .arg("--size")
        .arg("512");
    cmd.assert().success();
    let svg = std::fs::read_to_string(&out).unwrap();
    assert!(svg.contains("width=\"512\""));
}

#[test]
fn styles_lists_five() {
    let mut cmd = Command::cargo_bin("codeglitch").unwrap();
    cmd.arg("styles");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("bauhaus"))
        .stdout(predicate::str::contains("glitch"))
        .stdout(predicate::str::contains("topographic"))
        .stdout(predicate::str::contains("stained-glass"))
        .stdout(predicate::str::contains("circuit"));
}

#[test]
fn render_new_styles() {
    for style in ["topographic", "stained-glass", "circuit"] {
        let mut f = NamedTempFile::new().unwrap();
        writeln!(f, "fn demo() {{ let a = 1 + 2; }}").unwrap();
        let mut cmd = Command::cargo_bin("codeglitch").unwrap();
        cmd.arg("render")
            .arg(f.path())
            .arg("--style")
            .arg(style)
            .arg("--seed")
            .arg("7");
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("<svg"));
    }
}

#[test]
fn render_png() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "fn p() {{}}").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("art.png");
    Command::cargo_bin("codeglitch")
        .unwrap()
        .arg("render")
        .arg(f.path())
        .arg("--style")
        .arg("circuit")
        .arg("--format")
        .arg("png")
        .arg("-o")
        .arg(&out)
        .arg("--size")
        .arg("256")
        .assert()
        .success();
    assert_eq!(&std::fs::read(&out).unwrap()[0..4], b"\x89PNG");
}

#[test]
fn gallery_sheet() {
    let mut f1 = NamedTempFile::new().unwrap();
    writeln!(f1, "fn a() {{}}").unwrap();
    let mut f2 = NamedTempFile::new().unwrap();
    writeln!(f2, "fn b() {{ return 2; }}").unwrap();
    let mut f3 = NamedTempFile::new().unwrap();
    writeln!(f3, "struct C;").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("sheet.svg");
    let png = dir.path().join("sheet.png");
    Command::cargo_bin("codeglitch")
        .unwrap()
        .arg("gallery")
        .arg(f1.path())
        .arg(f2.path())
        .arg(f3.path())
        .arg("--style")
        .arg("mix")
        .arg("--cols")
        .arg("2")
        .arg("--cell")
        .arg("128")
        .arg("-o")
        .arg(&svg)
        .arg("--png")
        .arg(&png)
        .assert()
        .success();
    let s = std::fs::read_to_string(&svg).unwrap();
    assert!(s.contains("<svg"));
    assert_eq!(s.matches("data:image/svg+xml;base64,").count(), 3);
    assert_eq!(&std::fs::read(&png).unwrap()[0..4], b"\x89PNG");
}
