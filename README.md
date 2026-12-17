# Hermes DKN

Lanzador, instalador y actualizador de escritorio para **Hermes Agent** en Linux. Abre
Hermes en una ventana propia (WebKitGTK), sin consola, y conserva los datos de Hermes en
`~/.hermes`.

**Estado:** Fase 0 — diseño. **Todavía no hay código.** Este repositorio documenta la
arquitectura, las funcionalidades, los requisitos y el ciclo de actualización antes de
implementar.

## Principios

- **App independiente:** no depende de DSH DKN ni instala DSH. Comparte ideas de arquitectura,
  no código ni binarios.
- **Hermes manda en su casa:** la configuración, las sesiones, las credenciales y el gateway
  viven en `~/.hermes`; Hermes DKN no los reescribe.
- **Actualizar es una decisión del usuario:** se comprueba y se avisa; la actualización se
  aplica solo al pulsar **Actualizar**. Nunca se actualiza en silencio.
- **Reversible:** antes de actualizar el agente se guarda un punto de restauración; la app
  permite volver a la versión anterior.
- **Sin autostart:** no instala ni habilita el gateway como servicio de arranque.
- **Sin consola:** el flujo normal se hace desde la ventana; los logs quedan consultables.

## Decisión de diseño ya tomada

| Tema | Decisión |
|---|---|
| Relación con DSH DKN | App y repo separados; **no se copia código** |
| Stack | Rust + GTK3 + WebKitGTK 4.1 |
| Interfaz de Hermes | La **webapp oficial** de Hermes dentro del webview |
| Actualizaciones | Comprobar y avisar; aplicar solo con confirmación; con rollback |
| Gateway | Respetar el que ya esté corriendo; gestionar solo el que arranque la app |
| Nombre | `Hermes DKN` / `hermes-dkn` |
| Instalación | Instalar/actualizar Hermes DKN y Hermes Agent; lanzar Hermes |

## Documentos

- [Arquitectura](docs/ARQUITECTURA.md)
- [Funcionalidades](docs/FUNCIONALIDADES.md)
- [Requisitos y librerías](docs/REQUISITOS.md)
- [Actualizaciones y rollback](docs/ACTUALIZACIONES.md)
- [Decisiones](docs/DECISIONES.md)
- [Pruebas](docs/PRUEBAS.md)

## Reglas

Las reglas de trabajo del proyecto están en [AGENTS.md](AGENTS.md). La doctrina general del
workspace sigue siendo la de `z-DoctrinaDKN/`.
