# APK Downloader

App desktop que baixa o APK original de um app **gratuito** da Play Store em três passos: colar a URL, entrar numa conta Google e salvar o arquivo. Sem terminal, sem DevTools, sem copiar tokens.

> **Aviso.** Baixar APKs por esta via viola os termos de serviço da Play Store, e o Google pode suspender a conta usada. **Use uma conta Google descartável.** O app baixa apenas apps gratuitos, direto dos servidores do Google, com a conta do próprio usuário, e não hospeda nem redistribui APKs.

<!-- Capturas de tela: docs/screenshots/*.png -->

## Como funciona

1. Você cola a URL (`https://play.google.com/store/apps/details?id=...`) ou o package id.
2. Na primeira vez, o app abre a página de login do Google numa janela própria. Você entra normalmente; a senha é digitada só na página do Google.
3. Ao fim do login, o app lê o cookie `oauth_token` pela API nativa do webview, troca-o pelo token AAS com o `apkeep` e guarda o token no cofre de senhas do sistema (Keychain, Credential Manager ou Secret Service).
4. O download roda com o `apkeep` (fonte `google-play`, incluindo split APKs) para a pasta escolhida.

Se o Google recusar o login na janela do app, o **modo manual guiado** abre a mesma página no seu navegador e pede só o valor do cookie. A troca pelo token continua automática.

## Pré-requisito: apkeep

O app usa o [apkeep](https://github.com/EFForg/apkeep) **0.17.0 ou mais novo**.

| Sistema | Instalação |
|---|---|
| Qualquer um, com Rust | `cargo install apkeep` |
| macOS / Linux, com Homebrew | `brew install apkeep` |
| Windows / macOS / Linux | baixe o binário em [Releases do apkeep](https://github.com/EFForg/apkeep/releases) e coloque-o no PATH, ou aponte o caminho em *Configurações → apkeep* |

O app procura o `apkeep` no PATH, em `~/.cargo/bin`, `/opt/homebrew/bin`, `/usr/local/bin` e no caminho configurado.

## Desenvolvimento

Requisitos: Rust estável, Node 18+ e as [dependências de sistema do Tauri 2](https://tauri.app/start/prerequisites/) (no Linux: `libwebkit2gtk-4.1-dev`, `libsecret-1-dev` e afins).

```bash
npm install
npm run dev          # app em modo desenvolvimento
npm run build        # instaladores em target/release/bundle
cargo test -p apkdl-core   # testes do núcleo (unitários + integração com apkeep falso)
npm run ui           # só a interface, no navegador, com backend simulado
```

Com `npm run ui`, acrescente `?scenario=setup`, `login_blocked`, `not_found` ou `auth_invalid` à URL para ver as telas de cada situação.

### Estrutura

```
crates/core/          núcleo em Rust puro, sem dependências externas
  src/input.rs        URL/package id → package id (RF-01, RF-02)
  src/apkeep.rs       detecção e versão, troca do token, download (RF-03, RF-06, RF-08, RF-10)
  src/errors.rs       classificação dos erros do apkeep
  src/mask.rs         mascaramento de tokens
  src/ini.rs          .ini temporário (permissão 0600, apagado ao fim)
  src/process.rs      executor: lista de argumentos, nunca shell; cancelamento
  src/domains.rs      domínios permitidos na janela de login
  src/bin/fake_apkeep.rs + tests/   apkeep falso e testes com saídas gravadas
src-tauri/            app Tauri 2
  src/login.rs        janela de login e captura do cookie (RF-05)
  src/vault.rs        cofre de credenciais do sistema (RF-07, RF-12)
  src/provider.rs     contrato de provedor (Google Play hoje; App Store depois)
  src/commands.rs     comandos chamados pela interface
ui/                   HTML/CSS/JS sem bundler, pt e en (i18n.js)
```

### O que falta validar no protótipo

Itens que a especificação deixa para o protótipo e que o código já isola num único lugar:

- **Login nos três webviews** (WebView2, WKWebView, WebKitGTK) e leitura do `oauth_token` pela API de cookies → `src-tauri/src/login.rs`. A página de bloqueio do Google é detectada em `crates/core/src/domains.rs::is_blocked_page`.
- **Versão mínima do apkeep** → `MIN_VERSION` em `crates/core/src/apkeep.rs`.
- **Textos de erro reais do apkeep** → os trechos em `crates/core/src/errors.rs` são um ponto de partida. Capture as saídas reais, grave-as em `crates/core/tests/fixtures/` e ajuste os padrões até os testes passarem.
- **Progresso**: o apkeep não emite progresso interpretável, então o app mostra uma barra indeterminada com o tamanho já gravado em disco.

## Segurança e privacidade

- A senha nunca passa pelo app; nenhum script é injetado na página do Google.
- O token AAS fica só no cofre do sistema; as configurações (`settings.json`) nunca contêm credenciais.
- No download, as credenciais vão num `.ini` temporário com permissão só do usuário, apagado ao fim (inclusive em erro ou cancelamento), e não como argumento de linha de comando.
- Tokens são mascarados antes de aparecer em qualquer mensagem.
- A janela de login só navega em domínios do Google e mostra o endereço atual no título.
- Sem telemetria nem servidor do projeto. A checagem de nova versão no GitHub é opcional (`UPDATE_REPO` em `ui/app.js`; vazio desliga).
- **Sair da conta** apaga o token, limpa os cookies e mostra o link para revogar o dispositivo na conta Google.

Veja [SECURITY.md](SECURITY.md) para relatar falhas.

## Licença

MIT. Veja [LICENSE](LICENSE).
