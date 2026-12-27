# SLO e recuperação — Guarda-Segredos

- **Objetivo:** demonstração/serviço disponível e íntegro; orçamento
  de erro mensal de 1% das verificações de uptime (quando há uptime).
- **Detecção:** workflow de uptime/console do CI; falha abre alerta e
  só fecha com recuperação verificada, nunca por silêncio.
- **Recuperação:** rollback pela release anterior (docs/ROLLBACK.md);
  dado local do usuário não é tocado pela recuperação.
- **Revisão:** SLO e orçamento revistos a cada rotação de especialistas.

## Limitação adaptativa no cliente (ESP-10, A183), 2026-12-27

Cliente com cota: a verificação de chave viva chamando `GET https://api.github.com/user` com a chave encontrada, só com clique. Janela de 10 minutos, fator 2, contadores no núcleo Rust: respostas 403, 429 ou 5xx não contam como aceitas, e o excedente de tentativas é recusado localmente sem chegar à rede, devolvendo o veredito de não afirmar em vez de martelar a API. Escaneamento de pastas e de histórico é local e nunca entra no freio. Implementação e testes em `src-tauri/src/verifier.rs`.
