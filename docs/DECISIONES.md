# Decisiones — Hermes DKN

| ID | Decisión | Motivo |
|---|---|---|
| D-01 | App y repo separados de DSH DKN; lógica propia. La interfaz reutiliza la estructura visual de DSH DKN (MIT, mismo autor) con permiso | Decisión de DKN; zapatero a su zapato; se evita duplicar la lógica |
| D-02 | Rust + GTK3 + WebKitGTK 4.1, AppImage | Misma familia técnica que DSH DKN, sin Electron; app pequeña y nativa |
| D-03 | La interfaz del agente es la **webapp oficial de Hermes** | No duplicar UI ni lógica de chat; el webview solo la muestra |
| D-04 | Actualizar = comprobar y avisar; aplicar solo con botón | DKN no quiere actualizaciones silenciosas ni sorpresas |
| D-05 | Usar el mecanismo oficial de Hermes (`hermes update`) | Menos fragilidad y menos lógica propia que un git pull casero |
| D-06 | Punto de restauración + rollback | DKN pidió poder volver a la versión anterior si algo sale mal |
| D-07 | Respetar el gateway externo; gestionar solo el propio | El gateway puede servir mensajería; matarlo sería intrusivo |
| D-08 | Sin autostart ni instalación de servicios de arranque | DKN quiere control; el gateway se arranca al invocar la app |
| D-09 | Nombres: `Hermes DKN`, `hermes-dkn`, `~/.local/share/hermes-dkn` | Consistencia con DSH DKN y separación de datos |
| D-10 | DSH DKN se actualiza después, no ahora | DKN lo pidió explícitamente; Hermes DKN es el foco |
| D-11 | Puntos de restauración de Hermes Agent incluyen código, no solo estado | `hermes backup` no incluye el código de `hermes-agent` |
| D-12 | Sin dependencia de DSH DKN ni de DSH | La app se instala sola en cualquier equipo |

## Decisiones pendientes de validación técnica

- Si el rollback de Hermes usa snapshot de código, `hermes import` o ambos.
- Si Hermes DKN instala el agente con el instalador oficial o se limita a detectar/actualizar.
  (La intención es instalador + actualizador + lanzador; el bootstrap oficial se usa como
  fuente.)
- Cómo se comporta el gateway con la webapp en un arranque limpio.
- Si se admite el canal `canary` de Hermes como opción avanzada; el defecto será `stable`.
