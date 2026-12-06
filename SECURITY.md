# Política de segurança

## Reportando uma vulnerabilidade

**Não abra uma issue pública** para vulnerabilidades de segurança.

Reporte de forma privada por um destes canais:

- **GitHub Security Advisories** do repositório (aba *Security* →
  *Report a vulnerability* — canal preferido), ou
- e-mail para **victorduarterabelo@gmail.com** com assunto
  `[guarda-segredos] vulnerabilidade`.

Inclua, se possível: descrição do problema, passos para reproduzir, impacto
estimado e qualquer sugestão de correção.

## O que acontece depois

1. Confirmação de recebimento em até **3 dias úteis**.
2. Avaliação e correção (ou mitigação documentada) em até **30 dias**,
   conforme a gravidade.
3. Divulgação coordenada: a correção sai primeiro; o detalhe público, depois
   — com crédito a quem reportou, se desejar.

## Escopo

Este app lida com segredos de terceiros por design. O risco mais sério é o
próprio app vazar o que encontrou — por isso o modelo de ameaça
(`docs/THREAT-MODEL.md`) é parte do projeto e a regra "o segredo nunca
aparece inteiro em UI, log ou relatório" é coberta por testes
automatizados. Vulnerabilidades nessa área são tratadas como críticas.

## Boas práticas para quem usa o app

- Rode o scanner **antes** do primeiro push de um projeto novo.
- Instale o hook de pre-commit nos seus repositórios.
- Se o app disser que uma chave está viva, **revogue-a no provedor**
  antes de corrigir o arquivo — corrigir o arquivo não revoga a chave.
- Segredo no histórico Git não some com a correção do arquivo: gire a chave
  e limpe o histórico com `git filter-repo`.
