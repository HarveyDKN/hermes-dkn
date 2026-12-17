# Arquitectura — Hermes DKN

## 1. Objetivo

Una app de escritorio que instala, actualiza y abre **Hermes Agent** sin consola ni
dependencia de DSH DKN. Hermes sigue siendo el dueño de su configuración y de su webapp.

## 2. Restricciones

- Linux de escritorio; Fedora 44 como objetivo principal, Wayland o X11.
- **Rust + GTK3 + WebKitGTK 4.1**, AppImage de un solo archivo ejecutable.
- Independiente de DSH DKN: no se comparte código ni se requiere DSH instalado.
- Hermes Agent se instala y actualiza con sus mecanismos oficiales; no se reimplementa.
- Los datos de Hermes (`~/.hermes`) no se borran ni se reescriben fuera de los comandos
  oficiales.
- Sin consola en el flujo normal; sin autostart; sin actualizaciones silenciosas.

## 3. Componentes

```
┌──────────────────────────── Hermes DKN (Rust) ───────────────────────────┐
│  GTK3 + WebKitGTK 4.1: ventana, barra de título, webview y permisos     │
│                                                                         │
│  Servidor HTTP local (token de sesión, Host validado, CSP)              │
│  └─ UI: inicio, instalador, centro de actualizaciones, estado y logs    │
│                                                                         │
│  Núcleo (state)                                                         │
│   ├─ paths y configuración XDG                                          │
│   ├─ detector de Hermes y de sus versiones                              │
│   ├─ ciclo de vida del gateway y de la webapp                           │
│   ├─ instalador/actualizador/rollback del agente                        │
│   ├─ instalador/actualizador de Hermes DKN                              │
│   └─ registro de operaciones y estados                                 │
│                                                                         │
│  Adaptador Hermes (CLI oficial)                                         │
│   ├─ hermes --version / update --check / --plan                        │
│   ├─ hermes backup / import / update                                    │
│   └─ hermes webapp / gateway status                                     │
└─────────────────────────────────────────────────────────────────────────┘
```

No hay un módulo compartido con DSH DKN. Las ideas de arquitectura son similares, el código
es nuevo.

## 4. Rutas

| Datos | Ruta por defecto |
|---|---|
| Instalación de la app | `~/.local/share/hermes-dkn/` |
| Binario instalado | `~/.local/share/hermes-dkn/hermes-dkn` |
| Configuración de la app | `~/.config/hermes-dkn/config.json` |
| Estado y logs | `~/.local/state/hermes-dkn/` |
| Caché | `~/.cache/hermes-dkn/` |
| Puntos de restauración | `~/.local/share/hermes-dkn/restore/` |
| Datos de Hermes | `~/.hermes/` (por defecto; nunca se borra) |
| Código de Hermes | `~/.hermes/hermes-agent/` |
| Gateway de Hermes | `~/.config/systemd/user/hermes-gateway.service` (solo lectura) |

`HERMES_HOME` se respeta si está definido; la app no lo cambia sin confirmación explícita.

## 5. Modos y estados

La app tiene dos modos de ventana:

- **Instalador**: instalar/actualizar Hermes DKN y Hermes Agent; detectar el entorno.
- **Lanzador**: estado de Hermes, botón **Abrir Hermes**, aviso de actualización y centro de
  actualizaciones.

Estados relevantes:

| Estado | Significado |
|---|---|
| `Hermes ausente` | No se encontró el agente; ofrecer instalarlo |
| `Hermes instalado` | Hay una instalación válida y una versión conocida |
| `Actualización disponible` | Hay una versión más nueva; no se ha descargado nada |
| `Actualizando` | Operación en curso con log; se puede cancelar si es seguro |
| `Actualización fallida` | Se conserva el error, la versión anterior y el punto de restauración |
| `Rollback disponible` | Hay una versión anterior guardada y verificada |
| `Gateway externo` | El gateway ya estaba corriendo antes de abrir la app; la app no lo posee |
| `Gateway propio` | La app lo arrancó; puede ofrecer detenerlo al salir |
| `Webapp lista` | El enlace de un solo uso se cargó en el webview |

## 6. Arranque de Hermes

1. Detectar `hermes` (binario y versión) y el estado del gateway.
2. Si el gateway ya está corriendo, **no se detiene al salir**.
3. Si no está corriendo, la app arranca `hermes webapp --no-open`, marca el gateway como
   propio y captura el enlace de un solo uso que imprime.
4. El enlace dura 60 s; se carga en el webview de inmediato. Si caduca, la app pide uno nuevo.
5. El webview muestra la webapp oficial de Hermes; la app no duplica su interfaz.
6. Al cerrar la app: si el gateway era externo, se deja; si lo arrancó la app, se pregunta si
   se detiene. Nunca se mata un gateway que la app no arrancó.

## 7. Actualización

La actualización del agente es una operación aparte de la actualización de Hermes DKN.

### 7.1 Comprobar

- Mostrar versión instalada, versión disponible, canal y si es pre-release.
- Por defecto: Hermes Agent usa el canal **stable**; Hermes DKN usa sus releases.
- La comprobación es de solo lectura. No se descarga, no se instala, no se reinicia nada.
- El usuario decide: **Actualizar** o **Dejar como está**.

### 7.2 Aplicar al agente

1. Pedir confirmación y mostrar el plan (versión, cambio, tamaño aproximado).
2. Crear punto de restauración: copia del estado de Hermes y snapshot del código/entorno de
   `~/.hermes/hermes-agent`; conservar la ruta y el commit actual.
3. Detener el gateway si es propio; no tocar uno externo.
4. Invocar el actualizador oficial de Hermes (`hermes update`) con respaldo y sin reiniciar
   servicios fuera del control de la app.
5. Verificar `hermes --version`, la ejecución del gateway y la webapp.
6. Registrar el resultado. Si falla, ofrecer **Volver a la versión anterior**.

### 7.3 Rollback

- Restaurar estado de Hermes (`hermes import`) y código/entorno desde el snapshot.
- Detener el gateway antes de restaurar.
- Verificar la versión restaurada y el arranque; si falla, conservar el punto de restauración
  y mostrar la ruta.
- La app self-update guarda el binario anterior y permite volver a él.

### 7.4 DSH DKN (futuro, fuera de este proyecto)

DSH DKN tendrá su propio actualizador del agente DSH (última release/tag oficial y compilación
local, con staging y rollback). Se anotó como tarea aparte y **no se toca mientras se
trabaja en Hermes DKN**.

## 8. Seguridad

- El servidor local de Hermes DKN usa puerto aleatorio en `127.0.0.1`, token por sesión,
  validación de `Host` y CSP.
- Los permisos del webview se conceden solo al origen de la app y al origen de la webapp de
  Hermes; no a cualquier `localhost`.
- La UI no envía comandos arbitrarios: el núcleo construye las operaciones con rutas y
  argumentos fijos; el texto libre se valida.
- No se guardan claves de proveedores ni credenciales de Hermes en la configuración de la app.
- Las actualizaciones solo aceptan las fuentes oficiales y se muestran antes de aplicarlas.
- Los logs pueden contener datos de error; no se envían fuera del equipo.

## 9. Pruebas y observabilidad

- `selftest` sin ventana para: rutas XDG, detección, parseo de versiones, plan de
  actualización, política de gateway, allowlist de permisos y restauración de estado.
- Pruebas con binarios falsos de `hermes`, `git` y `curl` para no tocar una instalación real.
- Pruebas manuales con app real: instalar, abrir, actualizar, cancelar, simular fallo y
  rollback; probar gateway externo y gateway propio.
- Toda operación larga escribe log y estado consultable desde la UI.

## 10. Deuda y validaciones pendientes

- Validar los flags exactos de `hermes update` (`--backup`, `--yes`, `--no-gateway-restart`)
  y probar un rollback real en una copia.
- Medir el tamaño del snapshot de `~/.hermes/hermes-agent` y decidir retención.
- Probar la webapp de Hermes en WebKitGTK; ya se sabe que `RTCPeerConnection` no está
  expuesto en esta versión, aunque `getUserMedia`/`MediaRecorder` pueden servir para voz.
- Decidir si Hermes DKN instala dependencias del agente con el instalador oficial o ofrece
  solo detección si ya existe.
