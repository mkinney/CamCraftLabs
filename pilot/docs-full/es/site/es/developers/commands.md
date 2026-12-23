+++
title = "Comandos y deshacer"
description = "Cada cambio en el documento es un comando que se puede deshacer."
weight = 2
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Todo es un comando

Un cambio en el documento nunca es una escritura directa de un campo desde la UI. Es un **comando**: un valor que sabe cómo aplicarse al mundo ECS y cómo invertirse exactamente.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

El historial (`History` en `crates/app/src/commands/mod.rs`) es una pila lineal de deshacer/rehacer con los comandos ejecutados, y es la única fuente de verdad sobre lo que pueden hacer deshacer (Ctrl+Z, Cmd+Z en macOS) y rehacer (Ctrl+Y, Cmd+Y en macOS). Al ejecutar un comando nuevo se vacía la pila de rehacer. El historial también registra la profundidad en el último guardado, de modo que, al deshacer hasta el punto guardado, el documento vuelve a quedar sin cambios pendientes.

Ejemplos: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. El estado efímero de la vista (paso del cursor, cámara, vistas previas de arrastre, posición de reproducción de la simulación) es de modo inmediato y no se puede deshacer.

## Validar al construir

Un comando comprueba sus datos de entrada cuando se construye, no cuando se ejecuta. Una pieza en bruto mal definida, un nombre de amarre vacío o un cambio que no modifica nada se rechazan con un `CommandError` que indica cuál es el problema, de modo que los datos erróneos nunca entran en el historial, y `apply` / `invert` son escrituras simples que no pueden fallar a medias.

## Los comandos incluyen una herramienta MCP

`camcraft-cli mcp` ejecuta un servidor de Model Context Protocol que permite a un agente de IA manejar CamCraft; sus herramientas (en `crates/app/src/mcp/`) llaman a los mismos comandos que se pueden deshacer y que usa la interfaz gráfica. Cómo ejecutarlo y usarlo se explica en la [guía de agentes de IA (MCP)](@/guide/automate/mcp.md). Un pull request que añade un comando visible para el usuario también añade su herramienta MCP, o registra una issue de seguimiento para ella.

## Al eliminar se libera todo

Al eliminar una entidad se liberan todos los recursos asociados a ella, por ejemplo, las retículas de la trayectoria de la herramienta y del material restante que están en caché de una operación de mecanizado eliminada. Una fuga se trata como un error crítico.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
