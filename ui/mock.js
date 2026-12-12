// Mocked backend, loaded only when the UI is opened outside Tauri
// (e.g. `npx serve ui`). Lets you review screens and strings without building the app.
// Force a scenario with ?scenario=setup | login_blocked | not_found | auth_invalid in the URL.

export function mockTauri() {
  const scenario = new URLSearchParams(location.search).get("scenario") ?? "";
  const listeners = {};
  let account = scenario === "auth_invalid" ? "teste@gmail.com" : null;
  let cancelled = false;
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const emit = (name, payload) => (listeners[name] ?? []).forEach((cb) => cb({ payload }));
  const fail = (code, detail = "") => Promise.reject({ code, detail });

  const handlers = {
    get_state: () => ({
      settings: { check_updates: true },
      account,
      download_dir: "/home/usuario/Downloads",
      devices_url: "https://myaccount.google.com/device-activity",
      version: "0.1.0",
    }),
    check_apkeep: () =>
      scenario === "setup"
        ? { ok: false, code: "not_found", min_version: "0.17.0", install_url: "https://github.com/EFForg/apkeep#installation" }
        : { ok: true, path: "/usr/local/bin/apkeep", version: "0.17.0", min_version: "0.17.0" },
    pick_apkeep: () => handlers.check_apkeep(),
    parse_input: ({ text }) => {
      const m = text.match(/[?&]id=([\w.]+)/);
      const id = m ? m[1] : text.trim();
      return /^[A-Za-z0-9_]+(\.[A-Za-z0-9_]+)+$/.test(id) ? id : fail("invalid_package_id");
    },
    pick_folder: () => "/home/usuario/APKs",
    save_settings: ({ patch }) => ({ ...patch }),
    login: async ({ email }) => {
      await sleep(1500);
      if (scenario === "login_blocked") return fail("login_blocked");
      account = email;
      return email;
    },
    cancel_login: () => null,
    open_manual_login: () => null,
    manual_login: async ({ email }) => {
      await sleep(600);
      account = email;
      return email;
    },
    logout: () => {
      account = null;
      return "https://myaccount.google.com/device-activity";
    },
    download: async ({ input }) => {
      cancelled = false;
      if (scenario === "auth_invalid" && account) {
        account = null;
        return fail("auth_invalid", "Error: BadAuthentication");
      }
      for (let b = 0; b <= 18; b++) {
        if (cancelled) return fail("cancelled");
        emit("download-progress", { package_id: input, bytes: b * 2_400_000 });
        await sleep(150);
      }
      if (scenario === "not_found") return fail("app_not_found", `${input} could not be downloaded: Item not found.`);
      return {
        package_id: input,
        total_bytes: 43_515_904,
        reveal: `/home/usuario/Downloads/${input}`,
        files: [
          { name: `${input}.apk`, path: `/home/usuario/Downloads/${input}/${input}.apk`, size: 41_000_000 },
          { name: "config.arm64_v8a.apk", path: "/x", size: 2_100_000 },
          { name: "config.pt.apk", path: "/x", size: 415_904 },
        ],
      };
    },
    cancel_download: () => {
      cancelled = true;
    },
    search: async ({ query }) => {
      await sleep(500);
      if (/vazio|empty|none/i.test(query)) return [];
      return [
        { package_id: "com.whatsapp", title: "WhatsApp", developer: "WhatsApp LLC" },
        { package_id: "com.facebook.orca", title: "Messenger", developer: "Meta Platforms, Inc." },
        { package_id: "org.telegram.messenger", title: "Telegram", developer: "Telegram FZ-LLC" },
        { package_id: "com.instagram.android", title: "Instagram", developer: null },
      ];
    },
    reveal: () => null,
    open_link: ({ url }) => window.open(url, "_blank"),
  };

  return {
    core: {
      invoke: async (cmd, args = {}) => {
        const h = handlers[cmd];
        if (!h) throw { code: "internal", detail: `mock: ${cmd}` };
        return h(args);
      },
    },
    event: {
      listen: async (name, cb) => {
        (listeners[name] ??= []).push(cb);
        return () => {};
      },
    },
  };
}
