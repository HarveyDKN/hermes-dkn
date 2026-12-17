# Actualizaciones y rollback — Hermes DKN

## 1. Política

- **Comprobar y avisar.** La app consulta si hay una versión nueva y la muestra.
- **No autoactualizar.** Nada se descarga ni se instala hasta que el usuario pulsa
  **Actualizar**.
- **No actualizar en silencio.** Toda operación muestra versión, fuente y plan.
- **Reversible.** Antes de actualizar el agente se guarda un punto de restauración; la app
  guarda la versión anterior de sí misma.
- **Sesiones primero.** `~/.hermes` se conserva. Si algo falla, el punto de restauración y
  los logs quedan disponibles.

## 2. Fuentes oficiales (estado del 16/12/2026)

| Agente | Repo oficial | Última versión observada | Cómo se actualiza |
|---|---|---|---|
| Hermes Agent | `NousResearch/hermes-agent` | `v1.0.6` | `hermes update` (git + dependencias) |
| DSH | `deepseek-ai/deepseek-harness` | `v0.3.0-rc.3` (pre-release) | checkout del tag + build local (tarea futura de DSH DKN) |
| Hermes DKN | `HarveyDKN/hermes-dkn` | — | release/AppImage de la propia app |

**Detalle importante:** las releases de Hermes no adjuntan binarios; son tags/source. Para
Hermes se usa `hermes update`; para DSH se usará checkout del tag oficial y compilación local.
No se descargan ejecutables de terceros.

## 3. Comprobar Hermes Agent

1. Leer la versión/commit instalados (`hermes --version` e `install-stamp.json`).
2. Ejecutar la comprobación oficial de Hermes (`hermes update --check` y, para diagnóstico,
   `hermes update --plan`); son de solo lectura.
3. Complementar con la release estable más reciente de GitHub para mostrar nombre/fecha.
4. Mostrar: instalado, disponible, canal (`stable` por defecto), pre-release sí/no y botón
   **Actualizar** o **Estás al día**.
5. No descargar ni modificar nada en este paso.

## 4. Aplicar actualización de Hermes Agent

1. Confirmación explícita del usuario; mostrar plan y espacio estimado.
2. Registro del commit y versión actuales.
3. Punto de restauración:
   - estado: `hermes backup` (o el respaldo de `hermes update --backup`);
   - código/entorno: snapshot versionado de `~/.hermes/hermes-agent` (validar tamaño y
     retención antes de implementar).
4. Detener el gateway solo si la app es dueña de él; un gateway externo se respeta.
5. Ejecutar el actualizador oficial de Hermes con respaldo (`hermes update --backup --yes`,
   sin reiniciar el gateway desde Hermes si la app lo va a gestionar).
6. Verificar: `hermes --version`, arranque de gateway/webapp y una consulta mínima.
7. Si falla: conservar logs y punto de restauración, ofrecer **Volver a la versión anterior**.
8. Si se completa: actualizar el estado; no borrar el punto de restauración hasta que el
   usuario lo decida o venza la retención.

## 5. Rollback de Hermes Agent

1. Detener el gateway (solo si es propio; si es externo, pedir al usuario que lo detenga).
2. Restaurar el estado con `hermes import` y el código/entorno desde el snapshot.
3. Verificar `hermes --version` y el arranque de la webapp.
4. Si la restauración falla, no ocultar el error: mostrar la ruta del punto de restauración
   y los logs.

**Criterio de aceptación:** un update fallido se puede revertir y la versión restaurada
responde; no se declara éxito sin verificar.

## 6. Hermes DKN (la propia app)

- Comprueba sus releases en GitHub; muestra instalada/disponible.
- Descarga el AppImage nuevo solo con confirmación.
- Antes de reemplazar, guarda el binario actual como versión anterior.
- Ofrece **Volver a la versión anterior** de la app.
- No se instala un servicio de arranque.

## 7. DSH DKN (fuera de alcance ahora)

Se anotó para más tarde. El contrato será el mismo: última release/tag oficial, compilación
local, staging, verificación y rollback. **No se toca DSH DKN mientras se implementa Hermes
DKN.** El `master` y las pre-releases de DSH se considerarán cuando llegue esa tarea.

## 8. Riesgos y validaciones

- `hermes update` puede cambiar dependencias y el gateway; hay que probar actualización y
  rollback en una copia antes de publicar.
- `hermes backup` **excluye el código** de `hermes-agent`; por eso el punto de restauración
  de código es responsabilidad de esta app (o de un snapshot equivalente).
- El tamaño de `~/.hermes` es ~3,8 GB en este equipo; hay que medir y definir retención.
- Los enlaces de un solo uso de la webapp duran 60 s; la actualización no debe invalidarlos
  sin regenerar.
- El gateway puede ser externo; la app nunca debe matar procesos ajenos.
