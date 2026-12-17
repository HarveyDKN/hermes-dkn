# Hermes DKN

Lanzador, instalador y actualizador de escritorio para **Hermes Agent** en Linux. Abre
Hermes en una ventana propia (WebKitGTK), sin consola, y conserva los datos de Hermes en
`~/.hermes`.

**Estado:** versión **0.0.4**. App independiente de DSH DKN: no la requiere y no instala
DSH. La lógica es propia; la interfaz reutiliza la estructura visual de DSH DKN (MIT, mismo
autor).

**Autor:** [HarveyDKN](https://github.com/HarveyDKN) · **Licencia:** MIT (ver `LICENSE`).

## Qué incluye 0.0.4

- Ventana GTK3 + WebKitGTK con interfaz local propia.
- Detección de Hermes Agent, versión y estado del gateway.
- **Abrir Hermes**: ejecuta la webapp oficial, captura el enlace de un solo uso y lo carga
  en el webview.
- **Abrir en el navegador**: pide un enlace fresco de la webapp y lo abre en el navegador
  del sistema (evita reutilizar un ticket caducado).
- **Comprobar actualización** con `hermes update --check`; solo avisa.
- **Actualizar Hermes** con `hermes update --yes --backup --no-gateway-restart`, previo
  punto de restauración (estado + código) y verificación posterior.
- **Volver a la versión anterior** desde el último punto de restauración.
- **Instalar Hermes Agent** con el instalador oficial si no existe.
- **Instalar Hermes DKN** en `~/.local/share/hermes-dkn` con lanzador `.desktop` e icono.
- **Verificar el entorno** de Hermes con `hermes doctor` antes de actualizar; muestra avisos
  no críticos sin bloquear.
- **Comprobar si hay una nueva versión del lanzador** en GitHub, con aviso discreto y
  botón **Actualizar**; la actualización descarga el AppImage, verifica su SHA256, lo instala
  y reinicia.
- Respeta un gateway externo; solo detiene el que arrancó la app.
- Sin autostart ni actualizaciones silenciosas.

## Compilar el binario

Si tienes las devel instaladas (Fedora):

```bash
sudo dnf install gtk3-devel webkit2gtk4.1-devel pkgconf-pkg-config gcc
cargo build --release
./target/release/hermes-dkn
```

Si no las tienes, el script prepara un sysroot local sin tocar el sistema y compila:

```bash
./scripts/build-binary.sh
./target/release/hermes-dkn
```

El script descarga los RPM de devel con `dnf`, los extrae en `.cache/build/sysroot` y usa
ese sysroot para `cargo`. Se puede reutilizar con `SYSROOT=/ruta/al/sysroot` si ya existe.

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

- `dist/Hermes-DKN-0.0.4-x86_64.AppImage`
- `dist/SHA256SUMS`

Normalmente el AppImage se ejecuta directo: FUSE lo monta y lo lanza. En este equipo
FUSE está disponible (`/dev/fuse`, `fusermount3`, `libfuse`), así que no hace falta nada
especial.

`APPIMAGE_EXTRACT_AND_RUN=1` es solo un recurso para equipos sin FUSE: extrae la imagen a
un temporal y la ejecuta sin montarla. Es la misma app, pero arranca más lento:

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./dist/Hermes-DKN-0.0.4-x86_64.AppImage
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

## Cambios de 0.0.4

- Botón **Abrir en el navegador** con enlace fresco de la webapp.
- Verificación del entorno con `hermes doctor`; se muestra en el instalador y actúa de preflight
  antes de actualizar.
- `--check-deps` para diagnóstico sin interfaz.

## Cambios de 0.0.3

- Comprobación remota de la release del lanzador al arrancar, cacheada 24 h.
- Aviso discreto de versión disponible en la tarjeta de Hermes DKN.
- Botón **Actualizar** que descarga, verifica SHA256, instala y reinicia.
- Enlace secundario **Ver release**.
- `--check-launcher` y `--update-launcher` para diagnóstico sin ventana.

## Cambios de 0.0.2

- Corregido el arranque desde el lanzador de aplicaciones: el `.desktop` pasa `--launcher`
  y GTK lo rechazaba antes de abrir la ventana. Ahora el argumento se procesa en la app y
  no llega a `GApplication`.
- La instalación añade `TryExec` al lanzador.
- Interfaz reemplazada por la estructura visual de DSH DKN, con paleta naranja/ámbar de
  Hermes DKN.
- Añadido `--install` para instalar/actualizar Hermes DKN desde terminal sin abrir la UI.

## Pendiente de 0.0.4

- Probar una actualización real de Hermes y un rollback real.
- Probar el instalador oficial de Hermes desde un equipo limpio.
- Probar la webapp de Hermes en WebKitGTK (micrófono, archivos, portapapeles, descargas).
- Probar una actualización real del lanzador desde una release publicada.
- Validar el comportamiento con `webapp.enabled: false` y gateway apagado.

## Autor y licencia

- Autor: [HarveyDKN](https://github.com/HarveyDKN)
- Licencia: MIT; texto completo en [LICENSE](LICENSE).
- Hermes DKN no es un producto oficial de Nous Research. Hermes Agent es un proyecto de
  Nous Research con su propia licencia.
- La interfaz toma la estructura y el estilo de DSH DKN, proyecto del mismo autor también
  publicado bajo MIT, con la paleta de Hermes DKN.
