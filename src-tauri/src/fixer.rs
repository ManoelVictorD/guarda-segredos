//! Correção em 1 clique + hook de pre-commit.
//!
//! A correção:
//! 1. garante `*.bak` no `.gitignore` ANTES de criar qualquer backup
//!    (o backup contém o segredo em texto claro — sem isso, um `git add .`
//!    commitaria o vazamento de volta);
//! 2. faz backup `<arquivo>.bak` antes de reescrever qualquer coisa;
//! 3. substitui o literal do segredo por uma referência a variável de
//!    ambiente, conforme o tipo do arquivo;
//! 4. garante a entrada `NOME=` no `.env.example` da pasta escaneada;
//! 5. sugere a linha `.env` no `.gitignore`, se ainda não estiver lá.
//!
//! O que a correção NÃO faz: reescrever histórico Git, tocar em arquivo
//! `.env` (o `.env` é para ser removido do Git, não reescrito) nem corrigir
//! bloco de chave privada PEM (várias linhas — corrigir à mão).

use crate::rules::{rule_by_id, Rule};
use crate::scanner::Finding;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Resultado da correção, exibido ao usuário.
#[derive(Debug, Clone, Serialize)]
pub struct FixReport {
    pub file: String,
    pub backup: String,
    pub env_var: String,
    pub placeholder: String,
    /// Sugestão de `.gitignore`, quando o `.env` ainda não está ignorado.
    pub gitignore_suggestion: Option<String>,
    /// Verdadeiro quando a correção adicionou `*.bak` ao `.gitignore`.
    pub gitignore_bak_added: bool,
    pub message: String,
}

/// Referência a variável de ambiente conforme o tipo do arquivo.
/// Extensão em qualquer caixa (`config.JS` é JavaScript do mesmo jeito).
pub fn env_placeholder(rule: &Rule, path: &Path) -> String {
    let env = rule.env_var;
    // Senha dentro de URL: a referência tem que caber na URL
    // (URL de conexão com ${DATABASE_PASSWORD} no lugar da senha), não ser expressão
    // da linguagem colada no meio da string de conexão.
    if rule.id == "password-in-url" {
        return format!("${{{env}}}");
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" => {
            format!("process.env.{env}")
        }
        "py" => format!("os.environ.get(\"{env}\")"),
        "rs" => format!("std::env::var(\"{env}\").unwrap_or_default()"),
        "go" => format!("os.Getenv(\"{env}\")"),
        "rb" => format!("ENV[\"{env}\"]"),
        "php" => format!("$_ENV['{env}']"),
        _ => format!("${{{env}}}"),
    }
}

/// Substitui o segredo pelo placeholder SEM gerar código inválido.
///
/// Quando o segredo é o literal inteiro entre aspas (`"ghp_..."`) e o
/// placeholder é expressão da linguagem (`process.env.X`,
/// `os.environ.get("X")`), as aspas saem junto — `"process.env.X"`
/// seria só uma string com o nome, e `"os.environ.get("X")"` nem
/// compila. Placeholder `${VAR}` (YAML/JSON/shell) mantém as aspas.
fn replace_secret(original: &str, secret: &str, placeholder: &str) -> String {
    let is_code = !placeholder.starts_with("${");
    let mut out = String::with_capacity(original.len());
    let mut rest = original;
    while let Some(pos) = rest.find(secret) {
        let before = &rest[..pos];
        let after = &rest[pos + secret.len()..];
        let quote_before = before.chars().last();
        let quote_after = after.chars().next();
        let whole_literal = is_code
            && matches!(quote_before, Some('"') | Some('\'') | Some('`'))
            && quote_before == quote_after;
        if whole_literal {
            out.push_str(&before[..before.len() - quote_before.unwrap().len_utf8()]);
            out.push_str(placeholder);
            rest = &after[quote_after.unwrap().len_utf8()..];
        } else {
            out.push_str(before);
            out.push_str(placeholder);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Nome do arquivo de backup (o original + `.bak`).
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".bak");
    PathBuf::from(name)
}

fn is_dotenv_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n == ".env" || n.starts_with(".env."))
        .unwrap_or(false)
}

/// Corrige um achado: reescreve o arquivo com backup, atualiza o
/// `.env.example` e sugere o `.gitignore`.
///
/// `scan_root` é a pasta que foi escaneada — é nela que vivem o
/// `.env.example` e o `.gitignore` do projeto do usuário.
pub fn fix_finding(finding: &Finding, scan_root: &Path) -> Result<FixReport, String> {
    let Some(rule) = rule_by_id(&finding.rule_id) else {
        return Err(format!("regra desconhecida: {}", finding.rule_id));
    };
    if !rule.fixable {
        return Err(format!(
            "a regra {} não tem correção automática segura — o segredo ocupa \
             várias linhas (ex.: chave privada). Substitua à mão por uma \
             variável de ambiente e apague o bloco do arquivo.",
            finding.rule_id
        ));
    }
    let path = Path::new(&finding.file);
    if is_dotenv_file(path) {
        return Err(
            "o achado está num arquivo .env: não reescrevo .env. Remova o \
             arquivo do Git (`git rm --cached .env`), garanta que `.env` está \
             no .gitignore e mova os valores para um gerenciador de segredos."
                .to_string(),
        );
    }
    if finding.commit.is_some() {
        return Err(
            "o achado veio do histórico Git: corrigir o arquivo atual não \
             apaga o segredo do histórico. Rode `git filter-repo --replace-text` \
             (ou `git filter-branch`) e gire a chave — o histórico reescrito \
             precisa de `git push --force` coordenado com a equipe."
                .to_string(),
        );
    }
    if finding.secret.is_empty() {
        return Err("não há segredo em memória para corrigir (re-escaneie a pasta).".to_string());
    }
    // A correção só reescreve arquivos dentro da pasta escaneada: um
    // symlink dentro da pasta apontando para fora (ex.: ~/.aws/credentials)
    // faria a correção reescrever um arquivo fora do escopo do scan.
    // `canonicalize` resolve symlinks nos dois lados antes de comparar.
    let root_canonical = scan_root
        .canonicalize()
        .map_err(|e| format!("não consegui resolver a pasta escaneada: {e}"))?;
    let file_canonical = path
        .canonicalize()
        .map_err(|e| format!("não consegui resolver {}: {e}", path.to_string_lossy()))?;
    if !file_canonical.starts_with(&root_canonical) {
        return Err(format!(
            "o arquivo {} está fora da pasta escaneada — a correção só reescreve arquivos dentro dela.",
            path.to_string_lossy()
        ));
    }
    let original = std::fs::read_to_string(path)
        .map_err(|e| format!("não consegui ler {}: {e}", path.to_string_lossy()))?;
    if !original.contains(&finding.secret) {
        return Err(
            "o segredo não está mais no arquivo (ele mudou desde a varredura). \
             Re-escaneie a pasta e tente de novo."
                .to_string(),
        );
    }
    let backup = backup_path(path);
    // O backup guarda o segredo em texto claro: o `.gitignore` tem que
    // ignorar `*.bak` ANTES de o arquivo existir — se a escrita do
    // .gitignore falhar, aborta sem criar o backup nem reescrever nada.
    let gitignore_bak_added = ensure_gitignore_entry(scan_root, "*.bak")?;
    std::fs::copy(path, &backup).map_err(|e| {
        format!(
            "não consegui criar o backup {}: {e}",
            backup.to_string_lossy()
        )
    })?;
    let placeholder = env_placeholder(rule, path);
    let fixed = replace_secret(&original, &finding.secret, &placeholder);
    std::fs::write(path, fixed)
        .map_err(|e| format!("não consegui reescrever {}: {e}", path.to_string_lossy()))?;

    ensure_env_example(scan_root, rule.env_var)?;
    let gitignore_suggestion = gitignore_suggestion(scan_root);

    Ok(FixReport {
        file: finding.file.clone(),
        backup: backup.to_string_lossy().to_string(),
        env_var: rule.env_var.to_string(),
        placeholder,
        gitignore_suggestion,
        gitignore_bak_added,
        message: format!(
            "Corrigido: o segredo em {} foi trocado por {} (backup em {}). \
             Adicione o valor real no .env local — nunca commite o .env.{}",
            finding.file,
            rule.env_var,
            backup.to_string_lossy(),
            if gitignore_bak_added {
                " `*.bak` foi adicionado ao .gitignore para o backup (que contém o segredo) nunca ser commitado."
            } else {
                ""
            }
        ),
    })
}

/// Garante a linha `NOME=` no `.env.example` (cria o arquivo se preciso;
/// não duplica se a variável já estiver lá).
pub fn ensure_env_example(scan_root: &Path, env_var: &str) -> Result<(), String> {
    let path = scan_root.join(".env.example");
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let already = current.lines().any(|l| {
        let l = l.trim();
        l == env_var || l.starts_with(&format!("{env_var}="))
    });
    if already {
        return Ok(());
    }
    let mut content = current;
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&format!("{env_var}=\n"));
    std::fs::write(&path, content).map_err(|e| format!("não consegui atualizar .env.example: {e}"))
}

/// Garante uma linha no `.gitignore` da pasta escaneada (cria o arquivo
/// se preciso; não duplica se a entrada já estiver lá). Devolve `true`
/// quando a entrada foi adicionada.
///
/// Usado para `*.bak`: o backup da correção contém o segredo em texto
/// claro, e só a sugestão não basta — um `git add .` descuidado
/// commitaria o vazamento de volta. A escrita acontece ANTES de o backup
/// existir, para que nenhuma falha deixe um `.bak` desprotegido.
pub fn ensure_gitignore_entry(scan_root: &Path, entry: &str) -> Result<bool, String> {
    let path = scan_root.join(".gitignore");
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let already = current.lines().any(|l| l.trim() == entry);
    if already {
        return Ok(false);
    }
    let mut content = current;
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(entry);
    content.push('\n');
    std::fs::write(&path, content)
        .map_err(|e| format!("não consegui atualizar .gitignore: {e}"))?;
    Ok(true)
}

/// Sugere a linha `.env` no `.gitignore` quando ela ainda não existe.
pub fn gitignore_suggestion(scan_root: &Path) -> Option<String> {
    let path = scan_root.join(".gitignore");
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let has = current
        .lines()
        .any(|l| l.trim() == ".env" || l.trim() == ".env*");
    if has {
        None
    } else {
        Some("Adicione `.env` ao .gitignore do projeto para o arquivo com os valores reais nunca ser commitado.".to_string())
    }
}

/// Script do hook de pre-commit instalado pelo app.
pub const PRE_COMMIT_HOOK: &str = r#"#!/bin/sh
# Gerado pelo guarda-segredos — bloqueia o commit quando há segredo no código.
# Para pular numa emergência (não recomendado): git commit --no-verify
if command -v guarda-segredos >/dev/null 2>&1; then
  guarda-segredos scan --path .
  status=$?
  if [ $status -ne 0 ]; then
    echo "guarda-segredos: segredo detectado — commit bloqueado. Corrija antes de commitar." >&2
    exit 1
  fi
else
  echo "guarda-segredos: binário não encontrado no PATH; hook ignorado (instale o app e garanta que 'guarda-segredos' está no PATH)." >&2
fi
"#;

/// Instala o hook de pre-commit em `.git/hooks/pre-commit` do repositório.
pub fn install_pre_commit_hook(repo_path: &Path) -> Result<String, String> {
    let git_dir = repo_path.join(".git");
    if !git_dir.is_dir() {
        return Err(format!(
            "{} não é um repositório Git (não há pasta .git)",
            repo_path.to_string_lossy()
        ));
    }
    let hooks_dir = git_dir.join("hooks");
    std::fs::create_dir_all(&hooks_dir)
        .map_err(|e| format!("não consegui criar .git/hooks: {e}"))?;
    let hook_path = hooks_dir.join("pre-commit");
    if hook_path.exists() {
        let existing = std::fs::read_to_string(&hook_path).unwrap_or_default();
        if existing.contains("guarda-segredos") {
            return Ok("o hook do guarda-segredos já está instalado.".to_string());
        }
        return Err(
            "já existe um hook de pre-commit que não é do guarda-segredos. \
             Faça backup dele, junte os dois scripts à mão e instale de novo."
                .to_string(),
        );
    }
    std::fs::write(&hook_path, PRE_COMMIT_HOOK)
        .map_err(|e| format!("não consegui escrever o hook: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("não consegui tornar o hook executável: {e}"))?;
    }
    Ok(format!(
        "Hook de pre-commit instalado em {}. Commits com segredo serão bloqueados.",
        hook_path.to_string_lossy()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::rule_by_id;
    use crate::scanner::{FindingStatus, LiveStatus};
    use std::path::Path;
    use tempfile::TempDir;

    fn fake_finding(file: &Path, secret: &str, rule_id: &str) -> Finding {
        Finding {
            id: "teste:1:regra".to_string(),
            file: file.to_string_lossy().to_string(),
            line: 1,
            column: 1,
            rule_id: rule_id.to_string(),
            rule_name: "Teste".to_string(),
            provider: "github".to_string(),
            masked: crate::masking::mask_secret(secret),
            severity: crate::rules::Severity::High,
            live: LiveStatus::Unknown,
            status: FindingStatus::Pending,
            ignore_reason: None,
            commit: None,
            secret: secret.to_string(),
        }
    }

    // Segredo falso gerado programaticamente (nunca um token inteiro no código).
    fn fake_ghp() -> String {
        format!("ghp_{}", "a".repeat(36))
    }

    #[test]
    fn placeholder_depends_on_file_type() {
        let rule = rule_by_id("github-pat").unwrap();
        assert_eq!(
            env_placeholder(rule, Path::new("app.js")),
            "process.env.GITHUB_TOKEN"
        );
        assert_eq!(
            env_placeholder(rule, Path::new("app.py")),
            "os.environ.get(\"GITHUB_TOKEN\")"
        );
        assert_eq!(
            env_placeholder(rule, Path::new("config.yaml")),
            "${GITHUB_TOKEN}"
        );
        assert_eq!(
            env_placeholder(rule, Path::new("main.go")),
            "os.Getenv(\"GITHUB_TOKEN\")"
        );
    }

    #[test]
    fn fix_rewrites_file_and_creates_backup() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("config.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("const token = \"{secret}\";\n")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        let report = fix_finding(&finding, dir.path()).unwrap();
        assert_eq!(report.env_var, "GITHUB_TOKEN");
        assert_eq!(report.placeholder, "process.env.GITHUB_TOKEN");
        // Arquivo reescrito sem o segredo...
        let after = std::fs::read_to_string(&file).unwrap();
        assert!(!after.contains(&secret));
        assert!(after.contains("process.env.GITHUB_TOKEN"));
        // ...e backup com o conteúdo original.
        let backup = std::fs::read_to_string(report.backup).unwrap();
        assert!(backup.contains(&secret));
        // .env.example criado com a variável.
        let example = std::fs::read_to_string(dir.path().join(".env.example")).unwrap();
        assert!(example.contains("GITHUB_TOKEN="));
    }

    #[test]
    fn fix_does_not_duplicate_env_example_entry() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join(".env.example"), "GITHUB_TOKEN=\n").unwrap();
        let file = dir.path().join("a.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("\"{secret}\"")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        fix_finding(&finding, dir.path()).unwrap();
        let example = std::fs::read_to_string(dir.path().join(".env.example")).unwrap();
        assert_eq!(example.matches("GITHUB_TOKEN=").count(), 1);
    }

    #[test]
    fn fix_adds_bak_to_gitignore() {
        // Passada 4: o backup contém o segredo em texto claro — a correção
        // garante `*.bak` no .gitignore ANTES de criá-lo, para um
        // `git add .` nunca commitar o vazamento de volta.
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("config.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("const token = \"{secret}\";\n")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        let report = fix_finding(&finding, dir.path()).unwrap();
        assert!(report.gitignore_bak_added);
        let gitignore = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        assert!(gitignore.lines().any(|l| l.trim() == "*.bak"));
        // O backup existe e continua com o segredo (é o ponto dele) —
        // mas agora está ignorado pelo Git.
        assert!(std::fs::read_to_string(report.backup)
            .unwrap()
            .contains(&secret));
    }

    #[test]
    fn fix_does_not_duplicate_bak_entry() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join(".gitignore"), "node_modules/\n*.bak\n").unwrap();
        let file = dir.path().join("a.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("\"{secret}\"")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        let report = fix_finding(&finding, dir.path()).unwrap();
        assert!(!report.gitignore_bak_added);
        let gitignore = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        assert_eq!(gitignore.lines().filter(|l| l.trim() == "*.bak").count(), 1);
        // O conteúdo pré-existente do .gitignore foi preservado.
        assert!(gitignore.contains("node_modules/"));
    }

    #[test]
    fn fix_refuses_dotenv_files() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join(".env");
        std::fs::write(&file, "TOKEN=abc\n").unwrap();
        let finding = fake_finding(&file, "abc", "generic-api-key");
        let err = fix_finding(&finding, dir.path()).unwrap_err();
        assert!(err.contains(".env"));
        // O arquivo não foi tocado nem recebeu backup.
        assert!(!dir.path().join(".env.bak").exists());
    }

    #[test]
    fn fix_refuses_file_outside_scan_root() {
        // Achado cujo arquivo vive fora da pasta escaneada (ex.: alvo de
        // symlink): a correção recusa e não toca no arquivo.
        let dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let file = outside.path().join("config.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("const token = \"{secret}\";\n")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        let err = fix_finding(&finding, dir.path()).unwrap_err();
        assert!(err.contains("fora da pasta escaneada"));
        // O arquivo fora do escopo não foi tocado nem recebeu backup.
        assert!(std::fs::read_to_string(&file).unwrap().contains(&secret));
        assert!(!outside.path().join("config.js.bak").exists());
    }

    #[test]
    fn fix_refuses_private_key_blocks() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("key.pem");
        std::fs::write(&file, "-----BEGIN PRIVATE KEY-----\nabc\n").unwrap();
        let finding = fake_finding(&file, "-----BEGIN PRIVATE KEY-----", "private-key");
        let err = fix_finding(&finding, dir.path()).unwrap_err();
        assert!(err.contains("não tem correção automática"));
    }

    #[test]
    fn fix_refuses_history_findings() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("a.js");
        std::fs::write(&file, "\"x\"").unwrap();
        let mut finding = fake_finding(&file, "x", "github-pat");
        finding.commit = Some("abc123".to_string());
        let err = fix_finding(&finding, dir.path()).unwrap_err();
        assert!(err.contains("histórico Git"));
    }

    #[test]
    fn install_hook_writes_executable_script() {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join(".git/hooks")).unwrap();
        let msg = install_pre_commit_hook(dir.path()).unwrap();
        assert!(msg.contains("instalado"));
        let hook = std::fs::read_to_string(dir.path().join(".git/hooks/pre-commit")).unwrap();
        assert!(hook.contains("guarda-segredos scan --path ."));
        assert!(hook.contains("commit bloqueado"));
        // Segunda instalação é idempotente.
        assert!(install_pre_commit_hook(dir.path())
            .unwrap()
            .contains("já está instalado"));
    }

    #[test]
    fn install_hook_refuses_without_git_dir() {
        let dir = TempDir::new().unwrap();
        let err = install_pre_commit_hook(dir.path()).unwrap_err();
        assert!(err.contains("não é um repositório Git"));
    }

    #[test]
    fn gitignore_suggestion_only_when_missing() {
        let dir = TempDir::new().unwrap();
        assert!(gitignore_suggestion(dir.path()).is_some());
        std::fs::write(dir.path().join(".gitignore"), ".env\nnode_modules/\n").unwrap();
        assert!(gitignore_suggestion(dir.path()).is_none());
    }

    // --- Auditoria 12/12 (frente 3, grupo B): regressões do fixer ---

    #[test]
    fn fix_removes_quotes_around_code_placeholder_js() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("config.js");
        let secret = fake_ghp();
        std::fs::write(&file, format!("const token = \"{secret}\";\n")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        fix_finding(&finding, dir.path()).unwrap();
        let after = std::fs::read_to_string(&file).unwrap();
        assert_eq!(after, "const token = process.env.GITHUB_TOKEN;\n");
    }

    #[test]
    fn fix_removes_quotes_around_code_placeholder_python() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("app.py");
        let secret = fake_ghp();
        std::fs::write(&file, format!("token = \"{secret}\"\n")).unwrap();
        let finding = fake_finding(&file, &secret, "github-pat");
        fix_finding(&finding, dir.path()).unwrap();
        let after = std::fs::read_to_string(&file).unwrap();
        assert_eq!(after, "token = os.environ.get(\"GITHUB_TOKEN\")\n");
    }

    #[test]
    fn placeholder_uppercase_extension_and_yaml_quotes_kept() {
        let rule = rule_by_id("github-pat").unwrap();
        assert_eq!(
            env_placeholder(rule, Path::new("config.JS")),
            "process.env.GITHUB_TOKEN"
        );
        assert_eq!(
            replace_secret("token: \"segredo\"", "segredo", "${GITHUB_TOKEN}"),
            "token: \"${GITHUB_TOKEN}\""
        );
    }
}
