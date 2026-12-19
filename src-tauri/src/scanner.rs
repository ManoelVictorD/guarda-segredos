//! Scanner: varredura de pastas e de histórico Git.
//!
//! O segredo encontrado vive SÓ em memória, no campo `secret` de [`Finding`],
//! marcado com `#[serde(skip_serializing)]` — ele nunca atravessa a ponte
//! Tauri para o front-end, nunca vai para log e nunca entra no relatório
//! exportado. O que sai do núcleo Rust é só o trecho mascarado.

use crate::masking::mask_secret;
use crate::rules::{Rule, Severity, COMPILED_RULES};
use ignore::WalkBuilder;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Tamanho máximo de arquivo varrido (1 MiB). Arquivos maiores são
/// ignorados e contados como tal — segredo em dump de 2 GB não é o caso
/// de uso da v1 e varrer tudo travaria a interface.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// Número padrão de commits varridos no histórico (`git log -p`).
pub const DEFAULT_MAX_COMMITS: usize = 500;

/// Estado da verificação de chave viva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveStatus {
    /// Ainda não verificada.
    Unknown,
    /// O provedor confirmou que a chave funciona.
    Alive,
    /// O provedor respondeu que a chave não vale mais.
    Dead,
    /// A v1 só verifica chaves do GitHub ao vivo; o resto é manual.
    Manual,
}

/// Estado do achado no fluxo de trabalho do usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FindingStatus {
    Pending,
    Fixed,
    Ignored,
}

/// Um segredo encontrado.
///
/// O campo `secret` existe só em memória para a correção em 1 clique e
/// para a verificação ao vivo. Ele é excluído da serialização: nenhuma
/// resposta Tauri, nenhum log e nenhum relatório exportado o contém.
#[derive(Clone, Serialize)]
pub struct Finding {
    /// `arquivo:linha:coluna:regra` — estável entre varreduras do mesmo
    /// conteúdo. A coluna entra porque dois segredos da mesma regra na
    /// mesma linha colidiam no id e um sumia do mapa de achados.
    pub id: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub rule_id: String,
    pub rule_name: String,
    pub provider: String,
    /// Trecho mascarado (prefixo…sufixo). É o único texto exibido.
    pub masked: String,
    pub severity: Severity,
    pub live: LiveStatus,
    pub status: FindingStatus,
    /// Justificativa registrada quando o usuário ignora o achado.
    pub ignore_reason: Option<String>,
    /// Commit de origem, quando o achado veio do histórico Git.
    pub commit: Option<String>,
    #[serde(skip_serializing)]
    pub secret: String,
}

impl Finding {
    fn new(
        file: &Path,
        line: usize,
        column: usize,
        rule: &Rule,
        secret: &str,
        commit: Option<String>,
    ) -> Self {
        let file_str = file.to_string_lossy().to_string();
        Finding {
            id: format!("{file_str}:{line}:{column}:{}", rule.id),
            file: file_str,
            line,
            column,
            rule_id: rule.id.to_string(),
            rule_name: rule.name.to_string(),
            provider: rule.provider.to_string(),
            masked: mask_secret(secret),
            severity: rule.severity,
            live: if rule.live_check {
                LiveStatus::Unknown
            } else {
                LiveStatus::Manual
            },
            status: FindingStatus::Pending,
            ignore_reason: None,
            commit,
            secret: secret.to_string(),
        }
    }
}

/// `Debug` manual: o campo `secret` nunca aparece nem em saída de
/// depuração — `#[derive(Debug)]` imprimiria o segredo inteiro em qualquer
/// `println!("{:?}", finding)` ou mensagem de falha de teste. O que é
/// impresso é o trecho mascarado (que já é o que a UI mostra).
impl std::fmt::Debug for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Finding")
            .field("id", &self.id)
            .field("file", &self.file)
            .field("line", &self.line)
            .field("column", &self.column)
            .field("rule_id", &self.rule_id)
            .field("rule_name", &self.rule_name)
            .field("provider", &self.provider)
            .field("masked", &self.masked)
            .field("severity", &self.severity)
            .field("live", &self.live)
            .field("status", &self.status)
            .field("ignore_reason", &self.ignore_reason)
            .field("commit", &self.commit)
            .field("secret", &"<redacted>")
            .finish()
    }
}

/// Aplica as regras a uma linha e devolve os achados (sem duplicar trechos
/// que duas regras casaram — vale a regra mais específica, que vem antes).
pub fn scan_line(file: &Path, line_no: usize, line: &str, commit: Option<&str>) -> Vec<Finding> {
    let mut findings = Vec::new();
    // Intervalos de bytes já reclamados por uma regra mais específica.
    let mut claimed: Vec<(usize, usize)> = Vec::new();
    for (rule, re) in COMPILED_RULES.iter() {
        for caps in re.captures_iter(line) {
            let Some(m) = caps.get(rule.secret_group) else {
                continue;
            };
            let (start, end) = (m.start(), m.end());
            if claimed.iter().any(|(s, e)| start < *e && *s < end) {
                continue;
            }
            if rule.id == "generic-api-key" && is_placeholder_value(m.as_str()) {
                continue;
            }
            claimed.push((start, end));
            findings.push(Finding::new(
                file,
                line_no,
                start + 1,
                rule,
                m.as_str(),
                commit.map(str::to_string),
            ));
        }
    }
    findings
}

/// Valor atribuído que NÃO é segredo: referência a variável de
/// ambiente (`process.env.X`, `os.environ.get(...)`, `${X}`) ou
/// placeholder de documentação. A regra genérica casa a atribuição;
/// este filtro evita acusar o próprio código já corrigido.
fn is_placeholder_value(value: &str) -> bool {
    let v = value.to_lowercase();
    [
        "process.env",
        "os.environ",
        "environ.get",
        "std::env",
        "os.getenv",
        "getenv(",
        "env[",
        "${",
        "example",
        "exemplo",
        "placeholder",
        "sua-chave",
        "sua_senha",
        "troque",
        "your-",
        "your_",
        "xxxx",
        "changeme",
        "redacted",
        "<",
    ]
    .iter()
    .any(|marker| v.contains(marker))
}

/// Pastas que nunca são varridas, mesmo sem `.gitignore` (ruído e lentidão:
/// dependências e artefatos de build não são código do usuário).
const ALWAYS_SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".next",
    ".venv",
    "venv",
    "__pycache__",
];

fn is_binary_sample(bytes: &[u8]) -> bool {
    bytes.iter().take(8192).any(|b| *b == 0)
}

/// Varre uma pasta recursivamente, respeitando o `.gitignore` (e os
/// `.gitignore` globais), pulando pastas de build/dependências e arquivos
/// binários ou maiores que 1 MiB.
pub fn scan_directory(root: &Path) -> Result<Vec<Finding>, String> {
    if !root.is_dir() {
        return Err(format!(
            "o caminho {} não é uma pasta",
            root.to_string_lossy()
        ));
    }
    let walker = WalkBuilder::new(root)
        .hidden(false) // varrer também dotfiles como .env
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .require_git(false) // respeitar .gitignore mesmo fora de um repo Git
        .parents(true)
        .follow_links(false)
        .filter_entry(|e| {
            e.file_name()
                .to_str()
                .map(|name| !ALWAYS_SKIP_DIRS.contains(&name))
                .unwrap_or(true)
        })
        .build();

    let files: Vec<PathBuf> = walker
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter(|e| {
            e.metadata()
                .map(|m| m.len() <= MAX_FILE_BYTES)
                .unwrap_or(false)
        })
        .map(|e| e.into_path())
        .collect();

    let mut findings: Vec<Finding> = files.par_iter().flat_map(|path| scan_file(path)).collect();
    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.rule_id.cmp(&b.rule_id))
    });
    Ok(findings)
}

fn scan_file(path: &Path) -> Vec<Finding> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    if is_binary_sample(&bytes) {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        out.extend(scan_line(path, idx + 1, line, None));
    }
    out
}

/// Erros possíveis ao varrer o histórico Git.
#[derive(Debug)]
pub enum HistoryError {
    GitMissing,
    NotARepo(String),
    GitFailed(String),
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HistoryError::GitMissing => {
                write!(f, "o binário `git` não foi encontrado no PATH")
            }
            HistoryError::NotARepo(path) => {
                write!(f, "{path} não é um repositório Git")
            }
            HistoryError::GitFailed(msg) => write!(f, "o `git log` falhou: {msg}"),
        }
    }
}

/// Varre o histórico Git (`git log -p`) por segredos introduzidos em
/// commits. Por padrão, só os últimos 500 commits — repositório gigante
/// com `git log -p` ilimitado é lento e raramente útil na v1.
///
/// O achado registra o commit de origem. O app NÃO reescreve histórico:
/// só aponta o comando (`git filter-repo`) para o usuário decidir.
pub fn scan_history(repo: &Path, max_commits: usize) -> Result<Vec<Finding>, HistoryError> {
    if Command::new("git").arg("--version").output().is_err() {
        return Err(HistoryError::GitMissing);
    }
    // Repo varrido é entrada NÃO confiável: textconv/ext-diff/fsmonitor
    // configurados no repo executariam comando arbitrário durante o
    // `git log -p` (comprovado na auditoria 12/12). Tudo desligado, e
    // GIT_DIR/GIT_WORK_TREE do ambiente não redirecionam a varredura.
    let output = Command::new("git")
        .args([
            "-c",
            "core.fsmonitor=",
            "-c",
            "core.pager=cat",
            "-C",
            &repo.to_string_lossy(),
            "log",
            "-p",
            "--no-merges",
            "--no-textconv",
            "--no-ext-diff",
            &format!("--max-count={max_commits}"),
            "--pretty=format:COMMIT:%H",
        ])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .map_err(|e| HistoryError::GitFailed(e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a git repository") || stderr.contains("does not exist") {
            return Err(HistoryError::NotARepo(repo.to_string_lossy().to_string()));
        }
        return Err(HistoryError::GitFailed(stderr.to_string()));
    }
    Ok(parse_git_log_p(&String::from_utf8_lossy(&output.stdout)))
}

/// Interpreta a saída de `git log -p --pretty=format:COMMIT:%H`.
///
/// Acompanha o commit atual, o arquivo atual e o número da linha no lado
/// novo do diff (via cabeçalhos `@@ -a,b +c,d @@`), para achar segredos em
/// linhas adicionadas com arquivo, linha e commit corretos.
pub fn parse_git_log_p(log: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut current_commit: Option<String> = None;
    let mut current_file: Option<PathBuf> = None;
    let mut new_line: usize = 0;

    for raw in log.lines() {
        if let Some(hash) = raw.strip_prefix("COMMIT:") {
            current_commit = Some(hash.trim().to_string());
            current_file = None;
            continue;
        }
        if let Some(rest) = raw.strip_prefix("+++ b/") {
            current_file = Some(PathBuf::from(rest.trim()));
            continue;
        }
        if raw.starts_with("+++ ") && current_file.is_none() {
            // Arquivo novo sem prefixo b/ (ex.: /dev/null) — ignorar.
            continue;
        }
        if let Some(hunk) = raw.strip_prefix("@@ ") {
            // @@ -a,b +c,d @@ — o número depois do '+' é a linha inicial.
            if let Some(plus) = hunk.split('+').nth(1) {
                let num: String = plus.chars().take_while(|c| c.is_ascii_digit()).collect();
                new_line = num.parse().unwrap_or(1);
            }
            continue;
        }
        if raw.starts_with("diff --git") {
            current_file = None;
            continue;
        }
        let Some(file) = &current_file else {
            continue;
        };
        if let Some(added) = raw.strip_prefix('+') {
            if raw.starts_with("+++") {
                continue;
            }
            let line_no = new_line;
            new_line += 1;
            for mut finding in scan_line(file, line_no, added, current_commit.as_deref()) {
                // Um mesmo segredo pode aparecer em vários commits; a v1
                // mostra só a primeira ocorrência (a mais antiga no log).
                let key = format!("{}:{}:{}", finding.file, finding.rule_id, finding.secret);
                if seen.insert(key) {
                    finding.id = format!(
                        "{}:{}:{}@{}",
                        finding.file,
                        finding.line,
                        finding.rule_id,
                        current_commit.clone().unwrap_or_default()
                    );
                    findings.push(finding);
                }
            }
        } else if raw.starts_with(' ') {
            new_line += 1;
        }
        // Linhas '-' (removidas) não avançam o contador do lado novo.
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // Segredo falso gerado programaticamente (nunca um token inteiro no código).
    fn fake_ghp() -> String {
        format!("ghp_{}", "a".repeat(36))
    }

    #[test]
    fn scan_line_deduplicates_overlapping_rules() {
        // A linha casa com github-pat E com generic-api-key; vale só a específica.
        let line = format!("const token = \"{}\";", fake_ghp());
        let findings = scan_line(Path::new("config.js"), 1, &line, None);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "github-pat");
    }

    #[test]
    fn scan_line_reports_column_and_masked_only() {
        let secret = "A".repeat(40);
        let line = format!("aws_secret_access_key = \"{secret}\"");
        let findings = scan_line(Path::new("app.py"), 42, &line, None);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].line, 42);
        assert!(findings[0].column > 0);
        assert!(!findings[0].masked.contains(&secret));
        assert_eq!(findings[0].live, LiveStatus::Manual);
    }

    #[test]
    fn scan_line_returns_nothing_for_clean_lines() {
        let findings = scan_line(
            Path::new("app.py"),
            1,
            "token = os.environ.get(\"GITHUB_TOKEN\")",
            None,
        );
        assert!(findings.is_empty());
    }

    #[test]
    fn findings_never_serialize_the_secret() {
        let secret = format!("sk_live_{}", "a".repeat(24));
        let line = format!("const key = \"{secret}\";");
        let findings = scan_line(Path::new("config.js"), 1, &line, None);
        assert_eq!(findings.len(), 1);
        let json = serde_json::to_string(&findings[0]).unwrap();
        assert!(
            !json.contains(&secret),
            "o segredo vazou na serialização com {} caracteres",
            json.chars().count()
        );
        assert!(json.contains("sk_l"));
        assert!(json.contains("masked"));
    }

    #[test]
    fn debug_output_never_contains_the_secret() {
        let secret = format!("sk_live_{}", "a".repeat(24));
        let line = format!("const key = \"{secret}\";");
        let findings = scan_line(Path::new("config.js"), 1, &line, None);
        assert_eq!(findings.len(), 1);
        let debug = format!("{:?}", findings[0]);
        assert!(
            !debug.contains(&secret),
            "o segredo vazou na saída Debug com {} caracteres",
            debug.chars().count()
        );
        assert!(debug.contains("<redacted>"));
    }

    #[test]
    fn parse_git_log_p_finds_secret_in_added_line() {
        let log = format!(
            "\
COMMIT:abc123
diff --git a/config.js b/config.js
index 111..222 100644
--- a/config.js
+++ b/config.js
@@ -1,2 +1,3 @@
 const a = 1;
+const token = \"{}\";
 const b = 2;
",
            fake_ghp()
        );
        let findings = parse_git_log_p(&log);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "github-pat");
        assert_eq!(findings[0].line, 2);
        assert_eq!(findings[0].commit.as_deref(), Some("abc123"));
        assert_eq!(findings[0].file, "config.js");
    }

    #[test]
    fn parse_git_log_p_ignores_removed_lines() {
        let log = format!(
            "\
COMMIT:def456
diff --git a/old.js b/old.js
index 111..222 100644
--- a/old.js
+++ b/old.js
@@ -1,2 +1,1 @@
-const token = \"{}\";
 const b = 2;
",
            fake_ghp()
        );
        // Linha removida não é achado: o segredo já não está no arquivo.
        let findings = parse_git_log_p(&log);
        assert!(findings.is_empty());
    }

    #[test]
    fn scan_directory_rejects_non_directory() {
        let err = scan_directory(Path::new("/caminho/que/nao/existe")).unwrap_err();
        assert!(err.contains("não é uma pasta"));
    }

    // --- Auditoria 12/12 (frente 3, grupo B): regressões do scanner ---

    #[test]
    fn two_findings_same_line_have_distinct_ids() {
        let line = format!("a=\"ghp_{}\" b=\"ghp_{}\"", "a".repeat(36), "b".repeat(36));
        let findings = scan_line(Path::new("f.js"), 1, &line, None);
        assert_eq!(findings.len(), 2);
        assert_ne!(findings[0].id, findings[1].id);
    }

    #[test]
    fn generic_ignores_env_reference_and_placeholder() {
        for line in [
            "token = process.env.GITHUB_TOKEN",
            "api_key = \"sua-chave-aqui-exemplo-123456\"",
            "senha = \"troque-esta-senha-agora-mesmo\"",
        ] {
            let findings = scan_line(Path::new("a.js"), 1, line, None);
            assert!(
                findings.is_empty(),
                "falso positivo em linha com {} caracteres: {} achados",
                line.chars().count(),
                findings.len()
            );
        }
    }
}
