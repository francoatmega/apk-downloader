import { t, setLanguage, applyTranslations, has } from "./i18n.js";

// Outside Tauri (opening ui/index.html in a browser) a mocked backend is used,
// handy for working on the UI without building the app.
const tauri = window.__TAURI__ ?? (await import("./mock.js")).mockTauri();
const invoke = tauri.core.invoke;
const listen = tauri.event.listen;

// Repository queried by the optional new-version check ("owner/repo").
// Empty turns the check off.
const UPDATE_REPO = "";

const $ = (id) => document.getElementById(id);

const state = {
  ui: null, // result of get_state
  packageId: null, // current input, already validated
  pending: null, // download to resume after sign-in
  lastAction: null, // repeated by "Try again"
  lastError: null,
  lastDone: null,
  autoRelogin: false, // reopen sign-in automatically, only once
};

// ---------- utilities ----------

function show(name) {
  document.querySelectorAll(".screen").forEach((s) => (s.hidden = s.id !== `screen-${name}`));
  const screen = $(`screen-${name}`);
  const focusable = screen.querySelector("[autofocus], input:not([type=checkbox]), button.primary, button");
  focusable?.focus();
}

function formatBytes(n) {
  if (!Number.isFinite(n) || n <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  const i = Math.min(Math.floor(Math.log(n) / Math.log(1024)), units.length - 1);
  const v = n / 1024 ** i;
  return `${v.toLocaleString(document.documentElement.lang, { maximumFractionDigits: i ? 1 : 0 })} ${units[i]}`;
}

function errorCode(e) {
  return (e && typeof e === "object" && e.code) || "internal";
}
function errorDetail(e) {
  if (e && typeof e === "object") return e.detail || "";
  return String(e ?? "");
}

function messageFor(code) {
  const key = `err.${code}`;
  return has(key) ? t(key) : t("err.unknown");
}

// ---------- startup ----------

async function refreshState() {
  state.ui = await invoke("get_state");
  $("folder-path").textContent = state.ui.download_dir ?? "—";
  $("folder-path").title = state.ui.download_dir ?? "";
  $("account-email").textContent = state.ui.account ?? t("main.account.none");
}

async function init() {
  wireEvents();
  try {
    state.ui = await invoke("get_state");
  } catch {
    state.ui = { settings: {} };
  }
  setLanguage(state.ui.settings?.language);
  applyTranslations();
  await checkApkeep();
  checkForUpdate();
}

async function checkApkeep() {
  const st = await invoke("check_apkeep");
  if (st.ok) {
    await refreshState();
    show("main");
    return true;
  }
  const msg =
    st.code === "too_old"
      ? t("setup.too_old", { found: st.found_version, min: st.min_version })
      : st.code === "broken"
        ? t("setup.broken")
        : t("setup.not_found");
  $("setup-message").textContent = msg;
  $("setup-path").textContent = st.path ? t("setup.path", { path: st.path }) : "";
  $("setup-install").dataset.url = st.install_url;
  show("setup");
  return false;
}

// ---------- input (RF-01, RF-02) ----------

let parseSeq = 0;
async function validateInput() {
  const text = $("app-input").value;
  const seq = ++parseSeq;
  const fb = $("input-feedback");
  if (!text.trim()) {
    state.packageId = null;
    fb.textContent = "";
    fb.className = "feedback";
    $("download-button").disabled = true;
    return;
  }
  try {
    const pkg = await invoke("parse_input", { text });
    if (seq !== parseSeq) return;
    state.packageId = pkg;
    fb.textContent = t("main.package", { pkg });
    fb.className = "feedback ok";
    $("download-button").disabled = false;
  } catch (e) {
    if (seq !== parseSeq) return;
    state.packageId = null;
    fb.textContent = `${t(`input.${errorCode(e)}`)} ${t("input.example")}`;
    fb.className = "feedback error";
    $("download-button").disabled = true;
  }
}

// ---------- search ----------

let searchSeq = 0;

function clearSearch() {
  const list = $("search-results");
  list.replaceChildren();
  list.hidden = true;
  $("search-status").textContent = "";
  $("search-status").className = "feedback";
}

async function doSearch() {
  const query = $("search-input").value.trim();
  const status = $("search-status");
  if (!query) {
    clearSearch();
    return;
  }
  const seq = ++searchSeq;
  $("search-button").disabled = true;
  status.textContent = t("search.searching");
  status.className = "feedback";
  $("search-results").hidden = true;
  try {
    const results = await invoke("search", { query });
    if (seq !== searchSeq) return;
    renderResults(results, query);
  } catch (e) {
    if (seq !== searchSeq) return;
    const code = errorCode(e);
    status.textContent = code === "too_long" ? t("search.too_long") : messageFor(code);
    status.className = "feedback error";
    $("search-results").hidden = true;
    $("search-results").replaceChildren();
  } finally {
    if (seq === searchSeq) $("search-button").disabled = false;
  }
}

function renderResults(results, query) {
  const status = $("search-status");
  const list = $("search-results");
  if (!results.length) {
    status.textContent = t("search.none", { q: query });
    status.className = "feedback";
    list.hidden = true;
    list.replaceChildren();
    return;
  }
  status.textContent = t("search.count", { count: results.length });
  status.className = "feedback ok";
  // All fields come from Google's HTML (untrusted): only ever set via textContent.
  list.replaceChildren(
    ...results.map((r) => {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "result-item";
      const title = document.createElement("span");
      title.className = "result-title";
      title.textContent = r.title;
      const dev = document.createElement("span");
      dev.className = "result-dev muted";
      dev.textContent = r.developer ?? "";
      const pkg = document.createElement("span");
      pkg.className = "result-pkg muted";
      pkg.textContent = r.package_id;
      btn.append(title, dev, pkg);
      btn.title = r.developer ? `${r.title} — ${r.developer}` : r.title;
      btn.onclick = () => selectResult(r.package_id);
      li.append(btn);
      return li;
    }),
  );
  list.hidden = false;
}

function selectResult(pkg) {
  $("app-input").value = pkg;
  validateInput();
  startDownload(pkg);
}

// ---------- download ----------

async function startDownload(pkg) {
  if (!pkg) return;
  if (!state.ui?.account) {
    state.pending = pkg;
    openLogin();
    return;
  }
  state.pending = null;
  state.lastAction = () => startDownload(pkg);
  $("progress-package").textContent = pkg;
  $("progress-bytes").textContent = t("progress.starting");
  $("progress-cancel").disabled = false;
  show("progress");
  try {
    const res = await invoke("download", { input: pkg });
    showDone(res);
  } catch (e) {
    await handleDownloadError(e, pkg);
  }
}

async function handleDownloadError(e, pkg) {
  const code = errorCode(e);
  if (code === "cancelled") {
    show("main");
    return;
  }
  if (code === "no_session" || code === "auth_invalid") {
    // RF-13: invalid session → new sign-in and automatic resume
    await refreshState();
    state.pending = pkg;
    openLogin(t("login.session_expired"));
    return;
  }
  if (code.startsWith("apkeep_")) {
    await checkApkeep();
    return;
  }
  showError(e);
}

function showDone(res) {
  state.lastDone = res;
  $("done-total").textContent = t("done.total", { count: res.files.length, size: formatBytes(res.total_bytes) });
  const ul = $("done-files");
  ul.replaceChildren(
    ...res.files.map((f) => {
      const li = document.createElement("li");
      const name = document.createElement("span");
      name.className = "mono ellipsis";
      name.textContent = f.name;
      name.title = f.path;
      const size = document.createElement("span");
      size.className = "muted";
      size.textContent = formatBytes(f.size);
      li.append(name, size);
      return li;
    }),
  );
  show("done");
}

// ---------- errors ----------

function showError(e) {
  const code = errorCode(e);
  state.lastError = e;
  $("error-message").textContent = messageFor(code);
  const detail = errorDetail(e);
  $("error-details").textContent = detail || code;
  $("error-details-box").hidden = !detail;
  $("error-copy").textContent = t("error.copy");

  const extra = $("error-extra");
  extra.hidden = true;
  extra.onclick = null;
  if (code === "write") {
    extra.textContent = t("error.other_folder");
    extra.hidden = false;
    extra.onclick = async () => {
      const dir = await invoke("pick_folder");
      if (dir) {
        await refreshState();
        state.lastAction?.();
      }
    };
  } else if (code === "unavailable") {
    extra.textContent = t("error.open_settings");
    extra.hidden = false;
    extra.onclick = openSettings;
  }
  // Retrying makes no sense when the app doesn't exist or is paid.
  $("error-retry").hidden = !state.lastAction || code === "app_not_found" || code === "paid";
  show("error");
}

// ---------- login (RF-04 to RF-07) ----------

function openLogin(notice) {
  const n = $("login-notice");
  n.hidden = !notice;
  n.textContent = notice ?? "";
  $("login-form").hidden = false;
  $("login-waiting").hidden = true;
  $("login-feedback").textContent = "";
  $("login-email").value = $("login-email").value || state.ui?.account || "";
  state.autoRelogin = false;
  show("login");
}

async function afterLogin(email) {
  await refreshState();
  state.ui.account = email;
  if (state.pending) {
    await startDownload(state.pending);
  } else {
    show("main");
  }
}

async function doLogin() {
  const email = $("login-email").value.trim();
  if (!email.includes("@")) {
    $("login-feedback").textContent = t("login.invalid_email");
    $("login-feedback").className = "feedback error";
    return;
  }
  $("login-form").hidden = true;
  $("login-waiting").hidden = false;
  $("login-waiting-text").textContent = t("login.waiting");
  $("login-cancel").focus();
  state.lastAction = () => {
    openLogin();
    doLogin();
  };
  try {
    const acct = await invoke("login", { email, windowTitle: t("login.windowTitle") });
    await afterLogin(acct);
  } catch (e) {
    const code = errorCode(e);
    if (code === "oauth_expired" && !state.autoRelogin) {
      // Error table: reopen sign-in automatically, once.
      state.autoRelogin = true;
      return doLoginAgain();
    }
    if (code === "login_cancelled") {
      openLogin();
      return;
    }
    if (code === "login_blocked" || code === "login_timeout") {
      openManual(messageFor(code));
      return;
    }
    if (code === "invalid_email") {
      openLogin();
      $("login-feedback").textContent = t("login.invalid_email");
      $("login-feedback").className = "feedback error";
      return;
    }
    if (code.startsWith("apkeep_")) {
      await checkApkeep();
      return;
    }
    showError(e);
  }
}

async function doLoginAgain() {
  $("login-form").hidden = true;
  $("login-waiting").hidden = false;
  try {
    const acct = await invoke("login", { email: $("login-email").value.trim(), windowTitle: t("login.windowTitle") });
    await afterLogin(acct);
  } catch (e) {
    const code = errorCode(e);
    if (code === "login_cancelled") return openLogin();
    if (code === "login_blocked" || code === "login_timeout") return openManual(messageFor(code));
    showError(e);
  }
}

function openManual(notice) {
  $("manual-notice").textContent = notice ?? "";
  $("manual-notice").hidden = !notice;
  $("manual-email").value = $("login-email").value || state.ui?.account || "";
  $("manual-cookie").value = "";
  $("manual-feedback").textContent = "";
  show("manual");
}

async function doManualLogin() {
  const email = $("manual-email").value.trim();
  const cookie = $("manual-cookie").value;
  const fb = $("manual-feedback");
  fb.className = "feedback";
  if (!email.includes("@")) {
    fb.textContent = t("login.invalid_email");
    fb.className = "feedback error";
    return;
  }
  if (!cookie.includes("oauth2_4/")) {
    fb.textContent = t("manual.invalid_cookie");
    fb.className = "feedback error";
    return;
  }
  $("manual-submit").disabled = true;
  fb.textContent = t("login.exchanging");
  try {
    const acct = await invoke("manual_login", { email, cookie });
    $("manual-cookie").value = "";
    await afterLogin(acct);
  } catch (e) {
    const code = errorCode(e);
    if (code === "invalid_cookie") {
      fb.textContent = t("manual.invalid_cookie");
      fb.className = "feedback error";
    } else if (code === "invalid_email") {
      fb.textContent = t("login.invalid_email");
      fb.className = "feedback error";
    } else {
      fb.textContent = messageFor(code);
      fb.className = "feedback error";
    }
  } finally {
    $("manual-submit").disabled = false;
  }
}

// ---------- settings ----------

async function openSettings() {
  await refreshState();
  const s = state.ui.settings ?? {};
  $("settings-folder").textContent = state.ui.download_dir ?? "—";
  const st = await invoke("check_apkeep");
  $("settings-apkeep").textContent = st.ok ? `${st.path} (${st.version})` : t("setup.not_found");
  $("settings-device").value = s.device ?? "";
  $("settings-locale").value = s.locale ?? "";
  $("settings-language").value = s.language ?? "";
  $("settings-updates").checked = s.check_updates !== false;
  $("settings-account").textContent = state.ui.account ?? t("main.account.none");
  $("settings-logout").hidden = !state.ui.account;
  $("logged-out").hidden = true;
  $("settings-feedback").textContent = "";
  $("settings-version").textContent = `v${state.ui.version ?? ""}`;
  show("settings");
}

async function saveSettings() {
  const fb = $("settings-feedback");
  try {
    const saved = await invoke("save_settings", {
      patch: {
        device: $("settings-device").value,
        locale: $("settings-locale").value,
        language: $("settings-language").value || null,
        check_updates: $("settings-updates").checked,
      },
    });
    state.ui.settings = saved;
    setLanguage(saved.language);
    applyTranslations();
    await refreshState();
    fb.textContent = t("settings.saved");
    fb.className = "feedback ok";
  } catch (e) {
    fb.textContent = messageFor(errorCode(e));
    fb.className = "feedback error";
  }
}

// ---------- new version (optional) ----------

function newer(a, b) {
  const pa = a.replace(/^v/, "").split(".").map(Number);
  const pb = b.replace(/^v/, "").split(".").map(Number);
  for (let i = 0; i < 3; i++) {
    if ((pa[i] || 0) !== (pb[i] || 0)) return (pa[i] || 0) > (pb[i] || 0);
  }
  return false;
}

async function checkForUpdate() {
  if (!UPDATE_REPO || state.ui?.settings?.check_updates === false || !state.ui?.version) return;
  try {
    const r = await fetch(`https://api.github.com/repos/${UPDATE_REPO}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!r.ok) return;
    const rel = await r.json();
    if (rel.tag_name && newer(rel.tag_name, state.ui.version)) {
      const btn = $("update-link");
      btn.textContent = t("main.update", { v: rel.tag_name });
      btn.dataset.url = rel.html_url;
      $("update-banner").hidden = false;
    }
  } catch {
    /* offline: ignore */
  }
}

// ---------- events ----------

function wireEvents() {
  // setup
  $("setup-install").onclick = (ev) => invoke("open_link", { url: ev.currentTarget.dataset.url });
  $("setup-recheck").onclick = checkApkeep;
  $("setup-pick").onclick = async () => {
    const st = await invoke("pick_apkeep");
    if (st.ok) await checkApkeep();
  };

  // search
  $("search-form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    doSearch();
  });
  $("search-input").addEventListener("search", () => {
    if (!$("search-input").value.trim()) clearSearch();
  });

  // main
  $("app-input").addEventListener("input", validateInput);
  $("app-input").addEventListener("paste", () => setTimeout(validateInput, 0));
  $("download-form").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    await validateInput();
    if (state.packageId) startDownload(state.packageId);
  });
  $("change-folder").onclick = async () => {
    if (await invoke("pick_folder")) await refreshState();
  };
  $("open-settings").onclick = openSettings;
  $("update-link").onclick = (ev) => invoke("open_link", { url: ev.currentTarget.dataset.url });

  // login
  $("login-form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    doLogin();
  });
  $("login-manual").onclick = () => openManual();
  $("login-back").onclick = () => {
    state.pending = null;
    show("main");
  };
  $("login-cancel").onclick = () => invoke("cancel_login");

  // manual
  $("manual-open").onclick = () => invoke("open_manual_login");
  $("manual-form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    doManualLogin();
  });
  $("manual-back").onclick = () => openLogin();

  // progress (RF-10)
  listen("download-progress", (ev) => {
    const bytes = ev.payload?.bytes ?? 0;
    const txt = t("progress.bytes", { size: formatBytes(bytes) });
    $("progress-bytes").textContent = txt;
    document.querySelector(".progress").setAttribute("aria-valuetext", txt);
  });
  $("progress-cancel").onclick = () => {
    $("progress-cancel").disabled = true;
    invoke("cancel_download");
  };

  // done (RF-11)
  $("done-reveal").onclick = () => {
    const target = state.lastDone?.reveal ?? state.lastDone?.files?.[0]?.path;
    if (target) invoke("reveal", { path: target });
  };
  $("done-another").onclick = () => {
    $("app-input").value = "";
    validateInput();
    show("main");
  };

  // error
  $("error-back").onclick = () => show("main");
  $("error-retry").onclick = () => state.lastAction?.();
  $("error-copy").onclick = async () => {
    const e = state.lastError;
    const text = `${errorCode(e)}\n${errorDetail(e)}`; // already masked by the backend
    try {
      await navigator.clipboard.writeText(text);
      $("error-copy").textContent = t("error.copied");
    } catch {
      /* clipboard unavailable */
    }
  };

  // settings
  $("settings-form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    saveSettings();
  });
  $("settings-back").onclick = async () => {
    await refreshState();
    show("main");
  };
  $("settings-folder-change").onclick = async () => {
    const d = await invoke("pick_folder");
    if (d) $("settings-folder").textContent = d;
  };
  $("settings-apkeep-pick").onclick = async () => {
    const st = await invoke("pick_apkeep");
    $("settings-apkeep").textContent = st.ok ? `${st.path} (${st.version})` : t("setup.not_found");
  };
  $("settings-apkeep-reset").onclick = async () => {
    await invoke("save_settings", {
      patch: {
        device: $("settings-device").value,
        locale: $("settings-locale").value,
        language: $("settings-language").value || null,
        check_updates: $("settings-updates").checked,
        reset_apkeep_path: true,
      },
    });
    const st = await invoke("check_apkeep");
    $("settings-apkeep").textContent = st.ok ? `${st.path} (${st.version})` : t("setup.not_found");
  };
  $("settings-logout").onclick = async () => {
    try {
      const devicesUrl = await invoke("logout");
      $("settings-devices").dataset.url = devicesUrl;
      $("logged-out").hidden = false;
      $("settings-logout").hidden = true;
      await refreshState();
      $("settings-account").textContent = t("main.account.none");
    } catch (e) {
      $("settings-feedback").textContent = messageFor(errorCode(e));
      $("settings-feedback").className = "feedback error";
    }
  };
  $("settings-devices").onclick = (ev) => invoke("open_link", { url: ev.currentTarget.dataset.url });

  // Esc returns to the main screen where it makes sense
  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape") return;
    const visible = document.querySelector(".screen:not([hidden])")?.id;
    if (visible === "screen-settings" || visible === "screen-error" || visible === "screen-done") show("main");
  });
}

init();
