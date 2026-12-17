# Funcionalidades — Hermes DKN

Cada función tiene un criterio de aceptación observable. La app no implementa una función
sin prueba y sin actualización de estos documentos.

## 1. Instalador de Hermes DKN

| ID | Función | Criterio de aceptación |
|---|---|---|
| F-01 | Instalar Hermes DKN | Copia el binario, crea el `.desktop` y los iconos; aparece en el lanzador |
| F-02 | Detectar instalación existente | Muestra versión instalada y ofrece actualizar/reinstalar/desinstalar |
| F-03 | Actualizar Hermes DKN | Solo con confirmación; guarda el binario anterior para volver a él |
| F-04 | Desinstalar Hermes DKN | Borra solo sus archivos; **no toca `~/.hermes`** |

## 2. Instalador del agente Hermes

| ID | Función | Criterio de aceptación |
|---|---|---|
| F-05 | Detectar Hermes Agent | Encuentra binario, versión, ruta de instalación y estado del gateway |
| F-06 | Instalar Hermes Agent | Ejecuta el instalador oficial con progreso y log; no pide `sudo` si el instalador oficial no lo pide |
| F-07 | Instalación repetida | Si Hermes ya existe, no lo sobrescribe sin confirmación explícita |
| F-08 | Preservar datos | Instalar/actualizar no borra `~/.hermes`; las sesiones y credenciales siguen ahí |
| F-09 | Fallo de instalación | Deja el log, no deja una instalación a medias sin aviso y permite reintentar |

## 3. Lanzador

| ID | Función | Criterio de aceptación |
|---|---|---|
| F-10 | Abrir Hermes | Botón grande; arranca lo necesario y carga la webapp de Hermes en el webview |
| F-11 | Gateway externo | Si ya estaba corriendo, se usa y **no se detiene** al cerrar la app |
| F-12 | Gateway propio | Si lo arrancó la app, al cerrar se pregunta si se detiene |
| F-13 | Enlace de un solo uso | Se captura y se carga antes de que caduque; si caduca, se solicita otro |
| F-14 | Sin consola | El usuario no necesita ejecutar comandos para el flujo normal |
| F-15 | Estado visible | Muestra Hermes instalado, versión, gateway y actualización disponible |
| F-16 | Logs | El usuario puede ver el registro de la última operación sin abrir una terminal |

## 4. Actualizaciones

| ID | Función | Criterio de aceptación |
|---|---|---|
| F-17 | Comprobar Hermes Agent | Consulta solo lectura; muestra instalada y disponible; no descarga ni instala |
| F-18 | Avisar, no obligar | Si hay actualización, se avisa; el usuario puede seguir sin actualizar |
| F-19 | Actualizar Hermes Agent | Solo con confirmación; respaldo previo; verificación posterior |
| F-20 | Volver a la versión anterior | Restaura estado y código del punto de restauración; verifica la versión restaurada |
| F-21 | Fallo de actualización | Conserva el punto de restauración, muestra el error y no deja el agente en estado dudoso |
| F-22 | Comprobar Hermes DKN | Comprueba releases de la propia app |
| F-23 | Actualizar Hermes DKN | Solo con confirmación; conserva el binario anterior |
| F-24 | Volver a Hermes DKN anterior | Permite lanzar el binario anterior guardado |

## 5. Seguridad y convivencia

| ID | Función | Criterio de aceptación |
|---|---|---|
| F-25 | Permisos acotados | El webview solo obtiene permisos para el origen de la app y el de Hermes |
| F-26 | Sin autostart | No instala ni habilita unidades systemd de arranque |
| F-27 | Sin dependencia de DSH | La app funciona en un equipo sin DSH DKN ni DSH |
| F-28 | Sin copia de código | El repositorio no contiene código fuente copiado de DSH DKN |
| F-29 | Sin secretos en la app | La configuración de Hermes DKN no guarda claves de proveedores |

## 6. Fuera de alcance (por ahora)

- Configurar proveedores/modelos de Hermes: se hace en la webapp de Hermes.
- Configurar Telegram/Discord/WhatsApp/Slack: se hace en Hermes.
- Escribir una interfaz de chat propia.
- Instalar o actualizar DSH/DSH DKN.
- Autoactualización o autoarranque.
- Sincronizar datos entre equipos.
