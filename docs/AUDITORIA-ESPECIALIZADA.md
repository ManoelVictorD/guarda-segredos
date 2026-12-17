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
| AUD-09 | NÃO PASSA — aguardando cético independente | segunda verificação por agente diferente do construtor ainda não executada nesta passada; quem corrigiu não se autoaprova |
