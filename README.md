# cxncher

**Un lanzador de juegos para Windows con núcleo de ejecución propio, perfiles gráficos por partida y una interfaz de cristal con fondo animado.**

Desarrollado por **cxnfu** · v1.0.0 · Windows 10/11 (64 bits)

![Pantalla Jugar de cxncher con el tema Mirada Neón](docs/img/jugar.jpg)

## Qué es

cxncher es un lanzador de escritorio construido con **Tauri y Rust**: detecta tu GPU, prepara los shaders del juego, aplica tu perfil gráfico y lanza la partida a través de su propio núcleo de ejecución (`cxncher-core.exe`). Todo se gestiona desde una sola ventana con tema oscuro de cristal («Mirada Neón»), fondo animado y efectos 3D que reaccionan al ratón.

Esta guía te lleva desde la descarga hasta estar jugando, sin conocimientos técnicos.

## Requisitos

- Windows 10 u 11 de 64 bits.
- GPU compatible con DirectX 12.
- El juego ya instalado en tu equipo (**cxncher no incluye ningún juego**).
- Al menos **20 GB libres** en el disco donde quede la caché de shaders.

## Instalación paso a paso

1. **Descarga** `cxncher-win64.zip` y `SHA256SUMS.txt` desde la página de **Releases** de este repositorio.
2. **Verifica el archivo** (recomendado, tarda 10 segundos): abre PowerShell en la carpeta de la descarga y ejecuta:

   ```powershell
   Get-FileHash .\cxncher-win64.zip -Algorithm SHA256
   ```

   El código que aparece debe ser idéntico al de `SHA256SUMS.txt`. Si no coincide, vuelve a descargar el ZIP.
3. **Extrae el ZIP** (clic derecho → «Extraer todo…») en una carpeta sencilla, por ejemplo `C:\cxncher`. Evita rutas con caracteres raros.
4. **Abre `cxncher-launcher.exe`**. No hay instalador: el programa vive en esa carpeta.
   - Es posible que Windows muestre el aviso de SmartScreen («Windows protegió tu PC»): pulsa **«Más información» → «Ejecutar de todas formas»**. Es el aviso habitual para programas nuevos sin firma comercial.

## Configuración esencial: de cero a jugar

La primera vez, la página **Jugar** muestra la **configuración inicial** («Configurar cxncher»). Solo son tres cosas:

### 1. Elige la carpeta del juego
En el asistente inicial — o después en **Ajustes → Carpetas** — pulsa **«Elige la carpeta del juego»** y selecciona la carpeta donde tienes el juego instalado. Sin este paso el lanzador no puede jugar: es lo único obligatorio.

### 2. Comprueba el núcleo
En **Ajustes → Carpetas** verás también la ruta del **núcleo de cxncher**: es `cxncher-core.exe`, que ya viene dentro del paquete, en la misma carpeta que el lanzador. Normalmente no tienes que tocarla. Cuando algo cambie, usa el botón **«Comprobar configuración»** para verificar que todo apunta bien.

### 3. Prepara los shaders (solo la primera vez)
En la página **Jugar** pulsa **«Preparar shaders»** y espera a que el contador de pipelines llegue al final.
- La primera vez, cxncher puede descargar e instalar solo el compilador de shaders de Microsoft: es automático, déjalo terminar.
- Tarda varios minutos según tu equipo. La cabecera pasará de «Shaders · Sin comprobar» a **«Shaders · listos»**.
- Si la preparación se interrumpe, no pasa nada: al volver a darle, **reutiliza lo que ya compiló** y sigue desde ahí.
- Este paso se repite solo cuando el juego o el núcleo se actualicen.

### 4. Elige tu perfil y a jugar
- En **Jugar → Perfil de ajustes** deja el perfil que viene por defecto o crea el tuyo.
- Si no sabes qué tocar en gráficos, empieza con **Preajuste: Equilibrado** y **Reescalado: FSR en Calidad**: es el punto seguro para casi cualquier GPU.
- Pulsa **JUGAR**. Dentro del juego, la tecla **F10** abre el overlay de cxncher.

![Overlay de cxncher dentro del juego](docs/img/overlay.jpg)

## Problemas comunes

| Lo que ves | Qué hacer |
| --- | --- |
| «Se requiere configuración» / «Termina la configuración para jugar» | Completa la configuración inicial en la página **Jugar**: falta elegir la carpeta del juego. |
| «Shaders · Sin comprobar» | Pulsa **«Preparar shaders»** en **Jugar** y espera a que termine. |
| La preparación de shaders se detuvo a medias | Vuelve a pulsar **«Preparar shaders»**: continúa reutilizando lo ya compilado. |
| Aviso de poco espacio en la caché | Libera espacio en ese disco: la caché necesita unos **20 GB libres**. |
| El juego no arranca o se cierra | Abre la página **Sistema** y pasa las comprobaciones; luego revisa **Registros** para ver el error exacto. |
| Cambiaste rutas o el núcleo y algo falla | Ve a **Ajustes → Carpetas** y pulsa **«Comprobar configuración»** de nuevo. |

## Características

### Jugar
- **Perfiles de ajustes** reutilizables: guarda tu configuración y aplícala con un clic en la próxima partida.
- **Ajustes gráficos rápidos**: preajustes (Rendimiento / Equilibrado / Calidad), perfil de consola (Series S / Series X), resolución, reescalado (Auto, TAAU, FSR, XeSS) con niveles de calidad, generación de fotogramas y límite de FPS.
- **Detección automática de la GPU** por DXGI: nombre y memoria de video siempre visibles en la cabecera.
- Estado del juego en vivo antes de lanzar: carpeta verificada, componentes comprobados y shaders listos.

### Shaders
- **Preparación de shaders** con contador de pipelines en tiempo real.
- **Reemplazo de shaders por hash**: coloca tus shaders en `shaders/replace` y el núcleo los usa en lugar de los originales, con verificación de integridad del paquete.

### Dentro del juego
- **Overlay propio** (tecla F10): banner de estado de pipelines y menú en el tema del lanzador, sin salir de la partida.

### Gestión
- **Partidas**: administra tus partidas guardadas desde el lanzador.
- **Mods**: instala y organiza mods en su propia sección.
- **Registros**: bitácora del lanzador y del núcleo para diagnosticar cualquier problema.
- **Sistema**: diagnósticos con comprobaciones automáticas del equipo y de la instalación.
- **Reportar un problema**: desde Sistema o Registros puedes enviar un reporte con el diagnóstico. Antes de enviarlo ves **exactamente el texto que saldrá**, ya sin tu nombre de usuario, tus rutas ni tus direcciones IP, y al enviarlo recibes un **folio** de confirmación. En Ajustes puedes activar el envío automático cuando el juego se cierre con error (viene apagado).
- **Actualizaciones**: el actualizador solo acepta paquetes de hosts permitidos y **verifica la suma SHA-256** antes de instalar.

### Presentación
- Tema **Mirada Neón**: cristal oscuro en violeta y magenta, con **fondo animado en bucle** tras la interfaz.
- Efectos 3D con el ratón: las tarjetas se inclinan y brillan siguiendo el cursor.
- Cinemática de arranque con salto por clic o tecla.
- La ventana recuerda su tamaño y posición.

## Para desarrolladores

El núcleo es un workspace de crates en Rust: `cxncher-core` (ejecución), `cxncher-gpu` (D3D12), `cxncher-game`, `cxncher-loader`, `cxncher-shader`, `cxncher-pipeline`, `cxncher-hle`, `cxncher-formats`, `cxncher-pe`, `cxncher-deflate`, `cxncher-opus`, `cxncher-tracy` y `cxncher-ultrawide`. La aplicación principal está en `apps/cxncher`, el lanzador (Tauri) en `launcher/` y los scripts de empaquetado en `scripts/`.

```bash
cargo build --release   # núcleo completo
```

Cada binario generado lleva el sello de compilación `CXNFU-BUILD-ID`.

## Runtimes

Algunos runtimes opcionales se descargan desde el espejo propio: **[github.com/cxnfu/cxncher-runtimes](https://github.com/cxnfu/cxncher-runtimes)**. Antes de instalarse, cada archivo se verifica mediante SHA-256.

## Privacidad

cxncher funciona **en local**: el lanzador no abre puertos de red, no envía telemetría y tus perfiles, partidas y registros se quedan en tu equipo.

## Licencia

GPL-3.0-or-later. Proyecto personal de **cxnfu**, de uso personal.
