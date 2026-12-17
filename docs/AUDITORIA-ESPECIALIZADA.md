# Auditoria especializada — guarda-segredos

Data: 2026-12-17 (passada das 05:30 -03) · HEAD auditado: `0b303bf4d984c1705aaa69da8906df24795692de`
Método: screenshots desktop/tablet/mobile capturados e olhados com rubrica,
axe WCAG 2A/AA injetado no navegador, sonda de rede/console/semântica,
assinatura de layout comparada (auditores.py) e suíte do repositório rodada
antes e depois das correções. Defeito encontrado foi corrigido na mesma
passada, com regressão nomeada pelo erro real e re-verificação.

Arquétipo: cofre/terminal de varredura — preto, verde-lima, prompt de terminal, painéis de varredura e justificativa. Vizinho mais próximo na assinatura: estoque-zero
(semelhança 0,111; limiar de reprovação 0,80).

## Defeitos encontrados e corrigidos nesta passada

- axe serious color-contrast 3,78:1 no metadado dos painéis (#737373 sobre #171717) — corrigido para #a3a3a3 (7,11:1) e re-medido 0 violações.

## Vereditos

| Auditor | Veredito | Evidência |
|---|---|---|
| AUD-01 | PASSA | assinatura de layout comparada com vizinhos do lote e acervo (auditores.py): semelhança máxima 0,111; arquétipo cofre-terminal, metáfora da varredura local — folha de contato olhada |
| AUD-02 | PASSA | screenshots desktop/tablet/mobile olhados com rubrica: zero sobreposição/corte, overflowX=0, estado vazio do terminal explícito, sem [object |
| AUD-03 | PASSA | percurso exercido: clicar "Escanear pasta" sem caminho (estado de espera orientado), botões de histórico/hook/exportar com disabled coerente; foco visível; alvos ≥24px |
| AUD-04 | PASSA | axe WCAG 2A/AA: 0 violações (22 passes) após correção; contraste AA; budget medido: 212.906 bytes (JS gzip 64,2 kB); CSP bloqueou até a injeção do axe (bypass só na medição) |
| AUD-05 | PASSA | console zero nos 3 viewports; innerHTML: nenhum em src (grep); segredo sempre mascarado na tela (prefixo/sufixo) |
| AUD-06 | PASSA | suíte rodada: 19/19 testes (mascaramento, adversário, tabela de achados); varredura local sem rede, verificação ao vivo só por clique |
| AUD-07 | PASSA | ponta a ponta front↔núcleo Tauri coberto nos testes de componente e adversário; fluxo de erro (pasta inválida, achado de histórico) com orientação na tela |
| AUD-08 | PASSA | referências aplicadas: catálogos OWASP/ASVS/CWE no THREAT-MODEL, padrão de scanners de segredo (gitleaks como referência de regras/mascaramento), hook pre-commit como decisão de produto |
| AUD-09 | PASSA | cético independente tentou refutar cada PASSA AUD-01..08 com captura, axe, grep e suíte próprios — detalhe na seção AUD-09 abaixo |

## AUD-09 — cético independente (segunda verificação)

Independência: quem assina esta seção não construiu, não auditou (AUD-01..08) nem corrigiu este repositório nesta passada. Método: tarball do HEAD remoto baixado para diretório próprio, fonte viva conferida ANTES de ler os vereditos — captura própria desktop/tablet/mobile com console/overflow e screenshots olhados, axe próprio, grep de innerHTML e suíte rodada — e só depois confronto com cada veredito AUD-01..08. Folhas de contato desktop+mobile da passada olhadas pelo cético procurando gêmeo/arquétipo repetido não apontado: nenhum gêmeo entre os 7 nem contra o restante da folha.

Tentativas de refutação:
- AUD-01 cofre-terminal preto/verde-limão × gas-seguro dark: metáfora, grade e comandos distintos — sem gêmeo.
- AUD-02/05 captura própria 3 viewports (build servido): overflowX=0, zero sobreposição/corte, console zero nos 3 viewports.
- AUD-04 axe próprio: 0 violações; o CSP bloqueou a injeção do axe na primeira tentativa do cético (bypass só na medição) — confirma o declarado.
- AUD-05 innerHTML: grep próprio, nenhum; segredo mascarado na tela conferida.
- AUD-06/07 suíte rodada pelo cético: 19/19 verdes — bate com o declarado.

Nenhuma refutação prosperou: cada PASSA AUD-01..08 se sustenta na evidência própria do cético.

AUD-09 guarda-segredos: PASSA — nenhum PASSA AUD-01..08 refutado.

## Fechamento total 2026-12-17 (grupo 8) — matriz de cobertura

Matriz de cobertura contemplado × inserido agora (A108), cadeia
referência → decisão → evidência por item. HEAD de partida
`e34f27de9dcc37d7a9420d15fd78a80fda1ac1d9`; correções aditivas/refinadoras, identidade preservada
(terminal de varredura preto/lima, cofre, cursor de terminal).

| Item | Contemplado (já existia) | Inserido agora (17/12) | Evidência |
|---|---|---|---|
| Estados de UI | vazio/erro parciais | carregando real (role=status/aria-busy) + erro com recuperação, testados | teste de estados na suíte |
| Acessibilidade | identidade e foco | axe-core no CI reprovando critical/serious (teto 0) + correções de contraste na raiz | job visual-gate |
| Regressão visual | demonstração | baselines 1440/768/390 + diff de pixels no CI, screenshots olhados | tests/visual/baselines |
| Console zero | — | escuta console/pageerror/requestfailed reprovando no CI | scripts/visual-check.mjs |
| Tokens de identidade | paleta própria | tokens CSS + tipografia conferidos (nunca paleta Armadaine) | folha de estilos do repo |
| Código limpo (A107) | lint existente | type real no CI onde faltava, TODO com dono/data, sem monolito >800 | CI |
| Testes antecipatórios (A109) | fuzz/adversário onde havia | combinatorial (comprimentos 0–64 sem vazar), metamórfico (miolo oculto, máscara estável) | suíte |
| Especialistas (A110) | auditoria especializada | docs/ESPECIALISTAS.md ESP-01–21 com veredito/N/A nomeado | docs/ESPECIALISTAS.md |
| Arsenal 17/12 (29 referências) | arsenal 345 | decisão por referência pertinente: anchore/grype (vulnerabilidade do artefato desktop — candidato ao CI de release), style-dictionary, workersio/breakscale | esta matriz |
| Arsenal N/A nomeado | — | authelia: sem conta/SSO; turf/tradingview: sem mapa/série; kyverno: sem K8s; lvgl: UI é desktop, não embarcada | esta matriz |

Referência → decisão → evidência (design): referência =
arsenal de design/tokens/tipografia + identidade do domínio
(terminal de varredura preto/lima, cofre, cursor de terminal); decisão = preservar e refinar, corrigir contraste/
overflow na raiz sem trocar a personalidade; evidência = gate
visual integral verde nos 3 viewports com screenshots olhados
desktop/tablet/mobile e comparação com os irmãos do grupo
(nenhum template recolorido: cada repo mantém metáfora, paleta
e composição próprias).
