# Resposta a incidente — guarda-segredos (baseline A26)

Plano curto para quando uma vulnerabilidade ou incidente for encontrado
neste repositório. O app é desktop (Tauri), lida com segredos de
terceiros por design e não tem servidor — o plano é proporcional a
esse escopo. O risco nº 1 é o próprio app vazar o que encontrou.

## 1. Quem age

- **Mantenedor:** Manoel Victor Duarte (victorduarterabelo@gmail.com).
- Reportes chegam por GitHub Security Advisory ou pelo e-mail acima
  (ver `SECURITY.md` — confirmação em até 3 dias úteis, correção em
  até 30 dias).

## 2. Como conter

| Situação | Contenção imediata |
|---|---|
| O app exibe/loga/serializa um segredo inteiro | Parar a distribuição (não publicar nova release); corrigir o `masking`/`scanner` (o campo `secret` nunca serializa); orientar os usuários a **girar as chaves** que possam ter sido expostas — o app não pode girar chave de terceiro |
| Segredo commitado no repositório | Revogar/girar o segredo; remover do histórico com `git filter-repo` + force-push via API; Gitleaks + push protection bloqueiam a reentrada |
| Dependência vulnerável (HIGH/CRITICAL) | Subir para a versão corrigida (ou travar); sem fix, registrar exceção no THREAT-MODEL (§5) — ex.: E1 (glib) |
| Instalador comprometido / build do CI suspeito | Invalidar o artefato (apagar a release afetada); rebuild a partir de commit verificado; conferir os SHAs das Actions do CI |
| Verificação ao vivo indo para host errado | O host é fixo (`https://api.github.com/user`); qualquer desvio é P0 — corrigir `verifier.rs` e orientar a girar as chaves verificadas no período |

## 3. Prazos

- **P0 (vazamento de segredo pelo app, RCE, host de verificação errado):** conter em até **24 h**.
- **P1 (HIGH/CRITICAL em dependência):** corrigir na próxima janela de trabalho.
- **P2 (demais):** próximo ciclo, com registro no THREAT-MODEL.

## 4. Como comunicar

- Usuários do app: nota na release + atualização do README/THREAT-MODEL,
  com a orientação explícita de girar as chaves possivelmente expostas.
- Quem reportou: resposta no canal do reporte (Advisory/e-mail), com
  crédito se desejar, após a correção (divulgação coordenada — ver
  `SECURITY.md`).
- O app não envia dado de usuário para nenhum servidor; não há base de
  titulares a notificar (LGPD) — a notificação é pública, via release.

## 5. Como registrar

- Post-mortem curto no fim de `docs/THREAT-MODEL.md`: o que aconteceu,
  o que foi feito, o que mudou para não repetir. O CI tem que estar
  verde após a correção (A12) antes de qualquer declaração de resolvido.
