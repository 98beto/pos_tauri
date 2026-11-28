# Linea POS v0.3.1

## Corrección

- Linux: en un equipo con Linux Mint, al abrir la ventana **Nuevo producto** la
  aplicación se congelaba por completo y había que cerrarla y volver a abrirla.
  La causa no se pudo reproducir fuera de ese equipo: los datos, la base y la
  lógica de la aplicación responden con normalidad, y todo apunta al motor de
  la ventana (WebKitGTK) con ciertos controladores de video.
  - Las ventanas modales ya no difuminan el fondo; se usa un oscurecido simple.
  - Se retiraron los estilos de foco basados en `:has()` en Productos y Punto de
    venta, y los campos numéricos del producto pasan a ser campos de texto con
    validación, sin cambiar lo que se puede capturar.
  - En Linux la aplicación arranca con `WEBKIT_DISABLE_COMPOSITING_MODE=1`
    (composición por software). Si se define esa variable al abrir la
    aplicación, se respeta el valor indicado.
- Una prueba automática impide volver a usar esos estilos en la interfaz.

No hay cambios de esquema: la base sigue en la versión 16 y no se migra.
