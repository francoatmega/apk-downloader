// UI strings. For a new language, copy the "en" block, translate it, and
// add the code to SUPPORTED.
export const SUPPORTED = ["pt", "en"];

export const STRINGS = {
  pt: {
    "app.title": "APK Downloader",
    "common.back": "Voltar",
    "common.cancel": "Cancelar",
    "common.save": "Salvar",
    "common.settings": "Configurações",

    "setup.title": "Falta o apkeep",
    "setup.not_found": "O app usa o apkeep para baixar da Play Store, e ele não foi encontrado neste computador.",
    "setup.too_old": "O apkeep encontrado é a versão {found}. É preciso a {min} ou mais nova.",
    "setup.broken": "O apkeep foi encontrado, mas não respondeu como esperado.",
    "setup.install": "Como instalar o apkeep",
    "setup.recheck": "Verificar novamente",
    "setup.pick": "Escolher o executável…",
    "setup.path": "Caminho: {path}",

    "main.input.label": "URL da Play Store ou package id",
    "main.input.placeholder": "https://play.google.com/store/apps/details?id=…",
    "main.package": "Pacote: {pkg}",
    "main.folder": "Salvar em",
    "main.folder.change": "Trocar",
    "main.account": "Conta",
    "main.account.none": "nenhuma conectada",
    "main.download": "Baixar",
    "main.update": "Nova versão disponível: {v}",

    "search.label": "Buscar apps na Play Store",
    "search.placeholder": "Nome do app. Ex.: whatsapp",
    "search.button": "Buscar",
    "search.or": "ou cole um link / package id",
    "search.searching": "Buscando…",
    "search.none": "Nenhum app encontrado para “{q}”.",
    "search.count": "{count} resultado(s). Toque em um para baixar.",
    "search.too_long": "Busca muito longa.",

    "input.empty": "",
    "input.not_play_url": "Esse endereço não é de um app da Play Store.",
    "input.missing_id": "A URL não traz o parâmetro id=.",
    "input.invalid_package_id": "Package id inválido.",
    "input.example": "Exemplo: co.allos.customer.cariri",

    "login.title": "Entrar com o Google",
    "login.warning.title": "Use uma conta descartável",
    "login.warning.body": "Baixar APKs assim viola os termos da Play Store e o Google pode suspender a conta usada. Crie uma conta Google só para isto. Sua senha é digitada apenas na página do Google; o app guarda somente um token, no cofre de senhas do sistema.",
    "login.email": "E-mail da conta",
    "login.submit": "Entrar com o Google",
    "login.manual": "Usar o modo manual",
    "login.waiting": "Conclua o login na janela do Google. Ela fecha sozinha ao terminar.",
    "login.exchanging": "Conectando a conta…",
    "login.windowTitle": "Login do Google",
    "login.session_expired": "A sessão expirou. Entre novamente para continuar o download.",
    "login.invalid_email": "Informe um e-mail válido.",

    "manual.title": "Modo manual",
    "manual.intro": "O Google não permitiu o login na janela do app. Faça o login no seu navegador e cole aqui o valor de um cookie.",
    "manual.step1": "Clique em “Abrir página de login” e entre com a conta.",
    "manual.step2": "Aceite os termos na página final (ela pode ficar parada, é normal).",
    "manual.step3": "Abra as ferramentas do desenvolvedor (F12 ou ⌥⌘I) → Aplicativo/Armazenamento → Cookies → accounts.google.com.",
    "manual.step4": "Copie o valor do cookie oauth_token (começa com oauth2_4/) e cole abaixo. Ele vale poucos minutos.",
    "manual.open": "Abrir página de login",
    "manual.cookie": "Valor do cookie oauth_token",
    "manual.submit": "Continuar",
    "manual.invalid_cookie": "Não encontrei um valor que comece com oauth2_4/.",

    "progress.title": "Baixando",
    "progress.bytes": "{size} gravados",
    "progress.starting": "Iniciando…",

    "done.title": "Concluído",
    "done.total": "{count} arquivo(s), {size}",
    "done.reveal": "Mostrar na pasta",
    "done.another": "Baixar outro",

    "error.title": "Não deu certo",
    "error.details": "Detalhes técnicos",
    "error.retry": "Tentar novamente",
    "error.copy": "Copiar detalhes",
    "error.copied": "Copiado",
    "error.other_folder": "Escolher outra pasta",
    "error.open_settings": "Abrir configurações",
    "err.oauth_expired": "O login expirou antes de concluir. Tente entrar de novo.",
    "err.auth_invalid": "A sessão da conta não vale mais. Entre novamente.",
    "err.app_not_found": "Esse app não existe ou foi removido da Play Store.",
    "err.unavailable": "O app não está disponível para o dispositivo ou a região usados. Tente outro perfil de dispositivo ou localidade nas configurações.",
    "err.paid": "Apps pagos não são suportados.",
    "err.network": "Falha de conexão. Verifique a internet e tente novamente.",
    "err.write": "Não foi possível gravar na pasta escolhida (sem permissão ou disco cheio). Escolha outra pasta.",
    "err.rate_limited": "O Google limitou as requisições. Aguarde alguns minutos e tente de novo.",
    "err.spawn": "Não foi possível executar o apkeep.",
    "err.login_blocked": "O Google recusou o login na janela do app.",
    "err.login_timeout": "O login não foi concluído a tempo.",
    "err.login_webview": "Não foi possível abrir a janela de login.",
    "err.vault": "Não foi possível acessar o cofre de senhas do sistema.",
    "err.download_busy": "Já existe um download em andamento.",
    "err.login_busy": "Já existe um login em andamento.",
    "err.invalid_option": "Perfil de dispositivo e localidade aceitam só letras, números, _ - e ponto.",
    "err.unknown": "O apkeep devolveu um erro que o app não reconhece.",
    "err.internal": "Erro interno do app.",

    "settings.title": "Configurações",
    "settings.folder": "Pasta padrão",
    "settings.apkeep": "apkeep",
    "settings.apkeep.pick": "Escolher…",
    "settings.apkeep.reset": "Usar o do PATH",
    "settings.device": "Perfil de dispositivo",
    "settings.device.hint": "Opcional. Ex.: px_9a. Vazio usa o padrão do apkeep.",
    "settings.locale": "Localidade",
    "settings.locale.hint": "Opcional. Ex.: pt_BR.",
    "settings.language": "Idioma",
    "settings.language.system": "Seguir o sistema",
    "settings.updates": "Avisar quando houver nova versão (consulta o GitHub)",
    "settings.account": "Conta",
    "settings.logout": "Sair da conta",
    "settings.logged_out": "Sessão apagada deste computador. Para revogar o acesso também no Google, remova o dispositivo na sua conta:",
    "settings.devices": "Abrir dispositivos da conta Google",
    "settings.saved": "Salvo",
    "settings.about": "Baixa apenas apps gratuitos, direto dos servidores do Google, com a sua conta. Este app não hospeda nem redistribui APKs.",
  },

  en: {
    "app.title": "APK Downloader",
    "common.back": "Back",
    "common.cancel": "Cancel",
    "common.save": "Save",
    "common.settings": "Settings",

    "setup.title": "apkeep is missing",
    "setup.not_found": "This app uses apkeep to download from the Play Store, and it was not found on this computer.",
    "setup.too_old": "The apkeep found is version {found}. Version {min} or newer is required.",
    "setup.broken": "apkeep was found but did not respond as expected.",
    "setup.install": "How to install apkeep",
    "setup.recheck": "Check again",
    "setup.pick": "Choose executable…",
    "setup.path": "Path: {path}",

    "main.input.label": "Play Store URL or package id",
    "main.input.placeholder": "https://play.google.com/store/apps/details?id=…",
    "main.package": "Package: {pkg}",
    "main.folder": "Save to",
    "main.folder.change": "Change",
    "main.account": "Account",
    "main.account.none": "none connected",
    "main.download": "Download",
    "main.update": "New version available: {v}",

    "search.label": "Search apps on the Play Store",
    "search.placeholder": "App name. E.g. whatsapp",
    "search.button": "Search",
    "search.or": "or paste a link / package id",
    "search.searching": "Searching…",
    "search.none": "No apps found for “{q}”.",
    "search.count": "{count} result(s). Tap one to download.",
    "search.too_long": "Search is too long.",

    "input.empty": "",
    "input.not_play_url": "This address is not a Play Store app.",
    "input.missing_id": "The URL has no id= parameter.",
    "input.invalid_package_id": "Invalid package id.",
    "input.example": "Example: co.allos.customer.cariri",

    "login.title": "Sign in with Google",
    "login.warning.title": "Use a throwaway account",
    "login.warning.body": "Downloading APKs this way violates the Play Store terms, and Google may suspend the account used. Create a Google account just for this. Your password is typed only on Google's page; the app stores only a token, in the system password vault.",
    "login.email": "Account email",
    "login.submit": "Sign in with Google",
    "login.manual": "Use manual mode",
    "login.waiting": "Finish signing in on the Google window. It closes by itself when done.",
    "login.exchanging": "Connecting the account…",
    "login.windowTitle": "Google sign-in",
    "login.session_expired": "Your session expired. Sign in again to continue the download.",
    "login.invalid_email": "Enter a valid email.",

    "manual.title": "Manual mode",
    "manual.intro": "Google did not allow signing in from the app window. Sign in with your browser and paste a cookie value here.",
    "manual.step1": "Click “Open sign-in page” and sign in.",
    "manual.step2": "Accept the terms on the last page (it may look stuck; that is expected).",
    "manual.step3": "Open developer tools (F12 or ⌥⌘I) → Application/Storage → Cookies → accounts.google.com.",
    "manual.step4": "Copy the value of the oauth_token cookie (starts with oauth2_4/) and paste it below. It is valid for a few minutes.",
    "manual.open": "Open sign-in page",
    "manual.cookie": "oauth_token cookie value",
    "manual.submit": "Continue",
    "manual.invalid_cookie": "No value starting with oauth2_4/ was found.",

    "progress.title": "Downloading",
    "progress.bytes": "{size} written",
    "progress.starting": "Starting…",

    "done.title": "Done",
    "done.total": "{count} file(s), {size}",
    "done.reveal": "Show in folder",
    "done.another": "Download another",

    "error.title": "That didn't work",
    "error.details": "Technical details",
    "error.retry": "Try again",
    "error.copy": "Copy details",
    "error.copied": "Copied",
    "error.other_folder": "Choose another folder",
    "error.open_settings": "Open settings",
    "err.oauth_expired": "Sign-in expired before finishing. Try signing in again.",
    "err.auth_invalid": "The account session is no longer valid. Sign in again.",
    "err.app_not_found": "This app does not exist or was removed from the Play Store.",
    "err.unavailable": "The app is not available for the device or region used. Try another device profile or locale in settings.",
    "err.paid": "Paid apps are not supported.",
    "err.network": "Connection failed. Check your internet and try again.",
    "err.write": "Could not write to the chosen folder (no permission or disk full). Choose another folder.",
    "err.rate_limited": "Google is rate-limiting requests. Wait a few minutes and try again.",
    "err.spawn": "Could not run apkeep.",
    "err.login_blocked": "Google refused the sign-in in the app window.",
    "err.login_timeout": "Sign-in was not completed in time.",
    "err.login_webview": "Could not open the sign-in window.",
    "err.vault": "Could not access the system password vault.",
    "err.download_busy": "A download is already in progress.",
    "err.login_busy": "A sign-in is already in progress.",
    "err.invalid_option": "Device profile and locale accept only letters, digits, _ - and dot.",
    "err.unknown": "apkeep returned an error the app does not recognize.",
    "err.internal": "Internal app error.",

    "settings.title": "Settings",
    "settings.folder": "Default folder",
    "settings.apkeep": "apkeep",
    "settings.apkeep.pick": "Choose…",
    "settings.apkeep.reset": "Use the one in PATH",
    "settings.device": "Device profile",
    "settings.device.hint": "Optional. E.g. px_9a. Empty uses apkeep's default.",
    "settings.locale": "Locale",
    "settings.locale.hint": "Optional. E.g. en_US.",
    "settings.language": "Language",
    "settings.language.system": "Follow the system",
    "settings.updates": "Tell me about new versions (checks GitHub)",
    "settings.account": "Account",
    "settings.logout": "Sign out",
    "settings.logged_out": "Session removed from this computer. To also revoke access on Google, remove the device from your account:",
    "settings.devices": "Open Google account devices",
    "settings.saved": "Saved",
    "settings.about": "Downloads only free apps, straight from Google's servers, with your own account. This app does not host or redistribute APKs.",
  },
};

let current = "en";

export function setLanguage(pref) {
  const sys = (navigator.language || "en").slice(0, 2).toLowerCase();
  const lang = pref && SUPPORTED.includes(pref) ? pref : sys;
  current = SUPPORTED.includes(lang) ? lang : "en";
  document.documentElement.lang = current === "pt" ? "pt-BR" : current;
  return current;
}

export function t(key, vars = {}) {
  const s = STRINGS[current][key] ?? STRINGS.en[key] ?? key;
  return s.replace(/\{(\w+)\}/g, (_, k) => (k in vars ? String(vars[k]) : `{${k}}`));
}

export function has(key) {
  return key in STRINGS[current] || key in STRINGS.en;
}

/** Fills every element that has data-i18n / data-i18n-placeholder / data-i18n-aria. */
export function applyTranslations(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));
  root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => (el.placeholder = t(el.dataset.i18nPlaceholder)));
  root.querySelectorAll("[data-i18n-aria]").forEach((el) => el.setAttribute("aria-label", t(el.dataset.i18nAria)));
  document.title = t("app.title");
}
