# APK Downloader

A desktop app that downloads the original APK of a **free** Play Store app in three steps: paste the URL, sign in to a Google account, and save the file. No terminal, no DevTools, no copying tokens around.

> **Warning.** Downloading APKs this way violates the Play Store terms of service, and Google may suspend the account used. **Use a throwaway Google account.** The app only downloads free apps, straight from Google's servers, using the user's own account, and it does not host or redistribute APKs.

<!-- Screenshots: docs/screenshots/*.png -->

## Why this exists

This project is **not** meant to replace [apkeep](https://github.com/EFForg/apkeep). apkeep does all the real work here, and it is an excellent tool. The goal is only to **reduce friction**: getting an APK with apkeep today means installing a CLI, finding the `oauth_token` cookie in the browser's DevTools, exchanging it for an AAS token, and writing the right command line. APK Downloader wraps those steps in a small GUI so anyone can download an APK with a few clicks.

## Why use it instead of an APK mirror

APK mirror sites are handy, but they have real limits. The most popular ones are [APKMirror](https://www.apkmirror.com), [APKPure](https://apkpure.com), [Aptoide](https://aptoide.com), [Uptodown](https://uptodown.com), and the web "APK downloader" services such as [Evozi](https://apps.evozi.com/apk-downloader/). Common problems with them:

- **Missing apps.** Mirrors host what they choose to, or what someone uploaded. Niche, regional, enterprise, beta, or newly published apps are often not there at all.
- **Outdated versions.** A new release may take hours or days to appear, and some versions never show up.
- **Region and device restrictions.** Apps that are geo-locked or limited to certain devices usually can't be mirrored.
- **Trust.** You are trusting a third party to have kept the original file untouched. Reputable mirrors verify signatures, but many smaller ones don't, and repackaged APKs with malware are a known problem.
- **Proprietary bundles.** Split APKs often come as `.xapk` or `.apkm` files that need the mirror's own installer app.
- **Broken web downloaders.** Services that fetch from Google Play on your behalf break every time Google changes its protocol, are rate-limited, or shut down. Many of them no longer work.

APK Downloader avoids these problems because it fetches the file **straight from Google Play, with your own account**, through apkeep:

- any free app your account can see is available, in its latest version, as soon as it is published;
- the APK is the original one Google serves, signed by the developer, with no middleman;
- split APKs come as the original files Google delivers;
- nothing depends on a third-party server staying online.

## How it works

1. You paste the URL (`https://play.google.com/store/apps/details?id=...`) or the package id.
2. The first time, the app opens the Google sign-in page in its own window. You sign in as usual; your password is typed only into Google's page.
3. When sign-in finishes, the app reads the `oauth_token` cookie through the webview's native API, exchanges it for an AAS token with `apkeep`, and stores the token in the system credential store (Keychain, Credential Manager, or Secret Service).
4. The download runs with `apkeep` (source `google-play`, including split APKs) into the folder you choose.

If Google rejects the sign-in inside the app window, the **guided manual mode** opens the same page in your browser and asks only for the cookie value. The token exchange stays automatic.

## Prerequisite: apkeep

The app uses [apkeep](https://github.com/EFForg/apkeep) **0.17.0 or newer**.

| System | Installation |
|---|---|
| Any, with Rust | `cargo install apkeep` |
| macOS / Linux, with Homebrew | `brew install apkeep` |
| Windows / macOS / Linux | download the binary from [apkeep Releases](https://github.com/EFForg/apkeep/releases) and put it on your PATH, or point to it in *Settings → apkeep* |

The app looks for `apkeep` on the PATH, in `~/.cargo/bin`, `/opt/homebrew/bin`, `/usr/local/bin`, and at the configured path.

## Coming soon

More features are on the way. Ideas on the roadmap:

- Batch downloads (several package ids at once).
- Choosing a specific app version or architecture.
- Download history with quick "open folder" and "download again".
- Merging split APKs into a single installable file.
- More stores through the `Provider` contract (App Store support is already planned in `src-tauri/src/provider.rs`).

Suggestions are welcome. Open an issue.

## Development

Requirements: stable Rust, Node 18+, and the [Tauri 2 system dependencies](https://tauri.app/start/prerequisites/) (on Linux: `libwebkit2gtk-4.1-dev`, `libsecret-1-dev`, and friends).

```bash
npm install
npm run dev          # app in development mode
npm run build        # installers in target/release/bundle
cargo test -p apkdl-core   # core tests (unit + integration with a fake apkeep)
npm run ui           # UI only, in the browser, with a mocked backend
```

With `npm run ui`, append `?scenario=setup`, `login_blocked`, `not_found`, or `auth_invalid` to the URL to see the screen for each situation.

### Layout

```
crates/core/          pure Rust core, no external dependencies
  src/input.rs        URL/package id → package id (RF-01, RF-02)
  src/apkeep.rs       detection and version, token exchange, download (RF-03, RF-06, RF-08, RF-10)
  src/errors.rs       classification of apkeep errors
  src/mask.rs         token masking
  src/ini.rs          temporary .ini (mode 0600, deleted at the end)
  src/process.rs      runner: argument list, never a shell; cancellation
  src/domains.rs      domains allowed in the sign-in window
  src/bin/fake_apkeep.rs + tests/   fake apkeep and tests with recorded outputs
src-tauri/            Tauri 2 app
  src/login.rs        sign-in window and cookie capture (RF-05)
  src/vault.rs        system credential store (RF-07, RF-12)
  src/provider.rs     provider contract (Google Play today; App Store later)
  src/commands.rs     commands called by the UI
ui/                   HTML/CSS/JS without a bundler, pt and en (i18n.js)
```

### Still to validate in the prototype

Items the spec leaves for the prototype, each already isolated in a single place in the code:

- **Sign-in on the three webviews** (WebView2, WKWebView, WebKitGTK) and reading `oauth_token` through the cookie API → `src-tauri/src/login.rs`. Google's block page is detected in `crates/core/src/domains.rs::is_blocked_page`.
- **Minimum apkeep version** → `MIN_VERSION` in `crates/core/src/apkeep.rs`.
- **Real apkeep error messages** → the snippets in `crates/core/src/errors.rs` are a starting point. Capture the real outputs, save them in `crates/core/tests/fixtures/`, and adjust the patterns until the tests pass.
- **Progress**: apkeep emits no parseable progress, so the app shows an indeterminate bar with the size already written to disk.

## Security and privacy

- Your password never goes through the app; no script is injected into Google's page.
- The AAS token lives only in the system credential store; the settings file (`settings.json`) never contains credentials.
- During a download, credentials go into a temporary `.ini` readable only by the user and deleted at the end (including on error or cancellation), never as a command-line argument.
- Tokens are masked before they show up in any message.
- The sign-in window only navigates Google domains and shows the current address in its title.
- No telemetry and no project server. The GitHub new-version check is optional (`UPDATE_REPO` in `ui/app.js`; empty turns it off).
- **Sign out** deletes the token, clears the cookies, and shows the link to revoke the device in your Google account.

See [SECURITY.md](SECURITY.md) to report vulnerabilities.

## License

MIT. See [LICENSE](LICENSE).
