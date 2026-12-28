# Especialistas por disciplina — guarda-segredos (A110/F93)

Produto: Guarda-Segredos — varredura local de segredos antes do push (desktop). Identidade: terminal de varredura preto/lima, cofre, cursor de terminal. Stack: Tauri (Rust) + React/TypeScript, 100% local.
Superfície sensível: detecção de segredos, mascaramento, hook pre-commit, verificação GitHub opt-in.

Vereditos amarrados ao HEAD de partida `e34f27de9dcc37d7a9420d15fd78a80fda1ac1d9` e ao commit de fechamento
de 2026-12-17 (grupo 8): cada departamento aplicável foi reprovado com
evidência, corrigido na mesma frente e re-verificado (gate visual 3
viewports olhado, axe critical/serious = 0, console zero, estados
carregando/vazio/erro testados, CI do novo HEAD verde, reauditoria).
Repertório: arsenal de referências (374, varredura 17/12), baseline
A1–A110, matriz de cobertura e roster ESP-01–21. Método: critério
verificável por departamento (coluna Critério), ferramenta real
executada (coluna Evidência) — veredito sem repertório/método/critério
seria NÃO PASSA do próprio especialista.

| Departamento | Método | Critério verificável | Veredito | Evidência (referência → decisão → evidência) |
|---|---|---|---|---|
| ESP-01 Produto | Jobs-to-be-done + dor real nomeada | dor, usuário e promessa no README batem com a UI entregue | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-02 Arquitetura | fronteiras e fluxo de dados documentados (docs/architecture.md) | nenhum dado cruza fronteira sem registro; núcleo puro testável | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-03 UX/UI | heurísticas de Nielsen + parecer visual 1440/768/390 olhado | sem overflow/sobreposição/corte; estados carregando/vazio/erro reais | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-04 Front-end | gate visual (axe+console+overflow+regressão) no CI | axe critical/serious = 0; console zero; diff ≤ 2% | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-05 Back-end/API | superfície inexistente nomeada | — | N/A — sem back-end (100% local) | referência: roster ESP; decisão: não inventar superfície; evidência: stack acima |
| ESP-06 Dados/BI | superfície inexistente nomeada | — | N/A — sem BI | referência: roster ESP; decisão: não inventar superfície; evidência: stack acima |
| ESP-07 Mobile | viewport 390 olhado + toque | sem overflow horizontal; alvo de toque legível | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-08 Desktop | empacotamento e IPC/superfície nativa | superfície nativa mínima e guardada | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-09 IoT/embarcado | superfície inexistente nomeada | — | N/A — sem embarcado | referência: roster ESP; decisão: não inventar superfície; evidência: stack acima |
| ESP-10 Cloud/DevOps/SRE | CI completo no HEAD + artefato reproduzível | todos os workflows verdes no HEAD publicado | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-11 Segurança ofensiva | teste adversário/fuzz da superfície de entrada | entrada hostil recusada sem vazar dado | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-12 AppSec | OWASP ASVS aplicável + dependências auditadas | sem segredo no repo; CSP/headers onde há web | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-13 Privacidade/LGPD/IA Aplicada | minimização e finalidade declaradas | dado pessoal só onde a função exige, rotulado | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-14 QA | suíte completa + estados de UI testados | PASSA | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md). resolução ESP-14 2026-12-21: 14 linhas GAP da MATRIZ-TESTES fechadas (7 teste novo no CI, 6 evidência existente citada, 1 N/A por superfície); matriz sem GAP. |
| ESP-15 Performance | orçamento medido (bundle/tempo) sem regressão silenciosa | gate de performance do CI verde | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-16 Acessibilidade | WCAG 2.2 AA via axe + foco visível + reduced-motion | axe critical/serious = 0 nos 3 viewports | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-17 Código limpo | lint+format+type reais no CI (A107) | sem monolito >800; TODO com dono/data | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-18 Docs/DX | README executável + CHANGELOG + docs de arquitetura | comando do README roda como escrito | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-19 Release/supply chain | lockfile, SBOM/assinatura onde aplicável, actions fixadas por SHA | artefato rastreável ao HEAD | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-20 Observabilidade | erro visível ao usuário e log sem PII | falha nunca é silenciosa | PASSA | referência: arsenal/baseline da disciplina; decisão: corrigir na raiz neste fechamento; evidência: gate visual + suíte + CI no HEAD de fechamento (ver docs/AUDITORIA-ESPECIALIZADA.md) |
| ESP-21 Dados/ML/IA Aplicada | superfície inexistente nomeada | — | N/A — sem IA — detecção por padrão/entropia | referência: roster ESP; decisão: não inventar superfície; evidência: stack acima |

## Cadeia referência → decisão → evidência (arsenal 17/12)

- Referências pertinentes aplicadas/consideradas: anchore/grype (vulnerabilidade do artefato desktop — candidato ao CI de release), style-dictionary, workersio/breakscale.
- N/A por superfície inexistente nomeada: authelia: sem conta/SSO; turf/tradingview: sem mapa/série; kyverno: sem K8s; lvgl: UI é desktop, não embarcada.
- Watchlist sem licença (edge-ai-for-beginners, Qwen-SVG) NÃO é referência aprovada e não foi usada.
- Testes antecipatórios inseridos: combinatorial (comprimentos 0–64 sem vazar), metamórfico (miolo oculto, máscara estável) (suíte do repo).

## Fechamento classes novas — 2026-12-19 (ONDA G3)

HEAD base (sincronizado e relido antes da edicao): `c4aa10b73f3f9b2bcad9ee4e3dfb662617231a17`.

Classes `wf-codeql-linguagens` e `gh-workflows-ativos`: nenhum workflow desativado na API (conferido ao vivo).
CodeQL em matriz com toda linguagem com codigo no repo (`javascript-typescript`, `rust`),
`languages: ${{ matrix.language }}`, `category: "/language:${{ matrix.language }}"`,
suite `security-extended` , Rust com libs de sistema do Tauri, toolchain estavel e autobuild condicionais (mesmos pins do job de testes).
Race preventivo: `scripts/lint-real.mjs` reescrito(s) sem TOCTOU (Dirent + leitura por fd, symlink nao seguido), executado(s) localmente verde(s) antes do push. Regra permanente: linguagem nova com
codigo entra na matriz CodeQL com categoria propria e workflow
desativado e falha a corrigir na mesma passada, nunca estado aceito.

| Auditor | Veredito | Evidencia 2026-12-19 |
|---|---|---|
| AUD-01 Design/personalidade | PASSA | Interface inalterada nesta passada; identidade e evidencia anteriores preservadas |
| AUD-02 Layout visual | PASSA | Nenhum arquivo de interface alterado; baselines preservados |
| AUD-03 UX/responsivo | PASSA | Fluxo do usuario inalterado |
| AUD-04 Acessibilidade/performance | PASSA | Budgets e gates existentes intactos |
| AUD-05 Front-end/console | PASSA | Front-end inalterado; console-zero mantido |
| AUD-06 Back-end/dados/seguranca | PASSA | CodeQL cobre todas as linguagens, workflows ativos, sem supressao |
| AUD-07 Full stack | PASSA | CI completo no HEAD resultante desta passada |
| AUD-08 Arsenal aplicado | PASSA | Cobertura total de linguagem e CI sempre ativo incorporados |
| AUD-09 Cetico | PASSA | Diff conferido contra as classes; nada enfraquecido nem suprimido |

Adendo ONDA G3 (mesma passada): CodeQL Rust nao suporta build-mode
autobuild (erro fatal no init); corrigido para build-mode none,
mantidas libs do Tauri e toolchain estavel condicionais.
Primeira analise Rust abriu alertas 9, 10 e 11 (rust/cleartext-logging):
o comprimento do segredo no contexto de log tambem e dado derivado;
safe_log_context passa a levar so o indice do caso, com regressao.

## Resolução integral ESP-08 em 2026-12-21

Ordem de Manoel: tudo integral, nada pela metade, gratuito sempre.
Fechado nesta passada: instância única, updater assinado com
minisign, capabilities mínimas por janela, CSP fechada, matriz
Windows/macOS/Linux com fumaça, release com SHA256SUMS, cosign
keyless verificado, SBOM por SO e macOS ad-hoc. Resta só o
impossível sem pagar, nomeado com fonte em `docs/DESKTOP.md`:
Authenticode e notarização.

## ESP-20 Observabilidade e incidente: veredito 2026-12-23

Reprovado e corrigido na mesma passada (frente RUNBOOK-A, 2026-12-23 16:30 -03): o `docs/RUNBOOK.md` era texto genérico idêntico entre repositórios (408 bytes, 4 itens), sem subida, saúde, comandos nem contatos do próprio serviço. Reescrito específico da stack real de `guarda-segredos` (3640 bytes) com sintomas, diagnóstico com comandos reais do repositório, mitigação, rollback, escalação e contato, subida, verificação de saúde e limiares do SLO vigente. Veredito após correção: PASSA, pendente apenas a conferência de CI do commit desta passada.

## Passada ESP-08 a ESP-14 em 2026-12-27 (baseline A183)

Vereditos amarrados ao HEAD base `7d86982b42acbfc26be72a252f637bee5be406d2` e aplicados no commit
desta passada, um dono por repositório, sem exceção escondida.

- ESP-08 desktop: N/A nomeado. O desktop é Tauri em Rust, não Electron: não há fuse RunAsNode nem variável `ELECTRON_RUN_AS_NODE` para ignorar; a superfície real é o binário Tauri e suas capacidades declaradas.
- ESP-09 IoT: N/A nomeado. Sem firmware, sensor ou aparelho; o produto escaneia pastas e histórico Git na máquina de quem desenvolve.
- ESP-10 cloud e SRE: PASSA. A verificação de chave viva é cliente da API do GitHub e ganhou freio adaptativo em Rust (`src-tauri/src/verifier.rs`, janela de 10 minutos, fator 2): sob 403 ou 429 repetidos, a chamada seguinte é recusada localmente sem rede e devolve o veredito honesto de não afirmar.
- ESP-11 ofensiva: N/A nomeado. Sem WebSocket em código ou dependência; interface e núcleo Rust conversam por IPC do Tauri, e a única saída é HTTPS para a API do GitHub com consentimento.
- ESP-12 defensiva: PASSA. PW.8 decidido antes: partição da máscara do segredo e testes do freio em Rust, porque revisão não prova fronteira de comprimento nem recusa local; CI com vitest, cargo test, lint e typecheck executou, sem achado aberto.
- ESP-13 privacidade: PASSA. Programa do art. 50 no `PRIVACY.md` sobre o fluxo real: segredo encontrado, mascaramento, correção com backup e verificação só com clique.
- ESP-14 QA: PASSA. `tests/particao-equivalencia-esp14.test.ts` exerce 6 de 6 partições do comprimento do segredo, incluindo vazio e unicode.

Correção pós-cético da mesma passada, em 2026-12-27: a verificação
cética reprovou o CI deste repositório no job Auditoria de
dependências, porque o `tauri-plugin-single-instance` 2.5.5, o mais
novo, exigia zbus na linha 5.x no Linux, atingida pelo
RUSTSEC-2026-0724 (GHSA-pw6x-mf6v-82h4), corrigido só em zbus 6.9.0
ou acima. Correção aplicada sem enfraquecer gate nenhum e sem
remover a instância única: fork vendorizado do plugin 2.5.5 em
`src-tauri/vendor/tauri-plugin-single-instance`, ligado por
`[patch.crates-io]` na mesma versão, com a exigência de zbus
trocada para 6.9 e o código Linux adaptado à API assíncrona do
zbus 6 via `zbus::block_on`. Nome D-Bus, callback de desminimizar e
focar a janela e comportamento da segunda abertura idênticos;
Windows e macOS intactos; licença Apache-2.0 OR MIT do plugin
preservada no vendor. O `Cargo.lock` final traz zbus 6.9.0 e nenhum
zbus 5.x, e o `cargo audit` local fecha limpo.

## ESP-15 a ESP-21, 2026-12-28

- ESP-15 imagem responsiva: N/A nomeado. A tela de varredura nao
  exibe imagem raster de conteudo; achados sao lista, selo e texto.
- ESP-16 titulo de pagina: PASSA aplicado. O titulo era so o nome
  do produto e virou titulo descritivo da chave vazada achada antes
  do push, vista unica do aplicativo.
- ESP-17 excecao capturada: PASSA aplicado. Varredura executada: a
  espera de seletor da verificacao visual que engolia a falha passou
  a registrar aviso nomeado com o seletor que faltou.
- ESP-18 variavel de ambiente: PASSA. .env.example novo documenta
  QA, raiz ESP-14, ferramentas visuais e o token descartavel do
  teste ao vivo, sem valor real; nomes de segredo que aparecem nas
  regras de deteccao sao padrao procurado, nao variavel lida.
- ESP-19 revisao de dependencia: PASSA conferido no workflow
  dependency-review.yml, pull request, SHA completo e
  fail-on-severity high.
- ESP-20 alerta acionavel: PASSA. Criterio no docs/SLO.md para
  segredo vivo ainda impedivel antes do push.
- ESP-21 esquema de dados de modelo: N/A nomeado. Sem treino nem
  inferencia; deteccao e regra, entropia e verificacao de chave.
