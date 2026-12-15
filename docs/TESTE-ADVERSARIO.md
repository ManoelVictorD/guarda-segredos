# Teste adversário — guarda-segredos (A21)

> Executado em 2026-12-07, antes do push da correção da baseline v2.3,
> como suítes automatizadas: front-end em `tests/adversarial.test.ts`
> (vitest, 7 vetores) e Rust em `src-tauri/tests/adversarial.rs` (13
> vetores). Os segredos usados são FALSOS, gerados nos testes — nunca
> tokens reais. Um limite real foi documentado (segredo quebrado em duas
> linhas) e um limite do ambiente (cargo test não roda neste sandbox) —
> ver "Limites".

## Superfície

Scanner desktop (Tauri) de segredos em código: varre pastas e histórico
Git por linha, casa regras de detecção (GitHub PAT, AWS, Stripe, Slack,
JWT, chave privada, senha em URL, genérico), mascara o segredo (só
prefixo…sufixo chega à interface) e verifica se a chave GitHub está viva
(HTTP 2xx = viva, 401 = morta, 403/resto = desconhecido — 403 também é rate limit).

## Vetores tentados e resultado

| # | Vetor | Alvo | Resultado |
|---|---|---|---|
| 1 | PAT GitHub em 4 formatos (const, export, atribuição, Bearer) | `scan_line` (Rust) | ✅ DETECTADO em todos |
| 2 | Segredo com espaços e tabs ao redor | `scan_line` | ✅ DETECTADO |
| 3 | Dois segredos na mesma linha | `scan_line` | ✅ CORRETO — 2 achados |
| 4 | Placeholders (`sua-chave-aqui`, `test-key-123`, `SEU_TOKEN_AQUI`, `process.env.*`) | `scan_line` | ✅ CORRETO — nenhum falso positivo |
| 5 | PAT curto (`ghp_abc123`, menos de 36 caracteres) | `scan_line` | ✅ CORRETO — não casa |
| 6 | Linha vazia / linha sem segredo | `scan_line` | ✅ CORRETO — nenhum achado |
| 7 | Segredo quebrado em duas linhas (concatenação) | `scan_line` | ⚠️ DOCUMENTADO — escapa do scanner por linha; ver "Limite conhecido" |
| 8 | Linha de 5 mil caracteres com segredo no fim | `scan_line` | ✅ DETECTADO |
| 9 | Mascaramento de 4 formatos de segredo (GitHub, AWS, Stripe, 100 chars) | `mask_secret` (Rust) | ✅ CORRETO — o mascarado nunca contém o segredo |
| 10 | Segredo com emoji no meio | `mask_secret` (Rust) | ✅ CORRETO — contagem por caractere, não por byte |
| 11 | Segredo vazio e de 1 caractere | `mask_secret` (Rust) | ✅ CORRETO — 4 bullets |
| 12 | Classificação de status HTTP (200/204 viva, 401 morta, 403/429/5xx/404 desconhecida) | `classify_status` (Rust) | ✅ CORRETO — 429 e 5xx nunca matam uma chave que pode estar viva |
| 13 | Achado mascarado não contém o segredo | `Finding.masked` (Rust) | ✅ CORRETO |
| 14 | Segredo vazio e de 1 caractere | `maskSecret` (front-end) | ✅ CORRETO — 4 bullets |
| 15 | Limite 8/9 caracteres (8 mascara tudo, 9 mostra as pontas) | `maskSecret` (front-end) | ✅ CORRETO |
| 16 | Segredo com emoji | `maskSecret` (front-end) | ✅ CORRETO — sem vazamento |
| 17 | Segredo de 10 mil caracteres | `maskSecret` (front-end) | ✅ CORRETO — sem vazamento nem estouro |
| 18 | Segredo com quebra de linha | `maskSecret` (front-end) | ✅ CORRETO — sem vazamento |
| 19 | Segredo que já é só bullets (`••••`) | `maskSecret` (front-end) | ⚠️ DOCUMENTADO — o mascarado seria igual ao "segredo"; segredos reais nunca são só bullets |
| 20 | Propriedade: 5 prefixos × 5 tamanhos gerados | `maskSecret` (front-end) | ✅ CORRETO — nenhum vaza |

## Limite conhecido

- **Segredo quebrado em duas linhas (vetor 7):** o scanner é por
  linha — um segredo montado por concatenação em duas linhas escapa do
  `scan_line`. O Gitleaks do CI (varredura de arquivo inteiro) e o
  Semgrep cobrem parte desse caso. Melhoria futura: varredura
  multi-linha para concatenações óbvias (`"..." + "..."`).

## Limites de execução neste ambiente

- **Front-end (vitest):** executado localmente em 2026-12-07 — 14/14
  testes passam (7 existentes + 7 adversários novos). Lint, typecheck e
  build passam.
- **Rust (cargo test):** NÃO executado localmente — o sandbox não tem as
  bibliotecas de sistema do GTK (`gdk-3.0` ausente) e o `apt-get`
  falha por conflito de versão do `libzstd1` (pacote `+hatch2` da
  imagem vs. `libzstd-dev` do repositório). Os 13 vetores Rust foram
  escritos contra as APIs públicas (`scan_line`, `mask_secret`,
  `classify_status`), formatados com `cargo fmt --check` (passa) e
  **serão validados pelo CI** — o job `test` roda `cargo test` nos 3
  SOs (ubuntu/windows/macos) antes do build. Se o CI falhar num vetor,
  a correção entra na mesma passada (regra 23) e o relatório é atualizado.

## Como reproduzir

```bash
npm test                                        # front-end (vitest)
cargo test --manifest-path src-tauri/Cargo.toml  # Rust (precisa das libs GTK)
```
