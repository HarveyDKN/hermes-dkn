# Requisitos — Hermes DKN

## 1. Entorno

- Linux de escritorio con GTK3 y WebKitGTK 4.1; Fedora 44 es el objetivo principal.
- Wayland o X11. La app no exige Electron ni un navegador externo.
- Arquitectura x86_64 para el primer AppImage.
- Conexión a Internet para instalar/actualizar Hermes y para comprobar releases.
- La app no necesita `root`; si faltan bibliotecas del sistema, el instalador muestra el
  comando de la distro y lo abre en una terminal, como DSH DKN.

## 2. Dependencias del sistema

Para ejecutar Hermes DKN:

- WebKitGTK 4.1 y GTK3 (runtime).
- `git` para el agente y para comprobar su instalación.
- `curl` para descargas/comprobaciones de red.
- `systemd` de usuario si Hermes usa su gateway como servicio; la app no lo instala por su
  cuenta.

Para compilar Hermes DKN:

- Rust estable (edición 2021; `rust-version` mínimo a fijar en `Cargo.toml`).
- `gtk3-devel`, `webkit2gtk4.1-devel`, `pkgconf-pkg-config`, `gcc`, `gcc-c++`, `mksquashfs`.
- `appimagetool` para el AppImage, igual que en DSH DKN.

Para instalar/usar Hermes Agent:

- Los requisitos oficiales de Hermes los resuelve su instalador: Python 3.14, Node/pnpm,
  `uv`, `ripgrep`, FFmpeg y utilidades de Git. Hermes DKN **no reimplementa** ese bootstrap.

## 3. Librerías Rust previstas

| Crate | Uso |
|---|---|
| `gtk = "0.18"` | Ventana, barra de título, iconos y eventos |
| `webkit2gtk = { version = "2.0", features = ["v2_40"] }` | Webview y permisos |
| `serde` + `serde_json` | Configuración, estado y respuesta de la UI |
| `tiny_http = "0.12"` | Servidor HTTP local de la UI |
| `libc = "0.2"` | Señales y control de procesos |
| `cairo-rs = { version = "0.18", features = ["png"] }` | Iconos/capturas si se necesitan |

Se valorará `semver` para comparar versiones si no basta con el parseo de la CLI de Hermes.
No se añaden frameworks de UI web: la interfaz de la app será HTML/CSS/JS local, sin
dependencias externas.

## 4. Datos y compatibilidad

- `~/.hermes` es el hogar de Hermes; la app lo lee y lo usa a través de su CLI, pero **nunca
  lo borra**.
- Los datos de Hermes DKN viven en `~/.local/share/hermes-dkn` y
  `~/.config/hermes-dkn`, separados de los de Hermes.
- Cambiar de versión no debe cambiar el `HERMES_HOME` ni el `DSH_HOME` de nadie.
- El formato de la configuración de la app tendrá versión y migración explícita.

## 5. Requisitos no funcionales

- **Seguridad:** token por sesión, `Host` validado, CSP, permisos de webview acotados; nunca
  comandos arbitrarios desde la UI; nada de credenciales en el repo.
- **Reversibilidad:** toda escritura destructiva se hace sobre copia/estado nuevo y se
  verifica; actualización con punto de restauración.
- **Respeto:** no tocar `~/.hermes` fuera de los comandos oficiales; no matar el gateway que
  ya existía; no instalar autostart.
- **Mensaje claro:** estados de error visibles, sin dejar al usuario en un estado ambiguo.
- **Independencia:** hermética respecto de DSH/DSH DKN. El AppImage se instala solo.
- **Doctrina:** cumplir `z-DoctrinaDKN`, especialmente: un solo origen de verdad, reserva
  antes de lo destructivo, sin copia de código entre proyectos, sin publicar sin autorización.
- **Pruebas:** todo flujo crítico tiene un selftest sin ventana con binarios falsos y una
  prueba manual documentada.

## 6. Criterios de aceptación de la app

1. Se instala desde un AppImage en una máquina sin DSH DKN/DSH.
2. Detecta un Hermes Agent ya instalado y muestra su versión.
3. Si no hay Hermes, ofrece instalarlo con el instalador oficial y muestra progreso/log.
4. Abre la webapp de Hermes en una ventana propia sin terminal.
5. Comprueba actualizaciones sin instalar nada.
6. Solo actualiza con confirmación y deja un punto de restauración.
7. Si la actualización falla, puede volver a la versión anterior y verificarla.
8. No detiene un gateway externo y no deja un gateway propio huérfano sin avisar.
9. No toca `~/.hermes` salvo por los comandos oficiales y la restauración pedida.
10. No contiene código copiado de DSH DKN.

## 7. Pendiente de validar antes de implementar

- Comportamiento exacto del instalador oficial de Hermes en un equipo limpio.
- Flags y semántica de `hermes update --backup --yes --no-gateway-restart`.
- Tamaño de un snapshot de `~/.hermes/hermes-agent` (el home completo de Hermes ocupa
  actualmente ~3,8 GB en este equipo) y retención.
- Compatibilidad de la webapp de Hermes en WebKitGTK; se sabe que `RTCPeerConnection` no está
  expuesto en la versión actual (`getUserMedia`/`MediaRecorder` sí están).
- Mecánica de enlace de un solo uso y vida del gateway entre aperturas.
