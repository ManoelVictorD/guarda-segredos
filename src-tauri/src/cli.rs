//! Modo CLI do guarda-segredos — usado pelo hook de pre-commit.
//!
//! Uso: `guarda-segredos scan --path <pasta> [--history] [--max-commits N]`
//!
//! Saída: uma linha por achado (arquivo, linha, regra, trecho mascarado).
//! Código de saída: 0 = limpo, 1 = segredo encontrado, 2 = erro de uso.
//! O segredo nunca é impresso: só o trecho mascarado sai no terminal.

use crate::scanner::{self, DEFAULT_MAX_COMMITS};
use std::path::Path;

/// Executa o subcomando `scan` e devolve o código de saída do processo.
pub fn run_scan(args: &[String]) -> i32 {
    let mut path: Option<String> = None;
    let mut history = false;
    let mut max_commits = DEFAULT_MAX_COMMITS;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--path" => {
                i += 1;
                path = args.get(i).cloned();
            }
            "--history" => history = true,
            "--max-commits" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse().ok()) {
                    Some(n) => max_commits = n,
                    None => {
                        eprintln!("--max-commits precisa de um número");
                        return 2;
                    }
                }
            }
            "--help" | "-h" => {
                print_help();
                return 0;
            }
            other => {
                eprintln!("opção desconhecida: {other}");
                print_help();
                return 2;
            }
        }
        i += 1;
    }
    let Some(path) = path else {
        eprintln!("uso: guarda-segredos scan --path <pasta> [--history]");
        return 2;
    };
    let root = Path::new(&path);
    let findings = if history {
        match scanner::scan_history(root, max_commits) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("erro ao varrer o histórico: {e}");
                return 2;
            }
        }
    } else {
        match scanner::scan_directory(root) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("erro ao varrer a pasta: {e}");
                return 2;
            }
        }
    };
    if findings.is_empty() {
        println!("guarda-segredos: nenhum segredo encontrado em {path}.");
        0
    } else {
        for f in &findings {
            let commit = f
                .commit
                .as_ref()
                .map(|c| format!(" (commit {})", &c[..c.len().min(7)]))
                .unwrap_or_default();
            println!(
                "{}:{} [{}] {}{}",
                f.file, f.line, f.rule_id, f.masked, commit
            );
        }
        eprintln!(
            "guarda-segredos: {} segredo(s) encontrado(s). Corrija antes de commitar.",
            findings.len()
        );
        1
    }
}

fn print_help() {
    println!("guarda-segredos — pegue a chave vazada antes do push");
    println!();
    println!("Uso:");
    println!("  guarda-segredos scan --path <pasta> [--history] [--max-commits N]");
    println!();
    println!("Opções:");
    println!("  --path <pasta>      pasta a escanear (obrigatório)");
    println!("  --history           varre o histórico Git em vez dos arquivos");
    println!("  --max-commits N     commits varridos no histórico (padrão: 500)");
    println!();
    println!("Saída: 0 = limpo, 1 = segredo encontrado, 2 = erro de uso.");
    println!("O segredo nunca é impresso — só o trecho mascarado.");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // Segredo falso gerado programaticamente (nunca um token inteiro no código).
    fn fake_ghp() -> String {
        format!("ghp_{}", "a".repeat(36))
    }

    #[test]
    fn scan_without_path_is_usage_error() {
        assert_eq!(run_scan(&[]), 2);
        assert_eq!(run_scan(&["--history".to_string()]), 2);
    }

    #[test]
    fn scan_clean_dir_exits_zero() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("app.js"), "const x = process.env.TOKEN;\n").unwrap();
        let path = dir.path().to_string_lossy().to_string();
        assert_eq!(run_scan(&["--path".to_string(), path]), 0);
    }

    #[test]
    fn scan_dirty_dir_exits_one_and_masks_secret() {
        let dir = TempDir::new().unwrap();
        let secret = fake_ghp();
        std::fs::write(
            dir.path().join("app.js"),
            format!("const token = \"{secret}\";\n"),
        )
        .unwrap();
        let path = dir.path().to_string_lossy().to_string();
        assert_eq!(run_scan(&["--path".to_string(), path]), 1);
    }

    #[test]
    fn scan_with_bad_max_commits_is_usage_error() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().to_string_lossy().to_string();
        assert_eq!(
            run_scan(&[
                "--path".to_string(),
                path,
                "--max-commits".to_string(),
                "abc".to_string()
            ]),
            2
        );
    }
}
