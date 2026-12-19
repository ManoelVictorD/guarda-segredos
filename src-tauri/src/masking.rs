//! Mascaramento de segredos.
//!
//! Regra de ouro do guarda-segredos: o segredo NUNCA aparece inteiro em
//! interface, log ou relatório exportado — só prefixo e sufixo. Esta função
//! é o único lugar que decide o que é exibido, e os testes abaixo garantem
//! que o valor completo nunca vaza pela saída mascarada.

/// Mascara um segredo: só segredo LONGO (17+ caracteres) mostra os 4
/// primeiros e os 4 últimos caracteres, com miolo fixo (não revela nem
/// o comprimento exato). Segredo de 16 ou menos é mascarado por
/// inteiro — mostrar 4+4 de um segredo de 9 revelava 8 de 9
/// caracteres (auditoria 12/12).
pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "•".repeat(chars.len().max(4));
    }
    if chars.len() <= 16 {
        return "•".repeat(8);
    }
    let first: String = chars[..4].iter().collect();
    let last: String = chars[chars.len() - 4..].iter().collect();
    format!("{first}•••…{last}")
}

/// Contexto seguro para log e mensagem de falha: só índice do caso e
/// comprimentos. O valor do segredo e o valor mascarado nunca entram,
/// porque mensagem de falha também é log (alertas CodeQL 6, 7 e 8 de
/// rust/cleartext-logging, auditoria de 19/12/2026).
pub fn safe_log_context(case: usize, secret_len: usize, masked_len: usize) -> String {
    format!(
        "caso {case}, segredo com {secret_len} caracteres, mascarado com {masked_len} caracteres"
    )
}

/// Verifica que a saída mascarada não contém o segredo inteiro. Usado nos
/// testes e como guarda antes de serializar qualquer achado.
pub fn masked_hides_secret(secret: &str, masked: &str) -> bool {
    // Segredo vazio não tem o que vazar. (Sem este caso, o `contains("")`
    // do Rust devolveria `true` e a guarda falharia para o segredo vazio —
    // achado do teste adversário, A21, 2026-12-07.)
    if secret.is_empty() {
        return true;
    }
    !masked.contains(secret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_secret_shows_only_prefix_and_suffix() {
        let secret = format!("ghp_{}", "a".repeat(36));
        let masked = mask_secret(&secret);
        assert!(masked.starts_with("ghp_"));
        assert!(masked.ends_with("aaaa"));
        assert!(!masked.contains(&secret[4..secret.len() - 4]));
        assert!(masked_hides_secret(&secret, &masked));
    }

    #[test]
    fn short_secret_is_fully_masked() {
        let secret = "abc123";
        let masked = mask_secret(secret);
        assert!(!masked.contains(secret));
        assert_eq!(masked, "••••••");
    }

    #[test]
    fn eight_char_secret_is_fully_masked() {
        let masked = mask_secret("12345678");
        assert_eq!(masked, "••••••••");
        assert!(!masked.contains("12345678"));
    }

    #[test]
    fn nine_char_secret_is_fully_masked() {
        // 4+4 de 9 caracteres revelava quase tudo (auditoria 12/12).
        let masked = mask_secret("123456789");
        assert_eq!(masked, "••••••••");
        assert!(!masked.contains("1234"));
        assert!(!masked.contains("6789"));
    }

    #[test]
    fn sixteen_char_secret_is_fully_masked_and_seventeen_shows_edges() {
        assert_eq!(mask_secret("1234567890123456"), "••••••••");
        let masked = mask_secret("12345678901234567");
        assert!(masked.starts_with("1234"));
        assert!(masked.ends_with("4567"));
        // Miolo fixo: o comprimento exato não vaza.
        assert_eq!(masked.chars().count(), 12);
    }

    #[test]
    fn masked_never_contains_the_full_secret() {
        // Segredos falsos gerados programaticamente (nunca inteiros no código).
        let secrets = [
            format!("AKIA{}", "A".repeat(16)),
            format!("sk_live_{}", "a".repeat(24)),
            format!(
                "xoxb-{}-{}-{}",
                "1".repeat(12),
                "2".repeat(13),
                "A".repeat(22)
            ),
            format!(
                concat!("postgres://", "usuario:{}@db.exemplo.com"),
                "senha-super-secreta-123"
            ),
            format!(
                "eyJ{}.eyJ{}.{}",
                "a".repeat(10),
                "b".repeat(10),
                "c".repeat(10)
            ),
        ];
        for (case, secret) in secrets.iter().enumerate() {
            let masked = mask_secret(secret);
            let context = safe_log_context(case, secret.chars().count(), masked.chars().count());
            assert!(
                masked_hides_secret(secret, &masked),
                "o segredo vazou no mascaramento ({context})"
            );
            assert!(
                masked.chars().count() < secret.chars().count() + 8,
                "mascaramento longo demais ({context})"
            );
        }
    }

    #[test]
    fn regressao_contexto_de_log_nunca_contem_segredo_nem_mascarado() {
        // Regressão dos alertas CodeQL 6, 7 e 8 (rust/cleartext-logging):
        // a mensagem de falha interpolava o segredo e o mascarado.
        let secret = format!("ghp_{}", "z".repeat(36));
        let masked = mask_secret(&secret);
        let context = safe_log_context(3, secret.chars().count(), masked.chars().count());
        assert!(!context.contains(&secret));
        assert!(!context.contains(&masked));
        assert!(context.contains("caso 3"));
        assert!(context.contains("40 caracteres"));
    }

    #[test]
    fn unicode_secret_is_masked_by_chars_not_bytes() {
        let secret = "senha🔑secreta🔑123456";
        let masked = mask_secret(secret);
        assert!(!masked.contains(secret));
        assert!(masked.starts_with("senh"));
    }
}
