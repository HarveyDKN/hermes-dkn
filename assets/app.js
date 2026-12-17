const $ = (id) => document.getElementById(id);
const TOKEN = new URLSearchParams(location.search).get("t") || "";
let status = null;
let currentView = "launcher";
let logVisible = false;

async function api(path, payload) {
  const options = { method: payload ? "POST" : "GET", headers: {} };
  if (payload) {
    options.headers["Content-Type"] = "application/json";
    options.body = JSON.stringify(payload);
  }
  const response = await fetch(`/api/${path}?t=${encodeURIComponent(TOKEN)}`, options);
  const data = await response.json().catch(() => ({ ok: false, message: "Respuesta inválida del servidor" }));
  if (!response.ok) throw new Error(data.message || `HTTP ${response.status}`);
  return data;
}

function setDot(id, kind) {
  const dot = $(id);
  if (dot) dot.className = `dot${kind ? " " + kind : ""}`;
}

function toast(message, kind = "info") {
  const element = $("toast");
  element.textContent = message;
  element.className = `toast show${kind === "error" ? " error" : kind === "success" ? " success" : ""}`;
  clearTimeout(window.__toastTimer);
  window.__toastTimer = setTimeout(() => {
    element.className = "toast";
  }, 4600);
}

function setLog(text) {
  const value = text && text.trim() ? text : "Sin actividad todavía.";
  $("log-output").textContent = value;
  $("log-output-installer").textContent = value;
}

function render(s) {
  status = s;
  const installed = !!s.hermes_installed;
  $("brand-sub").textContent = installed
    ? `Hermes Agent ${s.hermes_version || ""}`.trim()
    : "Hermes Agent no instalado";
  $("version-pill").textContent = `v${s.app_version || "0.0.2"}`;
  $("footer-version").textContent = `v${s.app_version || "0.0.2"}`;

  $("btn-launch").hidden = !installed;
  $("btn-launch").disabled = !installed;
  $("btn-launch-install").hidden = installed;
  $("btn-open-browser").hidden = !installed;
  $("btn-stop").hidden = !s.gateway_owned;

  $("card-hermes").textContent = installed ? (s.hermes_version || "instalado") : "No instalado";
  $("card-hermes-meta").textContent = installed
    ? "Hermes Agent en este equipo"
    : "Puedes instalarlo desde el instalador";

  setDot("dot-update", s.update_available ? "warn" : s.latest_version ? "ok" : "");
  $("text-update").textContent = s.update_available
    ? `v${s.latest_version || "nueva"} disponible`
    : s.latest_version
      ? `v${s.latest_version}`
      : "Sin comprobar";
  $("card-update-meta").textContent = s.update_available
    ? "Pulsa Actualizar en el instalador"
    : "La comprobación es de solo lectura";

  setDot("dot-gateway", s.gateway_active ? (s.gateway_owned ? "warn" : "ok") : "");
  $("text-gateway").textContent = s.gateway_active
    ? (s.gateway_owned ? "Activo (lo abrió la app)" : "Activo (externo)")
    : "Detenido";
  $("card-gateway-meta").textContent = s.gateway_active
    ? (s.gateway_owned ? "Se detendrá al cerrar la app" : "La app no lo detendrá al cerrar")
    : "Hermes lo arranca al abrirse";


  const message = s.message || "Listo.";
  $("launch-status").textContent = message;
  $("launch-status").className = `launch-status${
    /fall[oó]|error|no se pudo|no está/i.test(message) ? " bad" : /listo|instalad|actualizad|al día/i.test(message) ? " ok" : ""
  }`;

  const appVersion = s.installed_version || s.app_version;
  $("card-app").textContent = s.app_installed ? `Instalada v${appVersion}` : "No instalada";
  $("card-app-meta").textContent = s.launcher_update_available
    ? `v${s.launcher_latest} disponible`
    : "Aplicación de escritorio";
  $("installer-dot").className = `dot ${s.launcher_update_available ? "warn" : s.app_installed ? "ok" : "warn"}`;
  $("installer-text").textContent = s.launcher_update_available
    ? "Actualización disponible"
    : s.app_installed ? "Hermes DKN instalado" : "Hermes DKN no instalado";
  $("installer-sub").textContent = s.app_installed
    ? (s.launcher_update_available
        ? `Instalada v${appVersion} · disponible v${s.launcher_latest}`
        : "Icono, lanzador y ventana propia ya están en tu sistema.")
    : "Instálalo para abrirlo desde el lanzador de aplicaciones.";
  $("btn-install-label").textContent = s.launcher_update_available
    ? "Actualizar Hermes DKN"
    : s.app_installed ? "Reinstalar Hermes DKN" : "Instalar Hermes DKN";
  $("btn-release").hidden = !s.launcher_update_available;

  $("agent-pill").textContent = installed ? `v${s.hermes_version || "instalado"}` : "No instalado";
  $("agent-hint").textContent = installed
    ? "Hermes Agent está disponible. Comprobar actualización solo consulta; actualizar crea un punto de restauración antes de tocar nada."
    : "Hermes Agent todavía no está en este equipo. Puedes instalarlo con su instalador oficial.";
  $("dependencies-hint").textContent = s.dependencies_message || "Entorno de Hermes: sin verificar.";
  $("dependencies-hint").className = "hint " + (s.dependencies_ok === true ? "ok" : s.dependencies_ok === false ? "bad" : "");
  $("btn-install-hermes").hidden = installed;
  $("btn-check").disabled = !installed;
  $("btn-update").hidden = !s.update_available;
  $("btn-rollback").hidden = !s.restore_available;
  $("data-status").textContent = s.restore_available
    ? "Hay un punto de restauración disponible para volver a la versión anterior."
    : "No hay puntos de restauración guardados.";
}

function setView(next) {
  currentView = next;
  $("view-launcher").hidden = next !== "launcher";
  $("view-installer").hidden = next !== "installer";
  $("switch-view").textContent = next === "launcher" ? "Instalador" : "Lanzador";
}

function lock(locked) {
  document.querySelectorAll("button").forEach((button) => {
    if (!button.hidden) button.disabled = locked;
  });
}

function setBusy(button, busy) {
  if (!button) return;
  button.classList.toggle("busy", busy);
  const spinner = button.querySelector(".spinner");
  if (spinner) spinner.style.display = busy ? "inline-block" : "none";
  const icon = button.querySelector("svg.icon");
  if (icon) icon.style.display = busy ? "none" : "";
}

async function refresh(silent = true) {
  try {
    const next = await api("status");
    render(next);
    const log = await api("log");
    setLog(log.log);
  } catch (error) {
    if (!silent) toast(error.message, "error");
  }
}

async function act(action, options = {}) {
  if (options.confirmText && !window.confirm(options.confirmText)) return;
  const button = options.button || null;
  setBusy(button, true);
  lock(true);
  try {
    const result = await api("action", { action });
    if (result.url) {
      location.href = result.url;
      return;
    }
    if (result.status) render(result.status);
    if (result.message) toast(result.message, result.ok ? "success" : "error");
    await refresh();
  } catch (error) {
    toast(error.message, "error");
  } finally {
    setBusy(button, false);
    lock(false);
    if (status) render(status);
  }
}

async function copyLog() {
  const text = $("log-output").textContent || "";
  try {
    await navigator.clipboard.writeText(text);
    toast("Registro copiado.", "success");
  } catch (_) {
    const area = document.createElement("textarea");
    area.value = text;
    document.body.appendChild(area);
    area.select();
    document.execCommand("copy");
    area.remove();
    toast("Registro copiado.", "success");
  }
}

$("btn-launch").addEventListener("click", () => act("launch", { button: $("btn-launch") }));
$("btn-stop").addEventListener("click", () => act("stop", { button: $("btn-stop") }));
$("btn-open-browser").addEventListener("click", () => act("open-browser", { button: $("btn-open-browser") }));
$("btn-launch-install").addEventListener("click", () =>
  act("install-hermes", {
    button: $("btn-launch-install"),
    confirmText: "¿Instalar Hermes Agent con su instalador oficial? Puede tardar unos minutos.",
  })
);
$("btn-install-hermes").addEventListener("click", () =>
  act("install-hermes", {
    button: $("btn-install-hermes"),
    confirmText: "¿Instalar Hermes Agent con su instalador oficial? Puede tardar unos minutos.",
  })
);
$("btn-check").addEventListener("click", () => act("check", { button: $("btn-check") }));
$("btn-update").addEventListener("click", () =>
  act("update", {
    button: $("btn-update"),
    confirmText: "¿Actualizar Hermes Agent? Se guardará un punto de restauración antes de actualizar.",
  })
);
$("btn-rollback").addEventListener("click", () =>
  act("rollback", {
    button: $("btn-rollback"),
    confirmText: "¿Volver a la versión anterior de Hermes Agent? Se restaurará el último punto de restauración.",
  })
);
$("btn-install").addEventListener("click", () => {
  const action = status && status.launcher_update_available ? "update-launcher" : "install-app";
  act(action, { button: $("btn-install") });
});
$("btn-release").addEventListener("click", () => act("open-release", { button: $("btn-release") }));
$("switch-view").addEventListener("click", () => setView(currentView === "launcher" ? "installer" : "launcher"));
$("toggle-log").addEventListener("click", () => {
  logVisible = !logVisible;
  $("log-output").hidden = !logVisible;
  $("toggle-log").textContent = logVisible ? "Ocultar" : "Ver";
});
$("toggle-log-installer").addEventListener("click", () => {
  logVisible = !logVisible;
  $("log-output-installer").hidden = !logVisible;
  $("toggle-log-installer").textContent = logVisible ? "Ocultar" : "Ver";
  $("log-output").hidden = !logVisible;
  $("toggle-log").textContent = logVisible ? "Ocultar" : "Ver";
});
$("copy-log").addEventListener("click", copyLog);
$("copy-log-installer").addEventListener("click", copyLog);

async function pollLauncher() {
  if (!status || status.launcher_checked) return;
  try {
    const next = await api("update");
    render(next);
    if (!next.launcher_checked) setTimeout(pollLauncher, 2000);
  } catch (_) {
    setTimeout(pollLauncher, 3000);
  }
}

document.querySelectorAll("#view-launcher .card[data-goto]").forEach((card) => {
  const go = () => {
    setView("installer");
    const target = document.getElementById(card.dataset.goto);
    if (target) setTimeout(() => target.scrollIntoView({ behavior: "smooth", block: "center" }), 80);
  };
  card.addEventListener("click", go);
  card.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") { event.preventDefault(); go(); }
  });
});

setView("launcher");
refresh().then(() => {
  if (status && !status.launcher_checked) setTimeout(pollLauncher, 1500);
});
