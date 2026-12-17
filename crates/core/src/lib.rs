//! `codeglitch-core`: reutiliza la tokenización de codetune y añade la semilla.

pub use codetune_core::{tokenize, Lang, Token, TokenKind};

/// Semilla determinista derivada del contenido del archivo.
pub fn seed_from_source(source: &str) -> [u8; 32] {
    *blake3::hash(source.as_bytes()).as_bytes()
}

/// Tokeniza el código detectando el lenguaje automáticamente.
pub fn analyze(source: &str) -> Vec<Token> {
    let lang = Lang::detect(source);
    tokenize(source, lang)
}

/// Conteo de tokens por categoría (para densidad de la escena).
pub fn category_counts(tokens: &[Token]) -> std::collections::HashMap<&'static str, usize> {
    let mut map = std::collections::HashMap::new();
    for t in tokens {
        if t.kind == TokenKind::Newline {
            continue;
        }
        *map.entry(t.kind.group()).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_is_deterministic() {
        let a = seed_from_source("fn main() {}");
        let b = seed_from_source("fn main() {}");
        assert_eq!(a, b);
    }

    #[test]
    fn analyze_rust() {
        let tokens = analyze("fn main() { println!(\"hi\"); }");
        assert!(tokens.len() > 5);
        let counts = category_counts(&tokens);
        assert!(counts.contains_key("keyword"));
    }
}
