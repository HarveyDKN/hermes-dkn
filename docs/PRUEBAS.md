# Pruebas — Hermes DKN

## 1. Pruebas sin ventana

Con binarios falsos de `hermes`, `git` y `curl`; nunca sobre `~/.hermes` real:

- Detección de Hermes instalado/ausente y lectura de versión.
- Parseo de `hermes update --check` y `--plan`.
- Comprobación de versiones de Hermes DKN.
- Permisos del webview: origen de la app y origen de Hermes permitidos; otro localhost
  rechazado.
- Gateway externo: no se marca como propio y no se detiene.
- Gateway propio: se marca como propio; al cerrar se pregunta.
- Punto de restauración: se crea con estado y código; se puede listar y verificar.
- Rollback: restaura estado/código; si falla, no se reporta éxito.
- Configuración: lectura, escritura atómica, migración de versión.
- Instalador/desinstalador: solo toca sus rutas; `~/.hermes` intacto.

## 2. Pruebas manuales (requieren ventana)

1. Instalar Hermes DKN desde AppImage.
2. Instalar Hermes Agent en un equipo sin Hermes.
3. Abrir Hermes con gateway apagado: la app lo arranca y carga la webapp.
4. Abrir Hermes con gateway ya activo: la app lo reutiliza y no lo detiene al cerrar.
5. Cerrado y reabierto: la sesión de Hermes y sus datos siguen ahí.
6. Simular actualización disponible; comprobar que no se aplica sola.
7. Actualizar real; verificar versión y webapp.
8. Fallar una actualización a propósito en una copia; comprobar rollback.
9. Bloquear/desbloquear la sesión y escribir en el webview.
10. Probar micrófono, archivo, portapapeles, notificación y descarga en la webapp.

## 3. Criterios de salida

No se publica una versión si algún selftest falla o si el instalador toca `~/.hermes` fuera
de un comando oficial explícitamente autorizado.
