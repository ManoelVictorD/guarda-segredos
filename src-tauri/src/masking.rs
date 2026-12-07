//! Mascaramento de segredos.
//!
//! Regra de ouro do guarda-segredos: o segredo NUNCA aparece inteiro em
//! interface, log ou relatório exportado — só prefixo e sufixo. Esta função
//! é o único lugar que decide o que é exibido, e os testes abaixo garantem
//! que o valor completo nunca vaza pela saída mascarada.

/// Mascara um segredo: mostra os 4 primeiros e os 4 últimos caracteres e
/// esconde o meio com `•`. Segredos com 8 caracteres ou menos são
/// mascarados por inteiro.
pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "•".repeat(chars.len().max(4));
    }
    let first: String = chars[..4].iter().collect();
    let last: String = chars[chars.len() - 4..].iter().collect();
    format!("{first}{}…{last}", "•".repeat(chars.len() - 8))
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
    fn nine_char_secret_shows_first_and_last_four() {
        let masked = mask_secret("123456789");
        assert_eq!(masked, "1234•…6789");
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
            "postgres://usuario:senha-super-secreta-123@db.exemplo.com".to_string(),
            format!(
                "eyJ{}.eyJ{}.{}",
                "a".repeat(10),
                "b".repeat(10),
                "c".repeat(10)
            ),
        ];
        for secret in secrets {
            let masked = mask_secret(&secret);
            assert!(
                masked_hides_secret(&secret, &masked),
                "o segredo {secret} vazou no mascaramento: {masked}"
            );
            assert!(
                masked.chars().count() < secret.chars().count() + 8,
                "mascaramento longo demais: {masked}"
            );
        }
    }

    #[test]
    fn unicode_secret_is_masked_by_chars_not_bytes() {
        let secret = "senha🔑secreta🔑123456";
        let masked = mask_secret(secret);
        assert!(!masked.contains(secret));
        assert!(masked.starts_with("senh"));
    }
}
