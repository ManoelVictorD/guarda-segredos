HTTP 200 — file docs/THREAT-MODEL.md (12522 bytes, sha 1fbe883d577f65bee7b6cdc092d29189cde50c81):
# Modelo de ameaça — guarda-segredos

> Obrigatório neste projeto: o app lida com segredos de terceiros. O maior
> risco é o próprio app vazar o que encontrou.

## Ativos (o que precisa ser protegido)

| Ativo | Onde vive | Sensibilidade |
|---|---|---|
| Segredos encontrados (tokens, chaves, senhas) | Memória do processo, durante a sessão | **Crítica** — é o que o app existe para proteger |
| Arquivos do usuário reescritos pela correção | Disco do usuário (+ backup `.bak`) | Alta — a correção não pode corromper nem expor o arquivo |
| `.env` / `.env.example` do projeto escaneado | Disco do usuário | Alta — contém (ou aponta para) os valores reais |
| Histórico Git do usuário | Disco do usuário | Alta — pode conter segredos antigos |
| Relatório JSON exportado | Disco do usuário (onde ele salvar) | Média — mascarado por design |
| Código-fonte do app e suas dependências | Este repositório + CI | Média — supply chain |

## Atacantes e cenários

| Atacante / cenário | Como atacaria | Probabilidade |
|---|---|---|
| Vazamento pela UI/log | O app exibe ou registra o segredo inteiro (tela, log, relatório, terminal do hook) | Média se não testado — **é o risco nº 1** |
| Verificação ao vivo maliciosa | A chamada de verificação é interceptada ou vai para o host errado, expondo o token | Baixa (HTTPS + host fixo), impacto crítico |
| Correção destrutiva | O corretor reescreve o arquivo errado, apaga conteúdo ou deixa o `.bak` com o segredo em lugar visível | Média |
| Dependência comprometida | Uma crate/npm comprometido exfiltra os segredos da memória | Baixa, impacto crítico |
| Hook de pre-commit abusado | O hook executa algo além do scanner, ou um binário falso `guarda-segredos` no PATH é executado | Baixa |
| Varredura excessiva | O scanner lê arquivos fora do escopo (ex.: `~/.ssh`, outros projetos) e expõe segredos no relatório | Baixa (só escaneia a pasta escolhida) |

## Controles (o que o app faz)

### O segredo nunca aparece inteiro — testado, não só documentado

- `masking.rs`: `mask_secret` mostra 4 primeiros + `•` + 4 últimos;
  segredo ≤ 8 caracteres é mascarado por inteiro.
- `scanner.rs`: o campo `secret` de `Finding` é `#[serde(skip_serializing)]`
  — nenhuma resposta Tauri, nenhum log e nenhum relatório o contém.
  Teste: `findings_never_serialize_the_secret` (e o equivalente no front).
- O modo CLI imprime só o trecho mascarado; o hook herda isso.
- O relatório JSON exportado passa pela mesma serialização.

### Verificação ao vivo com consentimento e escopo mínimo

- Só acontece quando o usuário clica em **Verificar** — nada verifica
  sozinho, nem na varredura.
- Só contra `https://api.github.com/user` (host fixo em `verifier.rs`),
  via HTTPS, timeout de 5 s.
- A chave viaja só em memória, no cabeçalho `Authorization`; nunca é
  persistida nem logada. Erro de rede retorna `Unknown` sem detalhe.
- Demais provedores: `LiveStatus::Manual` — o app nem tenta.

### Correção segura

- Backup `<arquivo>.bak` **antes** de qualquer reescrita; a reescrita só
  acontece se o segredo ainda estiver no arquivo (checagem de conteúdo).
- A correção recusa: arquivo `.env` (remover do Git, não reescrever),
  achado do histórico (exige `git filter-repo` + girar a chave) e bloco
  de chave privada PEM (várias linhas — corrigir à mão).
- `.env.example` recebe só `NOME=` (sem valor); nunca duplica a entrada.
- O app sugere `.env` no `.gitignore` quando falta.

### Mínimo privilégio

- Tauri com capabilities mínimas (`core:default`): o front não acessa
  arquivos nem rede; tudo passa pelos comandos Rust.
- O scanner só lê a pasta escolhida, respeita `.gitignore` e pula
  `target/`, `node_modules/`, `.git/`, binários e arquivos > 1 MiB.
- `git log -p` limitado a 500 commits por padrão.
- Nenhum dado sai da máquina, exceto a verificação do GitHub (a pedido).

### Supply chain

- Dependabot (npm + cargo + GitHub Actions), `cargo audit` no CI,
  `npm audit --audit-level=high`, Trivy (CRITICAL/HIGH bloqueiam),
  Gitleaks com histórico completo no CI.
- CodeQL com queries `security-extended` (JS/TS) no CI, além do Semgrep;
  dependency review em todo PR (HIGH/CRITICAL bloqueiam); permissões
  mínimas por job no CI (nada de permissão ampla no topo).
- Branch protection no `main`: status checks obrigatórios (strict, os 11
  jobs do CI), sem force-push nem deleção de branch; sem exigência de PR
  (o fluxo de push é direto via API — decisão registrada).
- Lockfiles versionados (`Cargo.lock` + `package-lock.json`); Tauri pinado
  em 2.12.x; sem `latest` solto.

### Sondagem silenciosa do repositório — canary token (A49)

- **A49 (canary tokens):** PLANTADA 11/12 — URL: https://canarytokens.com/static/lq6rr06xqjs6o3cijrr1ikjaz/payments.js, alerta para victorduarterabelo@gmail.com (tipo URL, nunca credencial). Se a URL for acessada, um alerta vai para o e-mail de monitoramento.

## Riscos residuais (aceitos e documentados)

1. **O segredo vive em memória durante a sessão.** Necessário para
   verificar e corrigir sem pedir o valor de novo. Mitigação: nunca
   serializado, nunca logado; o processo morre com o app. Um dump de
   memória do processo ainda poderia expô-lo — fora do escopo da v1
   (exigiria criptografia em memória).
2. **O backup `.bak` contém o segredo.** É o preço da reversibilidade.
   Mitigação: o `.bak` fica ao lado do arquivo, no disco local; o README
   orienta apagar os backups depois de confirmar a correção. O app nunca
   envia o `.bak` a lugar nenhum.
3. **O hook executa `guarda-segredos` do PATH.** Se alguém plantar um
   binário falso com esse nome no PATH, o hook o executaria no commit.
   Mitigação: o hook só roda o scanner (não instala nada) e avisa quando o
   binário não existe; o usuário deve instalar o app de fonte confiável.
4. **Falso negativo é possível.** Regex não pega todo segredo (ex.:
   chave fragmentada, ofuscada ou em formato novo). O app reduz o risco,
   não o elimina — o README diz isso.
5. **A verificação "morta" não significa "segura".** Uma chave revogada
   pode ter sido usada antes da revogação; e o histórico Git continua com
   o valor. O app orienta girar a chave e limpar o histórico.

## Camadas adicionais — 2026-12-06 (além da baseline)

| Camada | O que foi feito | Evidência |
|---|---|---|
| CSP no webview | `tauri.conf.json` + `index.html` com `object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'` (além do `default-src 'self'` que já existia). Justificativa registrada (D1): `style-src 'unsafe-inline'` é necessário para os estilos inline do Vite/React no build de produção; `script-src` segue `'self'`, sem `unsafe-inline`/`unsafe-eval` | commit 166185d; CI verde |
| IPC: teto de commits | `scan_history` limita `max_commits` a 5000 no lado Rust | commit 166185d; CI verde |
| Debug sem segredo | `Finding` tem `Debug` manual que imprime `<redacted>` no lugar do segredo (o `derive(Debug)` imprimiria o valor inteiro); teste `debug_output_never_contains_the_secret` | commit 166185d; CI verde |
| Correção restrita ao escopo | `fix_finding` recusa reescrever arquivo fora da pasta escaneada (compara caminhos canônicos — resolve symlinks); teste `fix_refuses_file_outside_scan_root` | commit 166185d; CI verde |
| Dependency review | workflow `.github/workflows/dependency-review.yml` — todo PR é verificado, HIGH/CRITICAL bloqueiam | commit 166185d; rodando nos PRs |
| CodeQL estendido | job `codeql` no CI, queries `security-extended`, JS/TS | commit e075acb; CI verde, 0 alertas novos |
| Permissões mínimas | CI sem permissões no topo; cada job declara só o que usa (`checks: write` só no audit, `security-events: write` só onde há SARIF) | commit e075acb; CI verde |
| Branch protection | `main` com status checks obrigatórios (strict, 11 jobs), sem force-push/deleção; `enforce_admins: false` (o fluxo de push via API continua) e sem exigência de PR | verificado via API 2026-12-06; probe: este commit, empurrado via API depois de ativar a proteção |
| Secret scanning | `secret_scanning` + push protection habilitados; padrões não-provedor e validity checks: a API aceita o PATCH (200) mas NÃO aplica — precisam de toggle na UI (ou plano pago) | tentativa registrada 2026-12-06 |
| Scorecard (`publish_results: true` — NÃO ATIVAR) | Decisão 2026-12-06: o Scorecard fica SÓ como artefato (sem publicar SARIF no code scanning). Motivo: publicar os resultados criaria alertas novos no code scanning sem necessidade, e a API pública do OSSF retorna 404 — o repo ainda não está no conjunto escaneado. Não adicionar workflow de Scorecard com `publish_results: true`. **Atualização 2026-12-07 (baseline v2.3, A18):** o workflow `.github/workflows/scorecard.yml` foi adicionado para medição, com `publish_results: false` e sem upload de SARIF — a proibição do `publish_results: true` continua valendo. | decisão 2026-12-06; workflow adicionado 2026-12-07 |
| Advisories corrigidos | vitest 4.1.8→4.1.12, minimatch, typescript-eslint (PRs #12/#13) e Tauri 2.12.0→2.12.7 (PR #5); ações do CI atualizadas (checkout/setup-node/upload-artifact v7, PRs #2/#3/#4). Dependabot: 6 alertas abertos → 1 (só o glib, ver exceção E1) | merges 8a245ae, b048a16, c970c54, 37e9720, d868175, b5e0370; CI verde |

## Exceções registradas (baseline §5)

### E1 — glib 0.18.5, GHSA-wrw7-89jp-8q8g / RUSTSEC-2024-0429 (medium)

1. **Item:** `glib` 0.18.5 (transitivo, via stack GTK do Tauri) — "unsound" em
   `glib::VariantStrIter` (alerta Dependabot #6, severidade medium).
2. **Motivo:** a correção (glib 0.20.0) exige major do glib; o Tauri 2.12.7
   ainda prende o glib 0.18.x — o Dependabot tentou atualizar e a PR não
   avançou (conflito de versão). Não há como corrigir sem subir o Tauri.
3. **Risco aceito:** o `cargo audit` classifica como aviso informativo
   ("unsound"), não como vulnerabilidade contada — e o app nunca chama
   `VariantStrIter`. Impacto prático no app: nulo.
4. **Gatilho de revisita:** release do Tauri que suba o stack GTK para
   glib 0.20, ou o Dependabot reabrir a PR do glib com CI verde.
5. **Prazo máximo:** 2027-03-06.

## Correção — baseline v2.3 (2026-12-07)

- **A18 (Scorecard):** workflow `.github/workflows/scorecard.yml`
  adicionado (modelo preco-certo, action `ossf/scorecard-action`
  v2.4.2 fixada por SHA), com `publish_results: false` e sem upload de
  SARIF — a decisão de 2026-12-06 contra o `publish_results: true`
  continua valendo (ver a linha "Scorecard" na tabela acima).
- **A34 (`actions.lock`):** lockfile gerado + job `lockfile` no CI
  (`gh actions-lock --verify`); `zizmor` 1.33.1 no CI (job `zizmor`,
  action `zizmorcore/zizmor-action` v0.9.2 fixada por SHA) e local — 0
  achados após as correções (`persist-credentials: false` em todos os
  checkouts, incluindo o do `dependency-review.yml`; cooldown de 7 dias
  no Dependabot).
- **A21 (teste adversário):** suíte front-end em
  `tests/adversarial.test.ts` (7 vetores, vitest — executada localmente,
  14/14 passam) + suíte Rust em `src-tauri/tests/adversarial.rs` (13
  vetores) + `docs/TESTE-ADVERSARIO.md`. Limite documentado: segredo
  quebrado em duas linhas escapa do scanner por linha. Os vetores Rust
  não rodaram localmente (o sandbox não tem as libs GTK e o `apt-get`
  falha por conflito do `libzstd1`); são validados pelo CI (`cargo test`
  nos 3 SOs).
- **A26 (plano de incidente):** já existia `docs/INCIDENT-RESPONSE.md`
  — verificado, sem duplicar.
- **A25 (SBOM):** já presente — job `sbom` no CI (Trivy CycloneDX,
  artefato `sbom-cyclonedx`); verificado, sem duplicar.
- **Node:** CI já usava Node 22; `engines` alinhado para `>=22.12` em
  `package.json` + lockfile.
- **Dependabot:** ignorado o major do `@eslint/js` (≥ 10) em
  `.github/dependabot.yml` — o `@typescript-eslint` 8.x não suporta o
  ESLint 10 (o PR #10 do Dependabot quebrava o Lint); revisitar quando
  sair o `@typescript-eslint` compatível. Exceção E1 (glib) mantida —
  `cargo update -p glib --precise 0.20.0` comprovadamente falha (gtk
  v0.18.2 exige glib `^0.18`, preso pelo tauri `=2.12.7`); a API
  vulnerável (`VariantStrIter`) não é usada no código.
- **Semgrep — falsos positivos documentados (alertas #1 e #2):** os dois
  alertas abertos do code scanning são fixtures FALSAS de propósito em
  `src-tauri/src/rules.rs` (linhas 459 e 472), com comentário
  `// nosemgrep` e na allowlist do `.gitleaks.toml` — testam o detector
  de segredos e não são segredos reais. Não foram dispensados via API
  (fora do escopo da correção).
- **Testes:** front-end 7 → 14 (7 vetores adversários novos); Rust +13
  vetores (validação pelo CI).

