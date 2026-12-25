# cxncher

**Un lanzador de juegos para Windows con núcleo de ejecución propio, perfiles gráficos por partida y una interfaz de cristal con fondo animado.**

Desarrollado por **cxnfu** · v1.0.5 · Windows 10/11 (64 bits)

![Pantalla Jugar de cxncher con el tema Mirada Neón](docs/img/jugar.jpg)

## Qué es

cxncher es un lanzador de escritorio construido con **Tauri y Rust**: detecta tu GPU, prepara los shaders del juego, aplica tu perfil gráfico y lanza la partida a través de su propio núcleo de ejecución (`cxncher-core.exe`). Todo se gestiona desde una sola ventana con tema oscuro de cristal («Mirada Neón»), fondo animado y efectos 3D que reaccionan al ratón.

Esta guía te lleva desde la descarga hasta estar jugando, sin conocimientos técnicos.

**En corto:** descarga el ZIP → extráelo completo → abre `cxncher-launcher.exe` → elige la carpeta del juego → **Preparar shaders** → **JUGAR**.

## Requisitos

- Windows 10 u 11 de 64 bits.
- Procesador con AVX2 (nivel x86-64-v3). Si el tuyo no sirve, el lanzador te lo dice al abrir.
- GPU compatible con DirectX 12 y con el controlador actualizado.
- El juego ya instalado en tu equipo (**cxncher no incluye ningún juego**).
- Al menos **20 GB libres** en el disco donde quede la caché de shaders.

## Instalación paso a paso

1. **Descarga** `cxncher-win64.zip` y `SHA256SUMS.txt` desde la página de **Releases** de este repositorio.
2. **Verifica el archivo** (recomendado, tarda 10 segundos): abre PowerShell en la carpeta de la descarga y ejecuta:

   ```powershell
   Get-FileHash .\cxncher-win64.zip -Algorithm SHA256
   ```

   El código que aparece debe ser idéntico al de `SHA256SUMS.txt`. Si no coincide, vuelve a descargar el ZIP.
3. **Extrae el ZIP completo**: clic derecho sobre `cxncher-win64.zip` → **«Extraer todo…»** → elige una carpeta sencilla, por ejemplo `C:\cxncher` → **«Extraer»**.

No hay instalador: el programa vive en esa carpeta. No lo pongas en `Archivos de programa` ni dentro de la carpeta del juego.

## Cómo ejecutar el lanzador

1. **Abre la carpeta donde extrajiste el ZIP.** Si dentro solo ves otra carpeta, entra en ella. Debes ver juntos, entre otros, estos elementos:

   | Archivo o carpeta | Qué es |
   | --- | --- |
   | **`cxncher-launcher.exe`** | **El lanzador. Este es el que se abre** |
   | `cxncher-core.exe` | El núcleo. Lo usa el lanzador: no lo abras tú |
   | `shader-replace` | Shaders que necesita el núcleo |
   | `D3D12`, `fsr`, `SDL3.dll` | Componentes necesarios |

2. **Haz doble clic en `cxncher-launcher.exe`.** No hace falta abrirlo como administrador.
3. **Si aparece «Windows protegió tu PC»**, comprueba antes que el SHA-256 coincide (paso 2 de la instalación). Después pulsa **«Más información»** → **«Ejecutar de todas formas»**. Sale porque el programa no tiene firma comercial.
4. **Espera la animación de inicio.** Puedes saltarla con un clic o una tecla.
5. **Se abre la página Jugar.** La primera vez verás **«Configurar cxncher»**: sigue los pasos de [Configuración esencial](#configuración-esencial-de-cero-a-jugar). Las siguientes veces solo tienes que pulsar **JUGAR**.

**Para tenerlo a mano:** clic derecho en `cxncher-launcher.exe` → **«Mostrar más opciones»** → **«Enviar a»** → **«Escritorio (crear acceso directo)»**. Mueve el acceso directo, nunca el `.exe` suelto.

### Si el lanzador no abre

| Lo que pasa | Qué hacer |
| --- | --- |
| Lo abriste desde dentro del ZIP | Extrae el ZIP completo y ábrelo desde la carpeta extraída. |
| Pide **WebView2** | Instala «Evergreen WebView2 Runtime» desde la [página oficial de Microsoft](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) y vuelve a abrirlo. |
| Falta un archivo o desapareció un `.exe` | Mira si tu antivirus lo puso en cuarentena. Descarga otra vez el ZIP desde **Releases**, comprueba el SHA-256 y extráelo completo. |
| Haces doble clic y no sale otra ventana | Seguramente ya está abierto: búscalo en la barra de tareas. |

### Si ya tenías cxncher

Abre el lanzador y pulsa el botón de versión, abajo a la izquierda → **«Buscar actualizaciones»** → **«Actualizar y reiniciar»**. Tus partidas, perfiles y controles se conservan. Después pulsa **«Preparar shaders»** una vez, porque el núcleo cambió.

## Configuración esencial: de cero a jugar

La primera vez, la página **Jugar** muestra la configuración inicial. Sigue estos pasos en orden:

### 1. Elige la carpeta del juego
Pulsa **«Elegir carpeta»** y selecciona la carpeta donde tienes el juego instalado. Es lo único obligatorio. Después puedes cambiarla en **Ajustes → Carpetas**.

### 2. Comprueba el núcleo
Debe decir **«Núcleo de cxncher encontrado»**: es `cxncher-core.exe`, que viene junto al lanzador. Si en su lugar aparece **«Localizar núcleo»**, extrae otra vez el ZIP completo, o pulsa el botón y elige ese archivo.

### 3. Importa tus partidas (opcional)
Si el lanzador detecta partidas guardadas, puede importarlas. Si no quieres, pulsa **«Omitir»**: puedes hacerlo más tarde desde **Partidas**.

### 4. Prepara los shaders
Pulsa **«Preparar shaders»** y espera a que el contador llegue al final. La cabecera pasará a **«Shaders listos»**.
- La primera vez, cxncher puede descargar e instalar solo el compilador de shaders de Microsoft: déjalo terminar.
- Puede tardar bastante según tu equipo. No abras el juego ni otros programas pesados mientras tanto.
- Si se interrumpe, vuelve a pulsarlo: **reutiliza lo que ya compiló** y sigue desde ahí.
- Solo hay que repetirlo cuando cambien el juego, el núcleo de cxncher o el controlador de la GPU.

### 5. Elige tus gráficos
Si no sabes qué tocar, usa esta tabla y sube desde ahí:

| Ajuste en **Jugar** | Para empezar |
| --- | --- |
| Preajuste | Equilibrado |
| Perfil de consola | **Series S** (usa menos memoria de video). Series X muestra más detalle |
| Reescalado | FSR en Calidad |
| Generación de fotogramas | Desactivado |
| Límite de FPS | Auto |

### 6. Pulsa JUGAR
El primer arranque tarda más que los siguientes. Dentro del juego:

| Tecla | Qué hace |
| --- | --- |
| **F10** | Abre el menú de cxncher para cambiar ajustes sin salir |
| **F9** | Muestra FPS, tiempo por fotograma y memoria de video |
| **F11** | Oculta los avisos de rendimiento |

![Overlay de cxncher dentro del juego](docs/img/overlay.jpg)

## Controles

Puedes jugar con **mando** (Xbox o PlayStation) o con teclado y ratón. Los controles de fábrica del teclado son:

| Acción | Tecla |
| --- | --- |
| Moverse | W A S D |
| Apuntar / disparar | Clic derecho / clic izquierdo |
| Botón A / B del mando | Shift o Enter / R o Retroceso |
| Botón X / Y del mando | Espacio / F |
| LB / RB | Tab / Q |
| Agacharse | Ctrl |
| Vehículos: acelerar, frenar | W, S |
| Vehículos: freno de mano, luces, bocina | Espacio, H, N |
| Pausa / vista | Esc / V |
| Primera persona | F7 |
| Fijar o soltar el cursor | F6 |

Para cambiarlos, ve a **Ajustes → Controles** o, dentro del juego, a **F10 → Controles**.

## Ray tracing

Depende del **Perfil de consola** que elijas en **Jugar**:

| Perfil | Ray tracing |
| --- | --- |
| **Series S** | Siempre apagado. Es el más fluido |
| **Series X** | Siempre encendido. Pide mucha más GPU: en una RX 6900 XT, a 4K, ronda los 24 FPS |

Para jugar sin ray tracing, usa **Series S**.

## Problemas comunes

| Lo que ves | Qué hacer |
| --- | --- |
| «Se requiere configuración» / «Termina la configuración para jugar» | Completa la configuración inicial en la página **Jugar**: falta elegir la carpeta del juego. |
| «Shaders · Sin comprobar» | Pulsa **«Preparar shaders»** en **Jugar** y espera a que termine. |
| La preparación de shaders se detuvo a medias | Vuelve a pulsar **«Preparar shaders»**: continúa reutilizando lo ya compilado. |
| Aviso de poco espacio en la caché | Libera espacio en ese disco: la caché necesita unos **20 GB libres**. |
| Tirones al llegar a zonas nuevas | Completa **«Preparar shaders»** y cierra los programas que usen la GPU. Con el uso se reducen. |
| Pocos FPS | Usa **Series S**, preajuste **Rendimiento** y FSR en Equilibrado o Rendimiento. |
| Falta la carpeta `shader-replace` o el núcleo | Extrae otra vez el ZIP completo en una sola carpeta. |
| Una actualización dio problemas | Botón de versión → **«Otras versiones»**, y elige la que te funcionaba. |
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
- **Actualizaciones**: se buscan solo en este repositorio de GitHub y el paquete se **verifica con SHA-256** antes de instalarse.

### Presentación
- Tema **Mirada Neón**: cristal oscuro en violeta y magenta, con **fondo animado en bucle** tras la interfaz.
- Efectos 3D con el ratón: las tarjetas se inclinan y brillan siguiendo el cursor.
- Cinemática de arranque con salto por clic o tecla.
- Ventana de tamaño fijo que se ajusta sola a tu pantalla.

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
