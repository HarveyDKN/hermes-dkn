# Changelog

## [0.0.6] - 2026-12-17

- Las tarjetas del lanzador abren el instalador en la sección correspondiente.

## [0.0.5] - 2026-12-17

- El chequeo de release del lanzador consulta GitHub al arrancar; ya no se queda 24 h con una versión vieja en caché.

## [0.0.4] - 2026-12-17

- Abrir en el navegador con enlace fresco de la webapp de Hermes.
- Verificación del entorno con `hermes doctor` y `--check-deps`.
- Preflight de dependencias antes de actualizar Hermes.

## [0.0.3] - 2026-12-17

- Comprobación remota de la release del lanzador, cacheada 24 h.
- Aviso discreto de versión disponible y botón **Actualizar**.
- Descarga del AppImage, verificación SHA256, instalación y reinicio.
- Enlace secundario **Ver release**.
- `--check-launcher` y `--update-launcher` sin interfaz.

## [0.0.2] - 2026-12-17

- Corregido el arranque desde el lanzador de aplicaciones: `--launcher` ya no se pasa a
  `GApplication`.
- Añadido `TryExec` al lanzador instalado.
- Nueva interfaz basada en la estructura visual de DSH DKN, con paleta naranja/ámbar.
- Añadido `--install` para instalar o actualizar Hermes DKN sin abrir la ventana.

## [0.0.1] - 2026-12-16

- Primer MVP: lanzar la webapp de Hermes, detectar el agente y el gateway, comprobar
  actualizaciones, actualizar con respaldo, rollback e instalar Hermes DKN.
