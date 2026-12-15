//! Verificação de chave viva (só GitHub na v1).
//!
//! Regras de segurança (testadas, não só documentadas):
//! * só acontece com consentimento explícito do usuário (o botão
//!   "Verificar" no front chama este módulo; nada verifica sozinho);
//! * só contra `https://api.github.com` via HTTPS — nenhum outro host;
//! * timeout de 5 segundos;
//! * a chave nunca é persistida nem registrada em log — ela viaja só em
//!   memória, no cabeçalho `Authorization` desta chamada.

use crate::scanner::LiveStatus;
use std::time::Duration;

/// URL da única verificação ao vivo da v1. Qualquer outro provedor retorna
/// [`LiveStatus::Manual`] — "verificar manualmente".
pub const GITHUB_USER_URL: &str = "https://api.github.com/user";

/// Timeout da verificação (5 s, conforme o plano).
pub const VERIFY_TIMEOUT: Duration = Duration::from_secs(5);

/// Classifica o status HTTP da verificação do GitHub.
///
/// * 2xx = a chave funciona (viva);
/// * 401 = o GitHub rejeitou a chave (morta/revogada);
/// * 403 = não dá para afirmar (rate limit também é 403 — auditoria
///   15/12/2026: chave viva limitada não pode ser reportada como morta);
/// * qualquer outra coisa = não dá para afirmar (rede, rate limit, 5xx).
pub fn classify_status(code: u16) -> LiveStatus {
    match code {
        200..=299 => LiveStatus::Alive,
        401 => LiveStatus::Dead,
        _ => LiveStatus::Unknown,
    }
}

/// Verifica um token do GitHub com `GET https://api.github.com/user`.
///
/// Retorna [`LiveStatus::Unknown`] em erro de rede/timeout — nunca expõe
/// detalhe da falha que possa vazar o token em log.
pub fn verify_github_token(token: &str) -> LiveStatus {
    let client = match reqwest::blocking::Client::builder()
        .timeout(VERIFY_TIMEOUT)
        // Redirect nunca seguido: o Authorization não vaza para outro host.
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("guarda-segredos/1.0")
        .build()
    {
        Ok(client) => client,
        Err(_) => return LiveStatus::Unknown,
    };
    match client.get(GITHUB_USER_URL).bearer_auth(token).send() {
        Ok(resp) => classify_status(resp.status().as_u16()),
        Err(_) => LiveStatus::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::LiveStatus;

    #[test]
    fn classify_200_is_alive() {
        assert_eq!(classify_status(200), LiveStatus::Alive);
    }

    #[test]
    fn classify_401_is_dead_and_403_is_unknown() {
        assert_eq!(classify_status(401), LiveStatus::Dead);
        // 403 também é rate limit: não afirmar morte (15/12/2026).
        assert_eq!(classify_status(403), LiveStatus::Unknown);
    }

    #[test]
    fn classify_other_codes_are_unknown() {
        for code in [400, 404, 429, 500, 502, 503] {
            assert_eq!(
                classify_status(code),
                LiveStatus::Unknown,
                "código {code} deveria ser Unknown"
            );
        }
    }

    #[test]
    fn verify_url_is_github_api_only() {
        assert!(GITHUB_USER_URL.starts_with("https://api.github.com/"));
        assert_eq!(VERIFY_TIMEOUT, Duration::from_secs(5));
    }

    /// Teste ao vivo, ignorado por padrão: exige rede e um token qualquer
    /// (válido ou não) em `GUARDA_TEST_GITHUB_TOKEN`. Um token falso deve
    /// voltar como Dead (401). Rode à mão:
    /// `GUARDA_TEST_GITHUB_TOKEN=ghp_falso cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_check_with_fake_token_is_dead() {
        let token = std::env::var("GUARDA_TEST_GITHUB_TOKEN")
            .expect("defina GUARDA_TEST_GITHUB_TOKEN para o teste ao vivo");
        assert_eq!(verify_github_token(&token), LiveStatus::Dead);
    }
}
