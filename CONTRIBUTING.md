# Contribuindo

Obrigado pelo interesse. Algumas regras para manter o projeto simples e seguro.

## Antes de abrir um PR

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p apkdl-core
```

- Regras de negócio ficam em `crates/core` e precisam de testes. O Tauri (`src-tauri`) só orquestra.
- Nada de shell: processos externos são iniciados com lista de argumentos.
- Nenhum token pode chegar a log, mensagem de erro ou área de transferência sem passar por `mask_secrets`.
- Textos novos da interface entram em `ui/i18n.js` em **português e inglês**.

## Nova saída do apkeep

Quando o apkeep mudar uma mensagem de erro:

1. Grave a saída real (com tokens removidos) em `crates/core/tests/fixtures/<caso>.txt`.
2. Se for um caso novo, acrescente-o em `src/bin/fake_apkeep.rs` e em `tests/integration.rs`.
3. Ajuste os padrões em `crates/core/src/errors.rs` até os testes passarem.

## Novo provedor

Implemente o trait `Provider` em `src-tauri/src/provider.rs`. A interface não deve conhecer detalhes da loja.

## Commits e releases

- Commits pequenos e com mensagem descritiva.
- Releases são geradas pela CI a partir de tags `vX.Y.Z`.
