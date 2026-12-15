# Arquitetura — guarda-segredos

> Método em 4 passos (system-design-primer): contexto → containers →
> componentes → decisões (ADRs). Documentação em pt-BR; código e nomes
> técnicos em inglês.

## 1. Contexto

**Problema:** uma chave vazada só é descoberta depois do `git push`,
quando já precisa rodar (revogar, girar, auditar). Ferramentas existentes
são pagas (Secrets Free, Code Leak Detector), limitadas a uma plataforma,
ou só CLI (leakferret).

**Usuário:** desenvolvedor brasileiro que commita código com chaves de API
e quer pegar o vazamento antes do push, sem pagar nada e sem mandar o
código para nenhum servidor.

**Fronteiras do sistema (v1):**

- Dentro: escanear pasta e histórico Git local, verificar chave do GitHub,
  corrigir em 1 clique, instalar hook de pre-commit, exportar relatório.
- Fora: nuvem, vault corporativo, verificação de outros provedores,
  reescrita de histórico Git.

## 2. Containers

```
Usuário
  └─ guarda-segredos (app desktop, 1 processo)
       ├─ WebView do sistema (front-end React + TypeScript + Vite)
       │    └─ chama comandos Tauri via IPC (sem acesso a fs/rede)
       └─ Núcleo Rust (comandos Tauri)
            ├─ scanner: lê arquivos + `git log -p` (binário git do sistema)
            ├─ regras: regex compiladas (derivadas do Gitleaks)
            ├─ verificador: reqwest → https://api.github.com/user
            ├─ corretor: reescreve arquivo (backup .bak) + .env.example
            └─ hook: escreve .git/hooks/pre-commit
  └─ Sistema de arquivos do usuário (pastas escaneadas)
  └─ api.github.com (só na verificação, com consentimento)
```

Nenhum servidor próprio, nenhum banco de dados. O estado vive em memória
durante a sessão (`AppState`: mapa de achados por id + pasta escaneada).

## 3. Componentes

### Front-end (`src/`)

| Arquivo | Papel |
|---|---|
| `App.tsx` | Estado da tela: pasta, achados, mensagens; orquestra os comandos Tauri |
| `components/FindingsTable.tsx` | Tabela de achados: arquivo, linha, tipo, trecho mascarado, viva/morta, ações |
| `lib/types.ts` | Tipos que espelham as structs Rust serializáveis |
| `lib/masking.ts` | Mascaramento defensivo no front (o Rust já envia mascarado) |

O front nunca recebe o segredo inteiro: o campo `secret` do Rust é
`#[serde(skip_serializing)]`.

### Núcleo Rust (`src-tauri/src/`)

| Módulo | Papel |
|---|---|
| `rules.rs` | Catálogo de 14 regras (regex + metadados: provedor, severidade, `env_var`, `live_check`, `fixable`); testes positivo/negativo por regra |
| `masking.rs` | `mask_secret`: 4 primeiros + `•` + 4 últimos; segredo ≤ 8 chars é mascarado por inteiro |
| `scanner.rs` | `scan_directory` (crate `ignore`: respeita `.gitignore`; pula `target/`, `node_modules/`, binários, > 1 MiB; paralelo com `rayon`) e `scan_history` (`git log -p`, parser de diff com nº de linha e commit) |
| `verifier.rs` | `verify_github_token`: `GET api.github.com/user`, timeout 5 s; `classify_status` (2xx viva, 401 morta, 403 desconhecida — rate limit) |
| `fixer.rs` | `fix_finding` (backup `.bak`, placeholder por tipo de arquivo, `.env.example`, sugestão de `.gitignore`) e `install_pre_commit_hook` |
| `cli.rs` | Modo CLI `guarda-segredos scan --path … [--history]` — o que o hook executa; saída 0 limpo / 1 achado / 2 erro |
| `main.rs` | Comandos Tauri + estado em memória + modo CLI |

### Fluxo de dados

```
selecionar pasta → scan_directory / scan_history
  → Vec<Finding> (secret só em memória, masked na serialização)
  → tabela → ação do usuário
      ├─ verificar → verify_github_token (só GitHub, só com clique)
      ├─ corrigir → fix_finding (backup + reescrita + .env.example)
      └─ ignorar → status + justificativa registrada
```

### Modelo de dados

- `Finding`: id (`arquivo:linha:regra`), arquivo, linha, coluna, regra,
  provedor, trecho mascarado, severidade, `live` (unknown/alive/dead/manual),
  status (pending/fixed/ignored + justificativa), commit (se do histórico).
- `Rule`: id, nome, provedor, regex, grupo do segredo, severidade,
  descrição, `env_var`, `live_check`, `fixable`.
- Nenhum banco: o estado vive em memória; o relatório JSON exportado
  contém só achados mascarados.

## 4. Decisões (ADRs)

### ADR-1 — Tauri v2.12.x pinado (não v2.13, não v3)

v2.13 exige Rust 1.92; v3 é alpha. 2.12 é a versão estável verificada em
2026-12-05. Binário pequeno, WebView do sistema, capabilities finas.
Detalhe: o crate `tauri-build` não acompanha o número do `tauri` — a
versão 2.7.6 é a que acompanha o tauri 2.12.0 (o tauri 2.12.0 depende de
tauri-build ^2.7.0; não existe tauri-build 2.12.0; verificado em crates.io
em 2026-12-06).

### ADR-2 — Chamar o binário `git` do sistema (não `git2`)

Comportamento idêntico ao do usuário (mesma versão, mesmas configs) e uma
dependência pesada a menos. Custo: o `git` precisa estar no PATH (está em
qualquer máquina de desenvolvedor; o erro é explícito quando falta).

### ADR-3 — Regras derivadas do Gitleaks, não inventadas

Detecção × falso positivo é o equilíbrio mais difícil do projeto. As
regras padrão do Gitleaks (MIT) já são calibradas pela comunidade. A v1
usa um subconjunto simplificado + 1 regra genérica ancorada em palavra-chave
(`api_key`/`secret`/`token` com valor longo entre aspas).

### ADR-4 — O segredo nunca sai do núcleo Rust

O campo `secret` não serializa. Verificação e correção consultam o estado
em memória pelo `id`. Isso é testado (`findings_never_serialize_the_secret`)
e documentado no `THREAT-MODEL.md`.

### ADR-5 — Verificação ao vivo só do GitHub, só com clique

Cada provedor tem uma API de validação diferente; implementar todas na v1
multiplicaria a superfície de ataque e o risco de vazar chaves em chamadas
de rede. GitHub primeiro (é o token mais comum em vazamento de código);
o resto é "verificar manualmente".

### ADR-6 — Sem reescrita de histórico

Corrigir o arquivo atual não apaga o segredo do histórico — e reescrever
histórico sem o usuário entender é perigoso (`push --force` coordenado).
O app aponta o comando (`git filter-repo`) e exige girar a chave.

### ADR-7 — Capabilities mínimas do Tauri

Só `core:default`. O front não tem acesso a arquivos nem a rede: tudo
passa pelos comandos Rust. O `shell` do Tauri não é usado — o hook chama
o binário instalado, fora do app.

## Próximos passos / Roadmap (v2+)

- **Verificação ao vivo de mais provedores:** Stripe (chave inválida
  retorna 401 na API), AWS (`sts:GetCallerIdentity` — exige assinar a
  requisição), Slack (`auth.test`). Cada uma atrás de consentimento
  explícito, como a do GitHub.
- **Seletor de pasta nativo** (plugin `dialog` do Tauri) em vez de digitar
  o caminho.
- **Allowlist por projeto** (`.guarda-segredos.toml`): marcar falsos
  positivos conhecidos para não voltarem a aparecer.
- **Varredura agendada / modo watch** (observar a pasta e alertar ao salvar
  arquivo com segredo).
- **Relatório HTML** além do JSON, e exportação SARIF para integrar com
  outras ferramentas.
- **Reescrita assistida de histórico** (guiar o `git filter-repo` passo a
  passo, com checklist de rotação de chaves) — nunca automática.
- **Mais regras:** chaves de outros provedores populares no Brasil
  (Asaas, Mercado Pago, OpenAI, Anthropic, Telegram Bot) — sempre com
  testes positivo/negativo.
