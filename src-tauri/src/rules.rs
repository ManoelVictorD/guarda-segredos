//! Catálogo de regras de detecção de segredos.
//!
//! Os padrões são derivados das regras padrão abertas do Gitleaks
//! (<https://github.com/gitleaks/gitleaks>, licença MIT), simplificados e
//! calibrados para a v1 do guarda-segredos. Regras específicas vêm antes das
//! genéricas: quando dois padrões casam no mesmo trecho, vale o primeiro
//! (ver `scanner::deduplicate`).
//!
//! Nenhuma regra contém um segredo real: os exemplos nos testes usam
//! valores falsos gerados para teste (ver `.gitleaks.toml` na raiz).

use regex::Regex;
use std::sync::LazyLock;

/// Severidade do achado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    High,
    Medium,
}

/// Uma regra de detecção.
///
/// * `secret_group`: grupo de captura que contém o segredo (`0` = o match
///   inteiro). Grupos são usados nas regras ancoradas em palavra-chave, onde
///   o match inclui o nome da variável e só o valor é o segredo.
/// * `live_check`: `true` só para chaves do GitHub — o único provedor com
///   verificação ao vivo na v1.
/// * `fixable`: `false` quando a correção automática não é segura (ex.:
///   bloco de chave privada PEM, que não é um literal de uma linha só).
/// * `env_var`: nome sugerido da variável de ambiente na correção.
#[derive(Debug, Clone)]
pub struct Rule {
    pub id: &'static str,
    pub name: &'static str,
    pub provider: &'static str,
    pub pattern: &'static str,
    pub secret_group: usize,
    pub severity: Severity,
    pub description: &'static str,
    pub env_var: &'static str,
    pub live_check: bool,
    pub fixable: bool,
}

pub const RULES: &[Rule] = &[
    Rule {
        id: "github-pat",
        name: "Token pessoal do GitHub (clássico)",
        provider: "github",
        pattern: r"ghp_[A-Za-z0-9]{36,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token pessoal clássico do GitHub (ghp_). Dá acesso à conta conforme os escopos concedidos.",
        env_var: "GITHUB_TOKEN",
        live_check: true,
        fixable: true,
    },
    Rule {
        id: "github-oauth",
        name: "Token OAuth do GitHub",
        provider: "github",
        pattern: r"gho_[A-Za-z0-9]{36,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token OAuth do GitHub (gho_).",
        env_var: "GITHUB_TOKEN",
        live_check: true,
        fixable: true,
    },
    Rule {
        id: "github-app-token",
        name: "Token de app/instalação do GitHub",
        provider: "github",
        pattern: r"gh[sur]_[A-Za-z0-9]{36,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token de app do GitHub, de instalação ou de refresh (ghs_/ghu_/ghr_).",
        env_var: "GITHUB_TOKEN",
        live_check: true,
        fixable: true,
    },
    Rule {
        id: "github-fine-grained-pat",
        name: "Token pessoal refinado do GitHub",
        provider: "github",
        pattern: r"github_pat_[A-Za-z0-9_]{22,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token pessoal refinado do GitHub (github_pat_).",
        env_var: "GITHUB_TOKEN",
        live_check: true,
        fixable: true,
    },
    Rule {
        id: "aws-access-key",
        name: "Chave de acesso AWS",
        provider: "aws",
        pattern: r"(A3T[A-Z0-9]|AKIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA|ASIA)[A-Z0-9]{16}",
        secret_group: 0,
        severity: Severity::High,
        description: "ID de chave de acesso AWS. Sozinho não autentica, mas combinado à chave secreta dá acesso à conta.",
        env_var: "AWS_ACCESS_KEY_ID",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "aws-secret-key",
        name: "Chave secreta AWS",
        provider: "aws",
        // Ancorada na palavra-chave para não casar com qualquer string de 40 caracteres.
        pattern: r#"(?i)(aws_secret_access_key|aws_secret_key)\s*[:=]\s*["']?([A-Za-z0-9/+=]{40})["']?"#,
        secret_group: 2,
        severity: Severity::High,
        description: "Chave secreta AWS (40 caracteres). Autentica chamadas à AWS.",
        env_var: "AWS_SECRET_ACCESS_KEY",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "stripe-secret-key",
        name: "Chave secreta do Stripe",
        provider: "stripe",
        pattern: r"(?i)(sk|rk)_(live|test)_[0-9a-zA-Z]{24,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Chave secreta (ou restrita) do Stripe. Permite cobrar, reembolsar e ler dados de pagamento.",
        env_var: "STRIPE_SECRET_KEY",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "slack-token",
        name: "Token do Slack",
        provider: "slack",
        pattern: r"xox[baprs]-[0-9a-zA-Z-]{10,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token do Slack (bot, usuário, app ou refresh).",
        env_var: "SLACK_TOKEN",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "slack-webhook",
        name: "Webhook do Slack",
        provider: "slack",
        pattern: r"https://hooks\.slack\.com/services/T[A-Za-z0-9_]{8,}/B[A-Za-z0-9_]{8,}/[A-Za-z0-9_]{24,}",
        secret_group: 0,
        severity: Severity::High,
        description: "URL de webhook do Slack. Permite postar mensagens no workspace.",
        env_var: "SLACK_WEBHOOK_URL",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "jwt",
        name: "Token JWT",
        provider: "jwt",
        pattern: r"eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
        secret_group: 0,
        severity: Severity::High,
        description: "JSON Web Token. Pode carregar sessão ou acesso a uma API.",
        env_var: "JWT_TOKEN",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "private-key",
        name: "Chave privada",
        provider: "generic",
        pattern: r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----",
        secret_group: 0,
        severity: Severity::High,
        description: "Cabeçalho de chave privada (RSA/EC/OpenSSH/PGP). O bloco inteiro é segredo.",
        env_var: "PRIVATE_KEY_PATH",
        live_check: false,
        // Um bloco PEM ocupa várias linhas: a correção automática de uma
        // linha só deixaria o resto da chave no arquivo. Corrigir à mão.
        fixable: false,
    },
    Rule {
        id: "npm-token",
        name: "Token do npm",
        provider: "npm",
        pattern: r"npm_[A-Za-z0-9]{36,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Token de autenticação do npm. Permite publicar pacotes na conta.",
        env_var: "NPM_TOKEN",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "password-in-url",
        name: "Senha em URL",
        provider: "generic",
        pattern: r"(?i)(?:jdbc:)?(?:https?|ftp|postgres(?:ql)?|mysql|mariadb|mongodb(?:\+srv)?|redis|amqp|sqlserver|mssql|cockroachdb|clickhouse)://[^\s:/]+:([^\s/?#]{1,256})@",
        secret_group: 1,
        severity: Severity::High,
        description: "Senha embutida em URL (banco de dados, fila ou serviço), inclusive com @ não codificado na senha. Troque por variável de ambiente.",
        env_var: "DATABASE_PASSWORD",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "openai-api-key",
        name: "Chave de API da OpenAI/Anthropic (sk-)",
        provider: "openai",
        pattern: r"sk-(?:proj-|svcacct-|admin-|ant-api\d+-)?[A-Za-z0-9_-]{20,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Chave de API no formato sk- (OpenAI, incluindo sk-proj-, e Anthropic sk-ant-).",
        env_var: "OPENAI_API_KEY",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "google-api-key",
        name: "Chave de API do Google (AIza)",
        provider: "google",
        pattern: r"AIza[0-9A-Za-z_-]{35,}",
        secret_group: 0,
        severity: Severity::High,
        description: "Chave de API do Google (AIza...).",
        env_var: "GOOGLE_API_KEY",
        live_check: false,
        fixable: true,
    },
    Rule {
        id: "generic-api-key",
        name: "Chave genérica atribuída (api_key/secret/token)",
        provider: "generic",
        // Última regra de propósito: só casa com atribuição explícita de
        // valor longo (20+), com ou sem aspas/backtick — .env sem aspas,
        // `senha=` em pt-BR e valor com símbolos (!@#...) também são
        // segredo. Referência a variável de ambiente e placeholder são
        // filtrados no scanner (is_placeholder_value).
        pattern: r#"(?i)[A-Za-z0-9_-]*(client[_-]?secret|api[_-]?key|apikey|access[_-]?key|auth[_-]?token|secret|passwd|password|senha|token)["']?\s*[:=]\s*["'`]?([^\s"'`,;)\]}]{20,})"#,
        secret_group: 2,
        severity: Severity::Medium,
        description: "Valor longo atribuído a uma variável de nome suspeito (api_key, secret, token...). Verifique se é um segredo real.",
        env_var: "API_KEY",
        live_check: false,
        fixable: true,
    },
];

/// Regex compiladas (uma por regra), na mesma ordem de [`RULES`].
pub static COMPILED_RULES: LazyLock<Vec<(&'static Rule, Regex)>> = LazyLock::new(|| {
    RULES
        .iter()
        .map(|rule| {
            (
                rule,
                Regex::new(rule.pattern)
                    .unwrap_or_else(|e| panic!("regra {} com regex inválida: {e}", rule.id)),
            )
        })
        .collect()
});

/// Busca uma regra pelo id.
pub fn rule_by_id(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(rule_id: &str, text: &str) -> bool {
        let (_, re) = COMPILED_RULES
            .iter()
            .find(|(r, _)| r.id == rule_id)
            .unwrap_or_else(|| panic!("regra desconhecida: {rule_id}"));
        re.is_match(text)
    }

    fn secret_of(rule_id: &str, text: &str) -> Option<String> {
        let (rule, re) = COMPILED_RULES
            .iter()
            .find(|(r, _)| r.id == rule_id)
            .unwrap_or_else(|| panic!("regra desconhecida: {rule_id}"));
        re.captures(text)
            .and_then(|c| c.get(rule.secret_group))
            .map(|m| m.as_str().to_string())
    }

    // Valores abaixo são FALSOS, gerados programaticamente só para teste —
    // nunca foram credenciais reais de ninguém. Nenhum token aparece
    // inteiro no código-fonte (ver `.gitleaks.toml`).
    fn fake_ghp() -> String {
        format!("ghp_{}", "a".repeat(36))
    }
    fn fake_gho() -> String {
        format!("gho_{}", "b".repeat(36))
    }
    fn fake_ghs() -> String {
        format!("ghs_{}", "c".repeat(36))
    }
    fn fake_fine() -> String {
        format!("github_pat_{}", "A".repeat(22))
    }
    fn fake_akia() -> String {
        format!("AKIA{}", "A".repeat(16))
    }
    fn fake_stripe() -> String {
        format!("sk_live_{}", "a".repeat(24))
    }
    fn fake_slack() -> String {
        format!(
            "xoxb-{}-{}-{}",
            "1".repeat(12),
            "2".repeat(13),
            "A".repeat(22)
        )
    }
    fn fake_jwt() -> String {
        format!(
            "eyJ{}.eyJ{}.{}",
            "a".repeat(10),
            "b".repeat(10),
            "c".repeat(10)
        )
    }
    fn fake_npm() -> String {
        format!("npm_{}", "d".repeat(36))
    }
    fn fake_api_key() -> String {
        // Gerado em runtime de propósito: o literal longo equivalente no
        // código-fonte disparava o Semgrep (detected-generic-api-key)
        // mesmo com comentário nosemgrep. Valor claramente fictício.
        "a1b2c3d4".repeat(4)
    }
    fn fake_token() -> String {
        // Idem: 40 caracteres fictícios, gerados em runtime.
        "Zx9q8w7e".repeat(5)
    }
    fn fake_aws_secret() -> String {
        "A".repeat(40)
    }

    #[test]
    fn classic_pat_matches_and_short_does_not() {
        assert!(matches("github-pat", &fake_ghp()));
        assert!(!matches("github-pat", "ghp_curto"));
        assert!(!matches("github-pat", "ghp_"));
    }

    #[test]
    fn github_oauth_matches() {
        assert!(matches("github-oauth", &fake_gho()));
        assert!(!matches("github-oauth", &fake_ghp()));
    }

    #[test]
    fn github_app_token_matches_variants() {
        assert!(matches("github-app-token", &fake_ghs()));
        assert!(matches(
            "github-app-token",
            &format!("ghu_{}", "e".repeat(36))
        ));
        assert!(matches(
            "github-app-token",
            &format!("ghr_{}", "f".repeat(36))
        ));
        assert!(!matches("github-app-token", &fake_ghp()));
    }

    #[test]
    fn fine_grained_pat_matches() {
        assert!(matches("github-fine-grained-pat", &fake_fine()));
        assert!(!matches("github-fine-grained-pat", "github_pat_curto"));
    }

    #[test]
    fn aws_access_key_matches_example_and_rejects_short() {
        assert!(matches("aws-access-key", &fake_akia()));
        assert!(matches(
            "aws-access-key",
            &format!("ASIA{}", "1".repeat(16))
        ));
        assert!(!matches("aws-access-key", "AKIA"));
        assert!(!matches("aws-access-key", "AKIAIOSFODNN7EXAMP"));
    }

    #[test]
    fn aws_secret_key_matches_assignment_only() {
        let line = format!("aws_secret_access_key = \"{}\"", fake_aws_secret());
        assert!(matches("aws-secret-key", &line));
        assert_eq!(
            secret_of("aws-secret-key", &line).as_deref(),
            Some(fake_aws_secret().as_str())
        );
        // String solta de 40 caracteres, sem palavra-chave, não casa.
        assert!(!matches("aws-secret-key", &fake_aws_secret()));
        // Chave curta demais não casa.
        assert!(!matches("aws-secret-key", r#"aws_secret_key = "curta""#));
    }

    #[test]
    fn stripe_secret_key_matches() {
        assert!(matches("stripe-secret-key", &fake_stripe()));
        assert!(matches(
            "stripe-secret-key",
            &format!("rk_live_{}", "a".repeat(24))
        ));
        // Chave publicável não é segredo.
        assert!(!matches(
            "stripe-secret-key",
            &format!("pk_live_{}", "a".repeat(24))
        ));
        assert!(!matches("stripe-secret-key", "sk_live_curta"));
    }

    #[test]
    fn slack_token_matches() {
        assert!(matches("slack-token", &fake_slack()));
        assert!(matches(
            "slack-token",
            &format!(
                "xoxp-{}-{}-{}",
                "1".repeat(12),
                "2".repeat(12),
                "a".repeat(10)
            )
        ));
        assert!(!matches("slack-token", "xoxb-curto"));
    }

    #[test]
    fn slack_webhook_matches() {
        let webhook = format!(
            "https://hooks.slack.com/services/T{}/B{}/{}",
            "0".repeat(8),
            "0".repeat(8),
            "X".repeat(24)
        );
        assert!(matches("slack-webhook", &webhook));
        assert!(!matches(
            "slack-webhook",
            "https://hooks.slack.com/services/T000/B000/XXX"
        ));
    }

    #[test]
    fn jwt_matches_and_rejects_fragments() {
        assert!(matches("jwt", &fake_jwt()));
        assert!(!matches("jwt", "eyJhbGciOiJIUzI1NiJ9"));
        assert!(!matches("jwt", "not.a.jwt"));
    }

    #[test]
    fn private_key_header_matches() {
        assert!(matches("private-key", "-----BEGIN RSA PRIVATE KEY-----"));
        assert!(matches("private-key", "-----BEGIN PRIVATE KEY-----"));
        assert!(matches(
            "private-key",
            "-----BEGIN OPENSSH PRIVATE KEY-----"
        ));
        assert!(!matches("private-key", "-----BEGIN CERTIFICATE-----"));
        assert!(!matches("private-key", "-----BEGIN PUBLIC KEY-----"));
    }

    #[test]
    fn npm_token_matches() {
        assert!(matches("npm-token", &fake_npm()));
        assert!(!matches("npm-token", "npm_curto"));
    }

    #[test]
    fn password_in_url_matches_and_extracts_password() {
        let url_owned = format!(
            concat!("postgres://", "usuario:{}@db.exemplo.com:5432/app"),
            "senha-super-secreta-123"
        );
        let url = url_owned.as_str();
        assert!(matches("password-in-url", url));
        assert_eq!(
            secret_of("password-in-url", url).as_deref(),
            Some("senha-super-secreta-123")
        );
        // URL sem senha não casa.
        assert!(!matches(
            "password-in-url",
            concat!("https://", "usuario@exemplo.com/caminho")
        ));
        assert!(!matches("password-in-url", "https://exemplo.com/caminho"));
    }

    #[test]
    fn generic_api_key_matches_long_assignment_only() {
        // Fixtures FALSAS de propósito: testam o detector de segredos.
        // Não são segredos reais (também estão na allowlist do .gitleaks.toml).
        // Os valores vêm dos helpers fake_* (gerados em runtime): literais
        // longos parecidos com chave no código-fonte disparavam o Semgrep
        // (detected-generic-api-key) mesmo com comentário nosemgrep.
        assert!(matches(
            "generic-api-key",
            &format!("api_key = \"{}\"", fake_api_key())
        ));
        assert!(matches(
            "generic-api-key",
            &format!("TOKEN=\"{}\"", fake_token())
        ));
        // Valor curto não casa (evita falso positivo com placeholder).
        assert!(!matches("generic-api-key", r#"api_key = "test-key-123""#));
        assert!(!matches("generic-api-key", r#"api_key = "sua-chave-aqui""#));
        // Sem aspas também casa (.env, YAML): auditoria 12/12.
        assert!(matches(
            "generic-api-key",
            &format!("api_key = {}", fake_api_key())
        ));
    }

    #[test]
    fn clean_placeholders_do_not_match_any_rule() {
        let clean_lines = [
            "api_key = \"sua-chave-aqui\"",
            "password = \"troque-esta-senha\"",
            "token = os.environ.get(\"GITHUB_TOKEN\")",
            "const key = process.env.STRIPE_SECRET_KEY;",
            "# TODO(manoel, 2026-12-17): colocar a chave aqui depois",
            "AKIA",
            "ghp_",
            "sk_live_",
            "-----BEGIN PUBLIC KEY-----",
        ];
        for line in clean_lines {
            for (rule, re) in COMPILED_RULES.iter() {
                assert!(
                    !re.is_match(line),
                    "falso positivo: regra {} casou com linha de {} caracteres",
                    rule.id,
                    line.chars().count()
                );
            }
        }
    }

    #[test]
    fn every_rule_has_env_var_and_description() {
        for rule in RULES {
            assert!(!rule.env_var.is_empty(), "regra {} sem env_var", rule.id);
            assert!(
                !rule.description.is_empty(),
                "regra {} sem descrição",
                rule.id
            );
        }
    }

    #[test]
    fn only_github_rules_have_live_check() {
        for rule in RULES {
            if rule.live_check {
                assert_eq!(rule.provider, "github", "regra {}", rule.id);
            }
        }
        assert!(
            RULES.iter().any(|r| r.live_check),
            "pelo menos uma regra precisa de live check (GitHub)"
        );
    }

    // --- Auditoria 12/12 (frente 3, grupo B): regressões ---

    #[test]
    fn long_tokens_match_in_full_not_truncated() {
        // Match truncado deixava o sufixo do segredo após a correção.
        let ghp = format!("ghp_{}", "a".repeat(40));
        assert_eq!(secret_of("github-pat", &ghp).as_deref(), Some(ghp.as_str()));
        let fine = format!("github_pat_{}", "A".repeat(300));
        assert_eq!(
            secret_of("github-fine-grained-pat", &fine).as_deref(),
            Some(fine.as_str())
        );
        let slack = format!("xoxb-{}", "A".repeat(60));
        assert_eq!(
            secret_of("slack-token", &slack).as_deref(),
            Some(slack.as_str())
        );
        let npm = format!("npm_{}", "a".repeat(40));
        assert_eq!(secret_of("npm-token", &npm).as_deref(), Some(npm.as_str()));
    }

    #[test]
    fn generic_matches_unquoted_backtick_portuguese_and_symbols() {
        let valor = "a1b2c3d4".repeat(4);
        assert!(matches("generic-api-key", &format!("API_KEY={valor}")));
        assert!(matches(
            "generic-api-key",
            &format!("const api_key=`{valor}`;")
        ));
        assert!(matches(
            "generic-api-key",
            &format!("senha=\"{}\"", "abcdefghijklmnopqrstuvwx")
        ));
        let com_simbolos = format!("Ab1!@#{}", "x9".repeat(10));
        assert_eq!(
            secret_of("generic-api-key", &format!("api_key=\"{com_simbolos}\"")).as_deref(),
            Some(com_simbolos.as_str())
        );
        assert!(matches(
            "generic-api-key",
            &format!("client_secret=\"{valor}\"")
        ));
    }

    #[test]
    fn private_key_encrypted_and_dsa_match() {
        assert!(matches(
            "private-key",
            "-----BEGIN ENCRYPTED PRIVATE KEY-----"
        ));
        assert!(matches("private-key", "-----BEGIN DSA PRIVATE KEY-----"));
    }

    #[test]
    fn password_in_url_unencoded_at_and_sqlserver() {
        let url_owned = format!(
            concat!("postgres://", "user:{}@db.exemplo.com/app"),
            "p@ssw0rd"
        );
        let url = url_owned.as_str();
        assert_eq!(
            secret_of("password-in-url", url).as_deref(),
            Some("p@ssw0rd")
        );
        assert!(matches(
            "password-in-url",
            &format!(
                concat!("sqlserver://", "user:{}@db.exemplo.com"),
                "senha123"
            )
        ));
    }

    #[test]
    fn openai_and_google_keys_match() {
        assert!(matches(
            "openai-api-key",
            &format!("key=\"sk-{}\"", "a".repeat(48))
        ));
        assert!(matches(
            "openai-api-key",
            &format!("key=\"sk-proj-{}\"", "a".repeat(40))
        ));
        assert!(matches(
            "google-api-key",
            &format!("key=\"AIza{}\"", "a".repeat(35))
        ));
        // Stripe (sk_live_) não é OpenAI (sk-).
        assert!(!matches("openai-api-key", &fake_stripe()));
    }
}
