# Política de segurança

## Relatando uma falha

**Não abra uma issue pública** para falhas de segurança. Use o recurso
[*Report a vulnerability*](../../security/advisories/new) do GitHub (aba Security do repositório).

Inclua, se possível:

- versão do app e do apkeep, e o sistema operacional;
- passos para reproduzir;
- impacto esperado (ex.: vazamento de token, execução de comando).

Respondemos em até 7 dias. Pedimos que a divulgação pública espere a correção ou 90 dias, o que vier primeiro.

## Escopo

Interessam especialmente:

- vazamento do token AAS ou do `oauth_token` (logs, arquivos, argumentos de processo, mensagens);
- navegação da janela de login para fora dos domínios do Google;
- injeção de argumentos ou comandos no apkeep;
- acesso da página do Google ao IPC do app.

## Binários oficiais

O único canal oficial de download é a página de Releases deste repositório. Cada release publica `SHA256SUMS.txt`; confira a soma antes de instalar. Desconfie de cópias distribuídas em outros lugares: um app que pede login Google é um alvo óbvio para roubo de contas.
