//! Alvo de fuzzing do scanner (A46): alimenta `scan_line` com linhas
//! arbitrárias — conteúdo de arquivo e de histórico Git, ou seja, entrada
//! não confiável — e verifica que o scanner nunca entra em pânico e que a
//! saída mascarada nunca contém o segredo inteiro (regra de ouro do repo).
//!
//! Nenhum segredo (nem falso) vive neste arquivo nem no corpus: os testes
//! do repo geram os falsos em tempo de execução (ver `.gitleaks.toml`) e o
//! corpus usa só texto comum e prefixos parciais.

#![no_main]

use guarda_segredos::masking::{mask_secret, masked_hides_secret};
use guarda_segredos::scanner::scan_line;
use libfuzzer_sys::fuzz_target;
use std::path::Path;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let path = Path::new("fuzz.txt");
    for (i, line) in text.lines().enumerate() {
        let findings = scan_line(path, i + 1, line, None);
        for finding in &findings {
            // A saída mascarada nunca contém o segredo inteiro.
            assert!(masked_hides_secret(&finding.secret, &finding.masked));
            let _ = mask_secret(&finding.secret);
        }
    }
    // A entrada inteira como uma linha só (linha longa).
    let findings = scan_line(path, 1, &text, None);
    for finding in &findings {
        assert!(masked_hides_secret(&finding.secret, &finding.masked));
    }
});
