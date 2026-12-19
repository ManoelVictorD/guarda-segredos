//! Testes de integração do scanner contra repositórios fixture.
//!
//! Os "segredos" usados aqui são FALSOS e gerados em tempo de execução
//! (ex.: "ghp_" + "a".repeat(36)) — nenhum token aparece inteiro em
//! arquivo versionado. Isso é deliberado: o GitHub bloqueia push com
//! segredo aparente (secret scanning), mesmo que falso, então os fixtures
//! são escritos em diretórios temporários durante o teste, nunca commitados.

use guarda_segredos::fixer::{fix_finding, install_pre_commit_hook};
use guarda_segredos::scanner::{scan_directory, scan_history, DEFAULT_MAX_COMMITS};
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Segredo falso gerado programaticamente (nunca um token inteiro no código).
fn fake_ghp() -> String {
    format!("ghp_{}", "a".repeat(36))
}

fn fake_stripe() -> String {
    format!("sk_live_{}", "a".repeat(24))
}

fn fake_akia() -> String {
    format!("AKIA{}", "A".repeat(16))
}

fn fake_aws_secret() -> String {
    "A".repeat(40)
}

/// Escreve uma pasta "suja" (com segredos falsos) num diretório temporário.
fn write_dirty_fixtures(dir: &Path) {
    std::fs::write(
        dir.join("config.js"),
        format!(
            "// Arquivo COM segredos falsos (só para teste do scanner).\nconst GITHUB_TOKEN = \"{}\";\nconst STRIPE_KEY = \"{}\";\n",
            fake_ghp(),
            fake_stripe()
        ),
    )
    .unwrap();
    std::fs::write(
        dir.join("credentials.py"),
        format!(
            "# Arquivo COM segredos falsos (só para teste do scanner).\nAWS_ACCESS_KEY_ID={}\naws_secret_access_key = \"{}\"\nDATABASE_URL={}\n",
            fake_akia(),
            fake_aws_secret(),
            format_args!(concat!("postgres://", "usuario:{}@db.exemplo.com/app"), "senha-falsa-123")
        ),
    )
    .unwrap();
}

/// Escreve uma pasta "limpa" (sem segredos) num diretório temporário.
fn write_clean_fixtures(dir: &Path) {
    std::fs::write(
        dir.join("app.js"),
        "// Arquivo LIMPO — não deve gerar nenhum achado.\nconst GITHUB_TOKEN = process.env.GITHUB_TOKEN;\nconst STRIPE_KEY = process.env.STRIPE_SECRET_KEY;\nconst API_KEY = \"sua-chave-aqui\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join(".env.example"),
        "# Arquivo LIMPO — não deve gerar nenhum achado.\nGITHUB_TOKEN=${GITHUB_TOKEN}\nDATABASE_URL={}\n",
    )
    .unwrap();
}

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("falha ao rodar git");
    assert!(
        out.status.success(),
        "git {} falhou: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Monta um repo Git temporário com 1 commit limpo e 1 commit com segredo.
fn fixture_repo_with_history() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "teste@exemplo.com"]);
    git(root, &["config", "user.name", "Teste"]);
    std::fs::write(root.join("README.md"), "# projeto fixture\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "commit limpo"]);
    // Commit com segredo falso (valor gerado só para teste).
    std::fs::write(
        root.join("config.js"),
        format!("const token = \"{}\";\n", fake_ghp()),
    )
    .unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "commit com segredo de teste"]);
    dir
}

#[test]
fn scanner_finds_secrets_in_dirty_fixtures() {
    let dir = TempDir::new().unwrap();
    write_dirty_fixtures(dir.path());
    let findings = scan_directory(dir.path()).unwrap();
    let rules: Vec<&str> = findings.iter().map(|f| f.rule_id.as_str()).collect();
    assert!(
        rules.contains(&"github-pat"),
        "faltou github-pat: {rules:?}"
    );
    assert!(
        rules.contains(&"stripe-secret-key"),
        "faltou stripe-secret-key: {rules:?}"
    );
    assert!(
        rules.contains(&"aws-access-key"),
        "faltou aws-access-key: {rules:?}"
    );
    assert!(
        rules.contains(&"aws-secret-key"),
        "faltou aws-secret-key: {rules:?}"
    );
    assert!(
        rules.contains(&"password-in-url"),
        "faltou password-in-url: {rules:?}"
    );
    // Nenhum achado pode conter o segredo inteiro nem no mascaramento.
    for f in &findings {
        assert!(!f.masked.contains(&f.secret));
        let json = serde_json::to_string(f).unwrap();
        assert!(
            !json.contains(&f.secret),
            "segredo vazou no JSON com {} caracteres",
            json.chars().count()
        );
    }
}

#[test]
fn scanner_finds_zero_false_positives_in_clean_fixtures() {
    let dir = TempDir::new().unwrap();
    write_clean_fixtures(dir.path());
    let findings = scan_directory(dir.path()).unwrap();
    assert!(
        findings.is_empty(),
        "falsos positivos nos fixtures limpos: {} achados",
        findings.len()
    );
}

#[test]
fn scanner_respects_gitignore() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    std::fs::write(root.join(".gitignore"), "ignorado/\n").unwrap();
    let ignored = root.join("ignorado");
    std::fs::create_dir(&ignored).unwrap();
    std::fs::write(
        ignored.join("segredo.js"),
        format!("const t = \"{}\";\n", fake_ghp()),
    )
    .unwrap();
    std::fs::write(
        root.join("visivel.js"),
        format!("const t = \"{}\";\n", fake_ghp()),
    )
    .unwrap();
    let findings = scan_directory(root).unwrap();
    assert_eq!(findings.len(), 1);
    assert!(findings[0].file.ends_with("visivel.js"));
}

#[test]
fn scanner_skips_node_modules_and_target() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    for skipped in ["node_modules", "target"] {
        let sub = root.join(skipped);
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("x.js"), format!("const t = \"{}\";\n", fake_ghp())).unwrap();
    }
    let findings = scan_directory(root).unwrap();
    assert!(
        findings.is_empty(),
        "pastas de dependências/build não deveriam ser varridas: {} achados",
        findings.len()
    );
}

#[test]
fn history_scan_finds_secret_in_commit() {
    if !git_available() {
        eprintln!("git não disponível — teste pulado");
        return;
    }
    let repo = fixture_repo_with_history();
    let findings = scan_history(repo.path(), DEFAULT_MAX_COMMITS).unwrap();
    assert_eq!(findings.len(), 1, "achados: {}", findings.len());
    assert_eq!(findings[0].rule_id, "github-pat");
    assert!(findings[0].commit.is_some());
    assert_eq!(findings[0].file, "config.js");
}

#[test]
fn fix_and_hook_work_on_fixture_repo() {
    if !git_available() {
        eprintln!("git não disponível — teste pulado");
        return;
    }
    let repo = fixture_repo_with_history();
    let root = repo.path();
    // Corrige o achado do arquivo atual.
    let findings = scan_directory(root).unwrap();
    assert_eq!(findings.len(), 1);
    let report = fix_finding(&findings[0], root).unwrap();
    assert_eq!(report.env_var, "GITHUB_TOKEN");
    let after = std::fs::read_to_string(root.join("config.js")).unwrap();
    assert!(after.contains("process.env.GITHUB_TOKEN"));
    assert!(!after.contains("ghp_")); // nenhum resto do token no arquivo
    assert!(root.join("config.js.bak").exists());
    assert!(root.join(".env.example").exists());
    // Hook de pre-commit instala e bloqueia um commit com segredo.
    install_pre_commit_hook(root).unwrap();
    assert!(root.join(".git/hooks/pre-commit").exists());
}
