# Runbook: guarda-segredos

## Serviço
Aplicativo desktop Tauri (Rust em `src-tauri/`, React/TypeScript em `src/`) que
escaneia pastas e histórico Git por segredos antes do push, mascara achados e
corrige literal para variável de ambiente com backup `.bak`. Não há servidor
nem Pages: a superfície operada é a release no GitHub e o binário instalado.
A única rede em runtime é a verificação opt-in de chave GitHub viva contra
`api.github.com` (timeout de 5 s), disparada só por clique do usuário.

## Subida
1. Na raiz de `guarda-segredos`: `npm ci && npm test && npm run typecheck && npm run lint`
2. `cargo test --manifest-path src-tauri/Cargo.toml`
3. `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
4. `npm run tauri build` gera o instalador da plataforma; a publicação sai
   pelo workflow `release.yml` a partir da tag. Nunca subir instalador fora
   da Release oficial, pois os instaladores não têm assinatura digital.

## Verificação de saúde
- CI (`ci.yml`) verde nos três sistemas e `secret-scan.yml` sem achado novo.
- Abrir o app, escanear uma pasta de fixture com segredo falso conhecido e
  confirmar achado mascarado no formato prefixo e sufixo, nunca o valor inteiro.
- Limiar do SLO (`docs/SLO.md`) para app desktop de varredura: orçamento de erro mensal de 1% das
  verificações; falha só fecha com recuperação verificada, nunca por silêncio.

## Sintomas e diagnóstico
- Segredo aparece inteiro na tela, log ou relatório JSON: tratar como
  incidente de segurança. Reproduzir com fixture falsa, rodar
  `cargo test --manifest-path src-tauri/Cargo.toml masking` e `npm test`;
  inspecionar `src-tauri/src/masking.rs`, `src-tauri/src/scanner.rs` e
  `src/lib/masking.ts`. Não colar o segredo real em issue, log ou print.
- Escaneamento não encontra segredo plantado: conferir padrão em
  `.gitleaks.toml`, respeito ao `.gitignore` da pasta alvo e limite de 500
  commits do histórico; rodar a suíte Rust do scanner.
- Correção em 1 clique corrompe arquivo: verificar backup `.bak` ao lado do
  arquivo, entrada criada no `.env.example` e sugestão de `.env` no
  `.gitignore`; comparar com `git diff` na pasta do usuário.
- Hook de pre-commit bloqueia commit limpo: rodar o hook manualmente na
  pasta, conferir a lista de ignorados com justificativa registrada.
- Verificação de chave viva falha: 200 é viva, 401 é morta; erro de rede ou
  timeout de 5 s não prova nada sobre a chave, repetir com conexão estável.

## Mitigação
- Vazamento confirmado: orientar revogar e girar a chave no provedor antes
  de qualquer outra ação; corrigir mascaramento com teste de regressão.
- Release defeituosa: retirar o artefato da Release e apontar para a
  anterior; o dado local do usuário não é tocado pela recuperação.

## Rollback
Seguir `docs/ROLLBACK.md`: identificar a última tag boa em GitHub Releases,
restaurar o instalador dela, verificar abertura do app, console limpo e
suíte verde no commit restaurado, registrar causa no `CHANGELOG.md`.

## Escalação e contato
Mantenedor: Manoel Victor Duarte. Segurança: relato privado pelo GitHub
Security Advisories ou victorduarterabelo@gmail.com com assunto
`[guarda-segredos] vulnerabilidade` (confirmação em até 3 dias úteis,
correção ou mitigação em até 30 dias, conforme `SECURITY.md`). Uso geral:
issue com o template do repositório, sem segredo nem dado pessoal.

## Pós-incidente
Registrar causa, impacto, correção e trava nova no checklist na mesma
passada, sem culpa; falha de segurança entra no `CHANGELOG.md` com o teste
de regressão que a impede de voltar.
