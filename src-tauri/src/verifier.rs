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
use std::sync::Mutex;
use std::time::{Duration, Instant};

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

/// Limitação adaptativa no cliente (ESP-10, A183): a verificação de
/// chave viva é cliente da API do GitHub, que tem cota e responde
/// 403/429 sob excesso. Janela de 10 minutos, fator 2: contando
/// tentados e aceitos, o cliente recusa localmente a fração
/// excedente sem chegar à rede. Recusa local devolve Unknown, o
/// mesmo veredito honesto de "não dá para afirmar agora".
pub struct FreioVerificacao {
    inicio: Instant,
    tentados: u32,
    aceitos: u32,
}

pub const JANELA_FREIO: Duration = Duration::from_secs(600);
pub const FATOR_FREIO: u32 = 2;

impl FreioVerificacao {
    pub fn novo(agora: Instant) -> Self {
        Self {
            inicio: agora,
            tentados: 0,
            aceitos: 0,
        }
    }

    fn rolar(&mut self, agora: Instant) {
        if agora.duration_since(self.inicio) >= JANELA_FREIO {
            self.inicio = agora;
            self.tentados = 0;
            self.aceitos = 0;
        }
    }

    pub fn probabilidade_recusa(&mut self, agora: Instant) -> f64 {
        self.rolar(agora);
        let excedente = self.tentados as i64 - (FATOR_FREIO * self.aceitos) as i64;
        if excedente <= 0 {
            0.0
        } else {
            (excedente as f64 / (self.tentados + 1) as f64).min(1.0)
        }
    }

    /// true: pode chamar a API. false: recusado aqui, sem rede.
    pub fn pode_chamar(&mut self, agora: Instant, sorteio: f64) -> bool {
        if sorteio < self.probabilidade_recusa(agora) {
            return false;
        }
        self.tentados += 1;
        true
    }

    pub fn registrar_aceito(&mut self, agora: Instant) {
        self.rolar(agora);
        self.aceitos += 1;
    }
}

static FREIO: Mutex<Option<FreioVerificacao>> = Mutex::new(None);

fn freio_permite() -> bool {
    let agora = Instant::now();
    // Sorteio barato a partir do relógio monotônico, sem dependência.
    let sorteio = (agora.elapsed().subsec_nanos() % 1000) as f64 / 1000.0;
    match FREIO.lock() {
        Ok(mut guarda) => {
            let freio = guarda.get_or_insert_with(|| FreioVerificacao::novo(agora));
            freio.pode_chamar(agora, sorteio)
        }
        Err(_) => true,
    }
}

fn freio_aceitou() {
    if let Ok(mut guarda) = FREIO.lock() {
        if let Some(freio) = guarda.as_mut() {
            freio.registrar_aceito(Instant::now());
        }
    }
}

/// Verifica um token do GitHub com `GET https://api.github.com/user`.
///
/// Retorna [`LiveStatus::Unknown`] em erro de rede/timeout — nunca expõe
/// detalhe da falha que possa vazar o token em log.
pub fn verify_github_token(token: &str) -> LiveStatus {
    // ESP-10 (A183): sob recusa repetida da API, recusa local sem rede.
    if !freio_permite() {
        return LiveStatus::Unknown;
    }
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
        Ok(resp) => {
            let codigo = resp.status().as_u16();
            // Aceito: a API respondeu sem cota nem sobrecarga.
            if codigo != 403 && codigo != 429 && codigo < 500 {
                freio_aceitou();
            }
            classify_status(codigo)
        }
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

    #[test]
    fn freio_recusa_local_sob_recusa_total_e_libera_na_janela() {
        let t0 = Instant::now();
        let mut freio = FreioVerificacao::novo(t0);
        for i in 0..20 {
            freio.pode_chamar(t0 + Duration::from_secs(i), 0.999);
        }
        assert!(freio.probabilidade_recusa(t0 + Duration::from_secs(21)) > 0.9);
        assert!(!freio.pode_chamar(t0 + Duration::from_secs(22), 0.0));
        assert!(freio.pode_chamar(t0 + JANELA_FREIO + Duration::from_secs(1), 0.0));
    }

    #[test]
    fn freio_nao_recusa_quando_a_api_aceita() {
        let t0 = Instant::now();
        let mut freio = FreioVerificacao::novo(t0);
        for i in 0..6 {
            assert!(freio.pode_chamar(t0 + Duration::from_secs(i), 0.0));
            freio.registrar_aceito(t0 + Duration::from_secs(i));
        }
        assert_eq!(freio.probabilidade_recusa(t0 + Duration::from_secs(7)), 0.0);
    }
}
