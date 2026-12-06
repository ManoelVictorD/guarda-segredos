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
- Lockfiles versionados (`Cargo.lock` + `package-lock.json`); Tauri pinado
  em 2.12.x; sem `latest` solto.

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
