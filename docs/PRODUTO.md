# Produto: Guarda-Segredos

Pegue a chave vazada antes do push: escaneia pastas e histórico Git, verifica se a chave está viva e corrige em 1 clique. Desktop (Tauri).

## Persona
Quem sente a dor que este projeto resolve, no contexto de uso real
descrito no README. Sem persona inventada além do uso documentado.

## Métrica de sucesso
A tarefa principal conclui sem erro e sem vazamento: suíte verde,
console limpo, demonstração abrindo e fluxo principal executável de
ponta a ponta por um usuário novo seguindo o "Como usar".

## Critérios de aceite
- Fluxo principal funciona como documentado, com estados de erro claros.
- Nenhum dado sai do dispositivo/serviço sem necessidade declarada
  (ver PRIVACY.md quando aplicável).
- Acessível por teclado, com foco visível e movimento reduzido.
- Regressão coberta por teste automatizado no CI.

## ESP-01 Produto: árvore de oportunidade e solução (OST)

North Star (definição registrada, sem telemetria afirmada): segredos encontrados e corrigidos antes do push por usuário ativo, definição registrada sem telemetria coletada hoje.

Oportunidades a partir da dor real:
- chave vazada só é descoberta depois do push, quando já precisa revogar e girar
- corrigir na mão em vários arquivos é lento e esquece o .env.example
- segredo antigo no histórico Git continua válido mesmo após apagar do arquivo
- ferramenta que mostra o segredo inteiro cria um novo vazamento na tela e no log

Soluções comparadas:

| Solução | Decisão | Motivo |
|---|---|---|
| app desktop Tauri que escaneia pastas e histórico, verifica chave viva do GitHub e corrige em 1 clique com backup | adotada | fecha o ciclo encontrar, confirmar e corrigir sem sair da máquina |
| apenas hook de pre-commit | adiada como complemento já incluído | bloqueia o novo, mas não limpa o histórico nem corrige o existente |
| serviço em nuvem que recebe o repositório para escanear | descartada | enviar segredo para terceiro é o oposto da proposta |
| expressões regulares soltas em script pessoal | descartada | sem mascaramento testado nem correção guiada, vira risco novo |

Hipótese: correção em 1 clique com backup reduz o tempo entre encontrar e corrigir sem quebrar o projeto. Teste de suposição: usuário novo corrige um repositório de exemplo seguindo a interface; limiar hipotético de concluir sem editar arquivo na mão e com teste do projeto verde. Sem amostra coletada.

## ESP-01 Produto: Kano (hipótese, sem amostra)

Classificação hipotética de produto, sem questionário aplicado e sem coeficiente inventado. Regra: funcionalidade Obrigatória incompleta reprova o lançamento; Indiferente e Reversa só permanecem com a justificativa registrada na tabela.

| Funcionalidade | Classe Kano | Justificativa |
|---|---|---|
| segredo sempre mascarado em interface, log e relatório | Obrigatória | mostrar inteiro recria o vazamento |
| backup .bak antes de reescrever qualquer arquivo | Obrigatória | correção automática sem volta é inaceitável |
| escaneamento de pastas respeitando .gitignore | Unidimensional | cobertura e precisão crescem juntas |
| escaneamento do histórico Git dos últimos 500 commits | Unidimensional | quanto mais fundo, maior a chance de pegar o vazamento antigo |
| verificação de chave viva do GitHub com clique explícito | Atrativa | separa urgência real de chave já morta |
| hook de pre-commit instalado pela interface | Atrativa | previne a próxima ocorrência sem esforço |
| relatório JSON exportado com segredos mascarados | Indiferente | útil para auditoria, não decide adoção; mantido por custo baixo |
| ignorar achado com justificativa registrada | Indiferente | necessário para falso positivo, invisível no uso comum; justificado por rastreabilidade |
| enviar segredos para nuvem para análise | Reversa | contradiz a proposta e expõe o que se quer proteger; recusado |
| apagar histórico Git automaticamente | Reversa | reescrita destrutiva sem decisão humana; fora do escopo |

## ESP-01 Produto: CD3 (custo de atraso dividido pela duração)

Custo de atraso por semana em ordem de grandeza declarada como estimativa de produto (unidade relativa de 1 a 10), sem dado financeiro medido. Duração até resultado utilizável em semanas. Fila ordenada da maior para a menor razão.

| Item candidato | Custo de atraso por semana (estimativa) | Duração até utilizável (semanas) | CD3 |
|---|---:|---:|---:|
| guia de rotação por provedor após achado vivo | 8 | 1 | 8,00 |
| detecção de segredo em arquivo de configuração de CI | 7 | 2 | 3,50 |
| verificação de chave viva para mais provedores com o mesmo cuidado | 9 | 3 | 3,00 |
| modo de escaneamento agendado em pastas de projetos | 6 | 2 | 3,00 |
| relatório comparativo entre escaneamentos para provar limpeza | 5 | 2 | 2,50 |

## ESP-01 Produto: pré-mortem

Premissa: daqui a um ano o produto fracassou de forma espetacular e pública. Causas plausíveis específicas e a resposta de cada uma:

- Causa: falso positivo em massa faz o usuário ignorar tudo com justificativa genérica. Resposta: sinal precoce: taxa de ignorados por regra; mitigação: padrões derivados das regras abertas do Gitleaks; dono: mantenedor.
- Causa: correção troca o literal e quebra o projeto sem o usuário perceber. Resposta: mitigação: backup, entrada no .env.example e sugestão de .gitignore; dono: mantenedor.
- Causa: verificação ao vivo é confundida com envio do segredo a terceiro. Resposta: mitigação: clique explícito, só api.github.com via HTTPS e timeout curto documentados; dono: mantenedor.
- Causa: chave viva de outro provedor é tratada como morta por falta de verificação. Resposta: mitigação: estado verificar manualmente explícito, nunca presumir morta; dono: mantenedor.
- Causa: histórico além de 500 commits esconde vazamento antigo válido. Resposta: sinal precoce: limite declarado na interface; decisão: permitir ampliar o limite; dono: mantenedor.
