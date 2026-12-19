//! Testes adversários do scanner (A21, baseline v2.3, 2026-12-07).
//!
//! Vetores hostis contra `scan_line`, `mask_secret` e `classify_status`.
//! Os segredos aqui são FALSOS, gerados no teste — nunca tokens reais.
//! Executa com: `cargo test --manifest-path src-tauri/Cargo.toml`

use guarda_segredos::masking::{mask_secret, masked_hides_secret, safe_log_context};
use guarda_segredos::scanner::{scan_line, LiveStatus};
use guarda_segredos::verifier::classify_status;
use std::path::Path;

fn fake_ghp() -> String {
    format!("ghp_{}", "a".repeat(36))
}

fn findings_for(line: &str) -> Vec<guarda_segredos::scanner::Finding> {
    scan_line(Path::new("teste.js"), 1, line, None)
}

#[test]
fn github_pat_detectado_em_varios_formatos() {
    // Atribuição simples, const, export, com aspas simples e duplas.
    for line in [
        format!("const token = \"{}\"", fake_ghp()),
        format!("export const TOKEN = '{}'", fake_ghp()),
        format!("api_key = \"{}\"", fake_ghp()),
        format!("Authorization: Bearer {}", fake_ghp()),
    ] {
        assert!(
            !findings_for(&line).is_empty(),
            "não detectou segredo em linha com {} caracteres",
            line.chars().count()
        );
    }
}

#[test]
fn segredo_com_espacos_e_tabs_ao_redor_ainda_e_detectado() {
    let line = format!("   token   =   \"{}\"   ", fake_ghp());
    assert!(!findings_for(&line).is_empty());
}

#[test]
fn dois_segregos_na_mesma_linha_geram_dois_achados() {
    let line = format!("const a = \"{}\"; const b = \"{}\"", fake_ghp(), fake_ghp());
    assert_eq!(findings_for(&line).len(), 2);
}

#[test]
fn placeholders_nao_geram_falso_positivo() {
    for line in [
        "api_key = \"sua-chave-aqui\"",
        "api_key = \"test-key-123\"",
        "token = \"SEU_TOKEN_AQUI\"",
        "password = \"troque-esta-senha\"",
        "const token = process.env.GITHUB_TOKEN;",
    ] {
        assert!(
            findings_for(line).is_empty(),
            "falso positivo em linha com {} caracteres",
            line.chars().count()
        );
    }
}

#[test]
fn segredo_curto_demais_nao_casa() {
    // ghp_ com menos de 36 caracteres não é um PAT válido.
    assert!(findings_for("token = \"ghp_abc123\"").is_empty());
}

#[test]
fn linha_vazia_e_linha_sem_segredo_nao_geram_achado() {
    assert!(findings_for("").is_empty());
    assert!(findings_for("const x = 42; // nada aqui").is_empty());
}

#[test]
fn segredo_quebrado_em_duas_linhas_nao_e_detectado_por_scan_line() {
    // Limitação documentada: o scanner é por linha. Um segredo dividido
    // em duas linhas (ex.: concatenação) escapa do scan_line — o achado
    // depende do contexto da linha inteira. Registrado no TESTE-ADVERSARIO.
    let part1 = format!("const a = \"ghp_{}\"", "a".repeat(20));
    let part2 = format!("const b = \"{}\"", "a".repeat(16));
    assert!(findings_for(&part1).is_empty());
    assert!(findings_for(&part2).is_empty());
}

#[test]
fn linha_muito_longa_com_segredo_no_fim_e_detectada() {
    let line = format!("{} token = \"{}\"", "x".repeat(5000), fake_ghp());
    assert!(!findings_for(&line).is_empty());
}

#[test]
fn mascaramento_nunca_devolve_o_segredo_inteiro() {
    for (case, secret) in [
        fake_ghp(),
        format!("AKIA{}", "A".repeat(16)),
        format!("sk_live_{}", "a".repeat(24)),
        "x".repeat(100),
    ]
    .iter()
    .enumerate()
    {
        let masked = mask_secret(secret);
        let context = safe_log_context(case, secret.chars().count(), masked.chars().count());
        assert!(masked_hides_secret(secret, &masked), "vazou ({context})");
        assert!(!masked.contains(secret.as_str()));
    }
}

#[test]
fn mascaramento_de_segredo_com_unicode_nao_vaza() {
    // Emoji no meio do segredo: a contagem é por caractere, não por byte.
    let secret = format!("tok_{}😀{}", "a".repeat(20), "b".repeat(20));
    let masked = mask_secret(&secret);
    assert!(masked_hides_secret(&secret, &masked));
    assert!(!masked.contains(&secret));
}

#[test]
fn mascaramento_de_segredo_vazio_e_de_um_caractere() {
    assert_eq!(mask_secret(""), "••••");
    assert_eq!(mask_secret("x"), "••••");
    assert!(masked_hides_secret("", &mask_secret("")));
}

#[test]
fn classificacao_de_status_http() {
    assert_eq!(classify_status(200), LiveStatus::Alive);
    assert_eq!(classify_status(204), LiveStatus::Alive);
    assert_eq!(classify_status(401), LiveStatus::Dead);
    // 403 também é rate limit no GitHub — não afirma morte (auditoria
    // 15/12/2026, mesma regra do teste unitário em verifier.rs).
    assert_eq!(classify_status(403), LiveStatus::Unknown);
    // 429 (rate limit) e 5xx não afirmam nada — nunca classificam como
    // morta uma chave que pode estar viva (evita apagar segredo válido).
    assert_eq!(classify_status(429), LiveStatus::Unknown);
    assert_eq!(classify_status(500), LiveStatus::Unknown);
    assert_eq!(classify_status(404), LiveStatus::Unknown);
}

#[test]
fn achado_mascarado_nao_contem_o_segredo() {
    let line = format!("token = \"{}\"", fake_ghp());
    for f in findings_for(&line) {
        assert!(!f.masked.contains(&fake_ghp()));
        assert!(masked_hides_secret(&fake_ghp(), &f.masked));
    }
}
