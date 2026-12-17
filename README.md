# Hermes DKN

Lanzador, instalador y actualizador de escritorio para **Hermes Agent** en Linux. Abre
Hermes en una ventana propia (WebKitGTK), sin consola, y conserva los datos de Hermes en
`~/.hermes`.

**Estado:** versión **0.0.1** (MVP funcional). App independiente de DSH DKN: no comparte
código, no la requiere y no instala DSH.

## Qué incluye 0.0.1

- Ventana GTK3 + WebKitGTK con interfaz local propia.
- Detección de Hermes Agent, versión y estado del gateway.
- **Abrir Hermes**: ejecuta la webapp oficial, captura el enlace de un solo uso y lo carga
  en el webview.
- **Comprobar actualización** con `hermes update --check`; solo avisa.
- **Actualizar Hermes** con `hermes update --yes --backup --no-gateway-restart`, previo
  punto de restauración (estado + código) y verificación posterior.
- **Volver a la versión anterior** desde el último punto de restauración.
- **Instalar Hermes Agent** con el instalador oficial si no existe.
- **Instalar Hermes DKN** en `~/.local/share/hermes-dkn` con lanzador `.desktop` e icono.
- Respeta un gateway externo; solo detiene el que arrancó la app.
- Sin autostart ni actualizaciones silenciosas.

## Compilar el binario

Requisitos en Fedora:

```bash
sudo dnf install gtk3-devel webkit2gtk4.1-devel pkgconf-pkg-config gcc
```

Luego:

```bash
cargo build --release
./target/release/hermes-dkn
```

Prueba sin ventana:

```bash
./target/release/hermes-dkn --selftest
```

## Compilar el AppImage

Requisitos adicionales: `mksquashfs` y `appimagetool` (el script lo descarga si no lo
encuentra). Si el entorno no permite FUSE, el script usa `--appimage-extract-and-run`.

```bash
./scripts/package-appimage.sh
```

Salida:

- `dist/Hermes-DKN-0.0.1-x86_64.AppImage`
- `dist/SHA256SUMS`

Para ejecutar un AppImage sin FUSE:

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./dist/Hermes-DKN-0.0.1-x86_64.AppImage
```

Para usar un `appimagetool` ya instalado:

```bash
APPIMAGETOOL=/ruta/a/appimagetool ./scripts/package-appimage.sh
```

## Decisiones de diseño

- **App y repo separados** de DSH DKN; no se copia código de ese proyecto.
- La interfaz del agente es la **webapp oficial de Hermes**; no se duplica su UI.
- Actualizar es una decisión del usuario; la comprobación es de solo lectura.
- El punto de restauración incluye el estado de Hermes y un snapshot de
  `~/.hermes/hermes-agent`; `hermes backup` por sí solo no incluye el código.
- `~/.hermes` no se borra ni se reescribe fuera de los comandos oficiales.
- Sin autostart; un gateway externo no se detiene al cerrar la app.

## Documentos

- [Arquitectura](docs/ARQUITECTURA.md)
- [Funcionalidades](docs/FUNCIONALIDADES.md)
- [Requisitos y librerías](docs/REQUISITOS.md)
- [Actualizaciones y rollback](docs/ACTUALIZACIONES.md)
- [Decisiones](docs/DECISIONES.md)
- [Pruebas](docs/PRUEBAS.md)

## Pendiente de 0.0.1

- Probar una actualización real de Hermes y un rollback real.
- Probar el instalador oficial de Hermes desde un equipo limpio.
- Probar la webapp de Hermes en WebKitGTK (micrófono, archivos, portapapeles, descargas).
- Comprobación de releases de la propia app; por ahora se actualiza reinstalando el nuevo
  AppImage con **Instalar Hermes DKN**.
- Validar el comportamiento con `webapp.enabled: false` y gateway apagado.

Las reglas de trabajo están en [AGENTS.md](AGENTS.md). La doctrina general sigue siendo
`../z-DoctrinaDKN/`.
