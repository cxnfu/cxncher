# Changelog

## 1.0.4 — 2026-12-22

- Corrección: el ajuste de ray tracing guardado se respeta al lanzar
  el juego; antes el lanzador lo restablecía siempre a hardware.
## 1.0.3 — 2026-12-21

- Corrección: la ventana ya no se puede maximizar por ningún camino;
  el botón de maximizar desaparece de la barra de título.

## 1.0.2 — 2026-12-21

- La ventana del lanzador queda de tamaño fijo: se ajusta a la pantalla
  al abrir y ya no se puede redimensionar.

## 1.0.1 — 2026-12-21

- Enlaces sociales siempre visibles: fila de botones de cristal al pie
  de la barra lateral con los perfiles de cxnfu en Instagram, YouTube,
  GitHub, Fluxer y Discord.

## 1.0.0 — 2026-12-19

- Primera versión de cxncher: lanzador de escritorio y núcleo de ejecución
  propios, desarrollados desde cero como proyecto personal de cxnfu.
- Perfiles de GPU con FSR por niveles de calidad y generación de fotogramas
  configurable.
- Reemplazo de shaders por hash.
- Runtimes opcionales verificados por SHA-256 y firma del editor, servidos
  desde el espejo propio `cxnfu/cxncher-runtimes`.
- Sello de compilación `CXNFU-BUILD-ID` en los binarios.
