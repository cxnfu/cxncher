# Changelog

## 1.0.5 — 2026-12-24

- El modo Series S se juega siempre sin ray tracing; Series X, siempre con él.
- Corrección (AMD): cuelgues de la GPU (`DXGI_ERROR_DEVICE_HUNG`) por leer
  datos de impacto cuando el rayo no tocó nada, en 13 shaders.
- Corrección (AMD): sin ray tracing la imagen ya no sale quemada;
  los programas de luz y sombra vuelven a ejecutarse.
- Corrección: el lanzador encuentra `cxncher-core.exe` en su propia carpeta.
- Las actualizaciones se buscan solo en el repositorio de cxncher en GitHub.

## 1.0.4 — 2026-12-22

- Corrección: el ajuste de ray tracing guardado se respeta al lanzar
  el juego; antes el lanzador lo restablecía siempre a hardware.
  (Sustituido en la 1.0.5: ahora depende del perfil de consola.)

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
