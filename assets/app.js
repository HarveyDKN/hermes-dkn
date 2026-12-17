const $ = (id) => document.getElementById(id);
const token = new URLSearchParams(location.search).get("t") || "";
let current = null;

async function api(path, payload) {
  const options = { method: payload ? "POST" : "GET", headers: {} };
  if (payload) {
    options.headers["Content-Type"] = "application/json";
    options.body = JSON.stringify(payload);
  }
  const response = await fetch(`/api/${path}?t=${encodeURIComponent(token)}`, options);
  const data = await response.json().catch(() => ({ ok: false, message: "Respuesta inválida del servidor" }));
  if (!response.ok) throw new Error(data.message || `HTTP ${response.status}`);
  return data;
}

function render(status) {
  current = status;
  $("hermes-version").textContent = status.hermes_installed
    ? (status.hermes_version || "instalado")
    : "no instalado";
  $("latest-version").textContent = status.latest_version
    ? status.latest_version
    : (status.update_available ? "disponible" : "—");
  $("gateway-state").textContent = status.gateway_active
    ? (status.gateway_owned ? "activo (lo abrió la app)" : "activo (externo)")
    : "detenido";
  $("app-version").textContent = status.app_version || "—";
  $("launch").disabled = !status.hermes_installed;
  $("check").disabled = !status.hermes_installed;
  $("update").hidden = !status.update_available;
  $("rollback").hidden = !status.restore_available;
  $("install-hermes").hidden = !!status.hermes_installed;
  $("install-app").textContent = status.app_installed ? "Reinstalar Hermes DKN" : "Instalar Hermes DKN";
  $("message").textContent = status.message || "";
}

async function refresh() {
  try {
    const status = await api("status");
    render(status);
    const log = await api("log");
    $("log").textContent = log.log || "";
  } catch (error) {
    $("message").textContent = error.message;
  }
}

async function act(action) {
  const labels = {
    launch: "Preparando Hermes…",
    check: "Comprobando actualización…",
    update: "Actualizando Hermes. No cierres la ventana…",
    rollback: "Restaurando la versión anterior…",
    "install-hermes": "Instalando Hermes Agent. Puede tardar…",
    "install-app": "Instalando Hermes DKN…",
  };
  $("message").textContent = labels[action] || "Trabajando…";
  for (const id of ["launch", "check", "update", "rollback", "install-hermes", "install-app", "refresh"]) {
    $(id).disabled = true;
  }
  try {
    const result = await api("action", { action });
    if (result.url) {
      location.href = result.url;
      return;
    }
    if (result.status) render(result.status);
    $("message").textContent = result.message || (result.ok ? "Listo" : "No se pudo completar");
    if (result.ok) await refresh();
  } catch (error) {
    $("message").textContent = error.message;
  } finally {
    $("refresh").disabled = false;
    if (current) {
      $("launch").disabled = !current.hermes_installed;
      $("check").disabled = !current.hermes_installed;
    }
  }
}

for (const [id, action] of [
  ["launch", "launch"], ["check", "check"], ["update", "update"],
  ["rollback", "rollback"], ["install-hermes", "install-hermes"],
  ["install-app", "install-app"], ["refresh", "refresh"],
]) {
  $(id).addEventListener("click", () => (action === "refresh" ? refresh() : act(action)));
}
refresh();
