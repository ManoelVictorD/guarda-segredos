# Privacidade — Guarda-Segredos

- **Telemetria de terceiros: nenhuma.** Sem analytics, pixel ou fonte
  externa rastreável na demonstração.
- **Dado local fica local.** O que a interface guarda no navegador
  (localStorage/IndexedDB, quando usa) serve só ao funcionamento no
  próprio dispositivo, com expiração e caminho de apagar/exportar na
  própria interface quando há dado do usuário.
- **Minimização:** só o campo necessário à tarefa; nada de CPF, senha
  ou dado sensível em log, URL ou armazenamento em claro.
- **Base legal e finalidade:** execução da tarefa pedida pelo usuário;
  nenhum compartilhamento com terceiros além do serviço que o próprio
  usuário configurar explicitamente.
- **Direitos:** apagar os dados locais do navegador encerra o
  tratamento local; dúvidas pelo canal do SECURITY.md.

## Programa de governança em privacidade (LGPD, art. 50), 2026-12-27

O escaneamento lê pastas e histórico Git e encontra chaves de GitHub, AWS, Stripe, Slack, JWT e senhas em URL; o achado é exibido mascarado, a correção troca o literal por variável de ambiente com backup e entrada no exemplo, e a verificação de chave viva só acontece com clique, contra a API do GitHub, com a chave em memória no cabeçalho. Regras do programa: segredo inteiro nunca é persistido nem registrado em log, máscara de comprimento fixo não revela tamanho, e nenhum achado sai da máquina além da verificação consentida. Risco central é o próprio relatório virar vazamento; salvaguardas são mascaramento no núcleo Rust e na interface, guarda que reprova exibição com o segredo inteiro e freio adaptativo na verificação. Incidente: chave viva encontrada pede revogação e rotação imediatas pelo dono, e vazamento do relatório segue o plano do art. 48 com registro no `SECURITY.md`. Efetividade: testes de máscara, regras e verificador no CI e revisão programada.
