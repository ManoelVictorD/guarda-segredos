# Guarda-Segredos

[![CI](https://github.com/ManoelVictorD/guarda-segredos/actions/workflows/ci.yml/badge.svg)](https://github.com/ManoelVictorD/guarda-segredos/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/badge/Licen%C3%A7a-MIT-teal.svg)](LICENSE)

**Pegue a chave vazada antes do push — não depois.**

Chave vazada só é descoberta depois do `git push`, quando já precisa rodar:
revogar, girar, auditar quem usou. O guarda-segredos escaneia pastas e o
histórico Git por segredos, diz se a chave do GitHub ainda está viva e
corrige em 1 clique — trocando o literal por variável de ambiente, com
backup e entrada no `.env.example`. Gratuito, aberto e multiplataforma.

## O que ele faz (v1)

- **Escaneia pastas** (recursivo, respeitando `.gitignore`) por chaves comuns:
  GitHub, AWS, Stripe, Slack, JWT, chaves privadas, senhas em URL e chaves
  genéricas — padrões derivados das regras padrão abertas do Gitleaks (MIT).
- **Escaneia o histórico Git** (`git log -p`, últimos 500 commits por padrão)
  por segredos que já foram commitados.
- **Verifica chave viva — só GitHub na v1:** com o seu clique, consulta
  `GET https://api.github.com/user` com o token encontrado. 200 = viva,
  401 = morta. Demais provedores: "verificar manualmente".
- **Corrige em 1 clique:** substitui o literal por variável de ambiente
  (`process.env.NOME`, `os.environ.get("NOME")`, `${NOME}`… conforme o
  arquivo), faz backup `.bak` antes de reescrever e adiciona a entrada no
  `.env.example` — e sugere o `.env` no `.gitignore`.
- **Instala hook de pre-commit** que bloqueia o commit quando há segredo.
- **Ignorar com justificativa registrada** — nada some sem motivo.
- **Relatório JSON exportado** com segredos mascarados.

## Segurança — o segredo nunca aparece inteiro

- Na interface, nos logs, no terminal e no relatório exportado, o segredo
  aparece só como prefixo…sufixo (ex.: `ghp_••••…aaaa`). Isso é **testado**,
  não só documentado (veja `src-tauri/src/masking.rs` e
  `src-tauri/src/scanner.rs`).
- A verificação ao vivo só acontece com o seu clique, só contra
  `api.github.com` via HTTPS, com timeout de 5 s. A chave nunca é persistida.
- O scanner não envia nada para fora da sua máquina — exceto essa
  verificação, a pedido seu.
- O modelo de ameaça completo está em [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md).
- **Canary token (A49):** tripwire de detecção — https://canarytokens.com/static/lq6rr06xqjs6o3cijrr1ikjaz/payments.js — se alguém acessar essa URL, um alerta vai para o e-mail de monitoramento do mantenedor.

## Como rodar em 5 minutos

Pré-requisitos: [Rust](https://rustup.rs/) (estável) e [Node.js](https://nodejs.org/) 20+.

```bash
git clone https://github.com/ManoelVictorD/guarda-segredos.git
cd guarda-segredos
npm ci
npm run tauri dev        # abre o app em modo desenvolvimento
```

Para o instalador da sua plataforma:

```bash
npm run tauri build      # gera .deb/.AppImage (Linux), .msi (Windows) ou .dmg (macOS)
```

> **Instaladores sem assinatura:** os instaladores (.msi, .dmg, .deb, .rpm, .AppImage) não são assinados digitalmente, porque os certificados de assinatura de código (Windows/macOS) são pagos. Ao instalar, o sistema pode mostrar um aviso de "editor desconhecido" — a instalação funciona normalmente. Para garantir a procedência, baixe os instaladores somente da [Release oficial no GitHub](https://github.com/ManoelVictorD/guarda-segredos/releases).

Só o scanner, sem interface (é o que o hook de pre-commit usa):

```bash
cargo run --manifest-path src-tauri/Cargo.toml -- scan --path ./meu-projeto
cargo run --manifest-path src-tauri/Cargo.toml -- scan --path ./meu-projeto --history
```

## Testes

```bash
cargo test --manifest-path src-tauri/Cargo.toml   # Rust: regras, mascaramento, corretor, fixtures
npm test                                          # Front: mascaramento + tabela de achados
npm run lint && npx tsc -b --noEmit              # lint + tipos
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Os testes usam **segredos falsos, gerados só para teste** — e gerados em
tempo de execução (ex.: `"ghp_" + "a".repeat(36)`), nunca escritos inteiros
em arquivo versionado. Nenhum valor real de credencial existe neste
repositório — nem nos testes, nem nos docs. Os fixtures dos testes de
integração são escritos em diretórios temporários durante o teste, nunca
commitados: o GitHub bloqueia push com segredo aparente (secret scanning),
mesmo que falso.

## Interface

1. Informe a pasta do projeto e clique em **Escanear pasta** (ou
   **Escanear histórico Git** para o `git log -p`).
2. A lista mostra arquivo, linha, tipo, trecho mascarado e se a chave está
   viva (depois de clicar em **Verificar**, só para GitHub).
3. **Corrigir** reescreve o arquivo com variável de ambiente (backup `.bak`).
   **Ignorar** exige justificativa. Achados do histórico não são corrigidos
   no arquivo: o histórico precisa de `git filter-repo` + girar a chave.
4. **Instalar hook de pre-commit** protege o repositório daqui para frente.

## O que fica fora da v1 (de propósito)

- Varredura de nuvem (AWS/GCP/Azure) e integração com vault corporativo.
- Verificação ao vivo de outros provedores além do GitHub.
- Reescrita automática de histórico Git — o app só aponta o comando; quem
  decide é você.

Veja o roadmap em [`docs/architecture.md`](docs/architecture.md).

## Stack

| Peça | Escolha |
|---|---|
| Desktop | Tauri **2.12.x pinado** (2.13 exige Rust 1.92; v3 é alpha) |
| Front-end | React + TypeScript + Vite |
| Núcleo | Rust (edição 2021) + `regex`, `rayon`, `reqwest` (rustls) |
| Git | binário `git` do sistema via `std::process` (sem `git2`) |
| Testes | `cargo test` + Vitest |
| CI | GitHub Actions (ubuntu/windows/macos) + `cargo audit` + Trivy + Gitleaks |

## Próximos passos / Roadmap (v2+)

A v1 é a versão recomendada; as expansões abaixo já estão definidas e documentadas (sem promessa de prazo):

- **Verificação ao vivo de mais provedores** — Stripe, AWS (`sts:GetCallerIdentity`), Slack (`auth.test`), cada uma atrás de consentimento explícito, como a do GitHub.
- **Seletor de pasta nativo** (plugin `dialog` do Tauri) em vez de digitar o caminho.
- **Allowlist por projeto** (`.guarda-segredos.toml`): marcar falsos positivos conhecidos para não voltarem a aparecer.
- **Varredura agendada / modo watch** (observar a pasta e alertar ao salvar arquivo com segredo).
- **Relatório HTML** além do JSON, e exportação SARIF para integrar com outras ferramentas.

Detalhes em [`docs/architecture.md`](docs/architecture.md).

## Licença

MIT — veja [LICENSE](LICENSE).

## Autor

[Manoel Victor Duarte](https://github.com/ManoelVictorD) — IA Aplicada, LGPD
& Cybersecurity.




Matriz de camadas de testes (baseline A65): [docs/MATRIZ-TESTES.md](docs/MATRIZ-TESTES.md).

## Como usar

```bash
npm ci --ignore-scripts
npm run dev
```

Testes: rode a suíte do repositório antes de qualquer mudança (comando no `package.json`/CI). Contribuição: veja `CONTRIBUTING.md`.
