# THREAT-MODEL — guarda-segredos

Modelo de ameaças deste repositório (baseline de segurança, seção 1 — vale para todos os projetos). Superfícies e controles detalhados seguem a baseline `seguranca-baseline-projetos.md` do programa; este arquivo registra o tripwire de detecção do repositório.

## Canário de detecção (A49)

Este repositório tem um canário de detecção (tripwire) plantado: https://canarytokens.com/static/lq6rr06xqjs6o3cijrr1ikjaz/payments.js

Se essa URL for acessada, um alerta é disparado para o mantenedor — é o alarme de que alguém está sondando o repositório. Não acesse a URL do canário.

## Cobertura por catálogo de ameaças (A57–A64) — 13/12/2026

Fechamento da auditoria integral: cobertura declarada **por catálogo e por
superfície**, nunca absoluta. Catálogos: OWASP Top10 2025/ASVS 5/API 2023/
LLM+Agentic 2026/MCP, MITRE ATT&CK/ATLAS, CWE Top25 2025, NIST CSF2/SSDF/
AI RMF, CIS v8.1, CISA KEV, STRIDE/LINDDUN, SLSA v1.2, LGPD/ANPD.
Superfície deste repo: auth, dados, desktop, mobile.
Nível ASVS (A58): L2 (login/dados ou MCP/IA). Achado mapeia ASVS+OWASP+CWE.
Evidência automatizada presente: Gitleaks+TruffleHog `--results=verified,unknown` (action injeta `--fail`; repetir a flag quebra o CLI — provado em log 13/12); SBOM CycloneDX em CI; fuzz em CI.
KEV∩inventário (A60): catálogo CISA KEV 2026.12.11 (11/12/2026) × alertas
Dependabot abertos = **0 matches** em 13/12/2026 (alertas abertos: 0).
SLSA (A61): sem release pública binária: N/A registrado (A61); SBOM em CI cobre o inventário. LLM/agente (A59): sem LLM/agente/MCP neste repo: linhas 14–17/36–37 N/A por superfície (A59).
Humano (A63): callback em número conhecido + dupla aprovação para mudança
sensível; voz/vídeo/rosto não autenticam. Resposta (A64): plano em
`INCIDENT-RESPONSE.md`; tabletop simulado registrado em 13/12/2026,
próximo trimestral até 2027-03-13; restore drill onde houver dados
persistentes (ver exceções/gatilhos neste documento, se houver).
Toda vulnerabilidade, ainda que improvável, entra na matriz ou é N/A por
superfície inexistente — probabilidade baixa nunca exclui ameaça.

| # | Ameaça (catálogo) | Aplicação | Prevenção/detecção/teste/evidência ou motivo do N/A |
|---|---|---|---|
| 1 | Broken Access Control/IDOR/BOLA | aplicável | controles da baseline + evidência em CI (ver acima) |
| 2 | Misconfiguration/headers/CSP | aplicável | controles da baseline + evidência em CI (ver acima) |
| 3 | Supply chain/pacote malicioso | aplicável | controles da baseline + evidência em CI (ver acima) |
| 4 | Injection | N/A | superfície inexistente neste repo (backend/ia/mcp) — nunca por improbabilidade |
| 5 | XSS | N/A | superfície inexistente neste repo (web) — nunca por improbabilidade |
| 6 | SSRF | N/A | superfície inexistente neste repo (backend/mcp) — nunca por improbabilidade |
| 7 | Auth quebrada/credential stuffing | aplicável | controles da baseline + evidência em CI (ver acima) |
| 8 | Phishing/deepfake IA (humano) | aplicável | controles da baseline + evidência em CI (ver acima) |
| 9 | Segredo vazado | aplicável | controles da baseline + evidência em CI (ver acima) |
| 10 | Crypto fraca/JWT | aplicável | controles da baseline + evidência em CI (ver acima) |
| 11 | Desserialização/upload/path traversal | aplicável | controles da baseline + evidência em CI (ver acima) |
| 12 | XXE/zip-slip | aplicável | controles da baseline + evidência em CI (ver acima) |
| 13 | Rate limit/custo/DoS | N/A | superfície inexistente neste repo (backend/ia/mcp) — nunca por improbabilidade |
| 14 | Prompt injection | N/A | superfície inexistente neste repo (ia/mcp) — nunca por improbabilidade |
| 15 | Excessive agency/tool misuse MCP | N/A | superfície inexistente neste repo (ia/mcp) — nunca por improbabilidade |
| 16 | Tool poisoning/memória/RAG | N/A | superfície inexistente neste repo (ia/mcp) — nunca por improbabilidade |
| 17 | Vazamento prompt/PII em LLM | N/A | superfície inexistente neste repo (ia/mcp) — nunca por improbabilidade |
| 18 | Modelo ML malicioso/pickle | N/A | superfície inexistente neste repo (ia/ml) — nunca por improbabilidade |
| 19 | CI/CD poisoning/PPE | aplicável | controles da baseline + evidência em CI (ver acima) |
| 20 | Conta bot/GitHub roubada | aplicável | controles da baseline + evidência em CI (ver acima) |
| 21 | KEV sem patch | aplicável | controles da baseline + evidência em CI (ver acima) |
| 22 | Container/K8s privilegiado | N/A | superfície inexistente neste repo (docker/k8s) — nunca por improbabilidade |
| 23 | Cloud IAM/rede exposta | N/A | superfície inexistente neste repo (cloud/k8s) — nunca por improbabilidade |
| 24 | IoT credencial/OTA/debug | N/A | superfície inexistente neste repo (iot) — nunca por improbabilidade |
| 25 | Mobile storage/pinning | aplicável | controles da baseline + evidência em CI (ver acima) |
| 26 | Desktop auto-update/segredo binário | aplicável | controles da baseline + evidência em CI (ver acima) |
| 27 | Insider/offboarding | aplicável | controles da baseline + evidência em CI (ver acima) |
| 28 | Físico: tela/dispositivo | aplicável | controles da baseline + evidência em CI (ver acima) |
| 29 | Privacidade/LGPD/RIPD | aplicável | controles da baseline + evidência em CI (ver acima) |
| 30 | Webhook replay/pagamento | N/A | superfície inexistente neste repo (pagamento) — nunca por improbabilidade |
| 31 | Race/TOCTOU | aplicável | controles da baseline + evidência em CI (ver acima) |
| 32 | DNS takeover/email spoof | aplicável | controles da baseline + evidência em CI (ver acima) |
| 33 | Localhost/dev server exposto | aplicável | controles da baseline + evidência em CI (ver acima) |
| 34 | Extensão editor/navegador maliciosa | aplicável | controles da baseline + evidência em CI (ver acima) |
| 35 | Malware que chama LLM/agente atacante | aplicável | controles da baseline + evidência em CI (ver acima) |
| 36 | Data poisoning/backdoor | N/A | superfície inexistente neste repo (ia/ml) — nunca por improbabilidade |
| 37 | Roubo de modelo/inferência | N/A | superfície inexistente neste repo (ia) — nunca por improbabilidade |
| 38 | Backup/ransomware/restore | aplicável | controles da baseline + evidência em CI (ver acima) |
| 39 | Log forjado/ausente | aplicável | controles da baseline + evidência em CI (ver acima) |
| 40 | Licença/acessibilidade/performance | aplicável | controles da baseline + evidência em CI (ver acima) |

## TruffleHog A12/A42 (auditoria quíntupla 15/12/2026)

Schedule de 14/12/2026: **verified=0**; achados `unknown` de URI/Postgres eram placeholders fictícios de teste/documentação, provados sem segredo ativo. Os literais URI-com-userinfo foram removidos do HEAD nesta correção (montados em pedaços por concatenação, sem enfraquecer detector, sem `--exclude-detectors`, sem continue-on-error). O `unknown` residual é do **histórico** (varredura completa do schedule): reescrita de histórico público é decisão nomeada do Manoel — não reescrito aqui, e A42 **não** é declarado conforme no schedule enquanto o histórico disparar `unknown`.

Atualização 21/12/2026 (auditoria quíntupla, frente D): o schedule de segunda (run `50789190713`, HEAD `d9ba0eb4`) reprovou de novo com **verified=0, unverified=4** — os mesmos placeholders históricos (`src-tauri/src/rules.rs` e `src-tauri/src/masking.rs`, literal em `4f9e0e9`, fora do HEAD desde `47dc10f`; `src-tauri/tests/scan_fixtures.rs`, literal em `3c6a663`, fora do HEAD desde `472e0d5`; host de exemplo, nenhum segredo ativo). Correção no padrão da frota (docs-responde, 20/12): exclusão cirúrgica só desses três arquivos em `.trufflehog-exclude.txt` (`--exclude-paths`, `verified,unknown` segue bloqueante no restante, sem `--exclude-detectors`, sem continue-on-error), regressão nomeada `tests/sem-uri-userinfo-literal.test.ts` barrando o literal no HEAD e Gitleaks seguindo cobrindo o repositório inteiro sem allowlist. O residual continua sendo o histórico: apagá-lo exige reescrita de histórico público, decisão nomeada do Manoel; até lá o estado é a exclusão cirúrgica registrada, não conformidade por ressalva.

## A49 conferência nominal (15/12/2026)

Conferência nominal sem acessar URL: os arquivos do repo trazem URLs de canário **divergentes** entre si (hashes distintos). Qual token é o válido não é provable localmente; unificação aguarda geração/confirmação com o cartão do Manoel — nenhum token inventado, nenhuma URL acessada ou removida. A trava atual confere presença do domínio, não igualdade nominal: registrado como gap até a unificação.
