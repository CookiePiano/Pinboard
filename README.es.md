<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <b>Español</b>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Icono de la aplicación Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Notas adhesivas translúcidas que permanecen en tu escritorio</b><br>
Guardadas en este PC sin cuenta, con carpeta en la nube, copia ZIP y conexión con IA (MCP) opcionales<br>
para Windows 11 y Ubuntu Linux</p>

<div align="center">

| Elemento | Detalles |
| :---: | :---: |
| Última versión | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Plataformas | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Descarga Windows | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Descarga Linux | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| Licencia | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Por qué Pinboard

Una tarea breve o una idea rápida se olvidan si apuntarlas cuesta varios pasos. Las aplicaciones pesadas de notas y las pestañas del navegador estorban y muchas exigen crear una cuenta antes de escribir. **Pinboard se queda en tu escritorio como una nota translúcida**, guarda todo en este PC por defecto y solo se conecta a una carpeta en la nube o a una IA si tú lo activas.

## Pantallas

Capturas tomadas directamente de la interfaz de Pinboard, usando únicamente notas ficticias de ejemplo.

**Nota** — La primera línea aparece como título y todo se guarda automáticamente al escribir. La barra superior crea una nueva nota, abre el calendario y cambia apariencia o fijación.

![Una nota de Pinboard con algunos planes ficticios para el día](docs/images/guide/es/note.png)

**Calendario de notas** — Elige una fecha de creación para previsualizar las notas de ese día, abrir una sola o marcar varias tarjetas para eliminarlas juntas.

![Una fecha seleccionada y las notas de ejemplo creadas ese día](docs/images/guide/es/calendar.png)

<details>
<summary>Ver más pantallas (Color y transparencia, Posición de la nota, Configuración general, Copia ZIP)</summary>

<div align="center">

| Color y transparencia · Fuente | Posición de la nota |
| :---: | :---: |
| ![Los controles de color, transparencia, fuente y tamaño del texto](docs/images/guide/es/appearance.png) | ![Los modos Normal, Siempre visible y Escritorio](docs/images/guide/es/pin.png) |

</div>

<div align="center">

| Configuración general (Idioma · Apariencia · Atajos) | Sincronización y copia ZIP |
| :---: | :---: |
| ![La configuración general de idioma, apariencia, inicio y atajos](docs/images/guide/es/settings.png) | ![Los botones Exportar e Importar en la configuración de sincronización](docs/images/guide/es/backup.png) |

</div>

Todas las capturas muestran únicamente datos ficticios. Las instrucciones paso a paso están en la [guía con imágenes](docs/user-guide.es.md).

</details>

## Cómo se usa

<div align="center">

| Cuándo | Qué hace Pinboard |
| :---: | :---: |
| Primer inicio | Abre en modo **Este PC**, sin registro ni ajustes de IA, para empezar a escribir al instante |
| Escribir | Da formato de título a la primera línea y guarda automáticamente. **＋** crea una nota heredando color, transparencia, tamaño e imagen de fondo |
| Estilo y fijación | Elige entre 6 colores, transparencia, fuente y foto de fondo, y fija la nota como **Normal**, **Siempre visible** o **Escritorio** |
| Buscar por fecha | Abre el **Calendario de notas** por fecha de creación y permite eliminar varias notas marcadas a la vez |
| Copia, sincronización e IA | Activa copia ZIP o carpeta en la nube en **Sincronización**, y habilita MCP local en **Trabajar con IA** solo cuando lo necesites |

</div>

## Funciones principales

### 1. Notas translúcidas en el escritorio

Cada nota ofrece seis tonos (**Escarcha**, **Salvia**, **Lila**, **Ámbar**, **Rosa**, **Tinta**) y control de **Transparencia**. En Windows, a partir del 70 % de transparencia se desactiva el desenfoque acrílico y el texto recibe un contorno sutil para mantener la legibilidad.

<div align="center">

| Posición de la nota | Comportamiento |
| :---: | :---: |
| **Normal** | Se superpone como cualquier otra ventana |
| **Siempre visible** | Se mantiene sobre las demás ventanas |
| **Escritorio** | Se queda en el escritorio, detrás de las demás ventanas |

</div>

Al hacer clic en una nota, sube temporalmente mientras tiene el foco y recupera el modo elegido al pasar a otra ventana.

### 2. Edición rápida y formato

- **Guardado automático y título en la primera línea**: los cambios se guardan al escribir sin botón Guardar, y la primera línea tiene estilo de título. **×** (**Ocultar**) oculta la nota sin borrarla (recupérala en el área de notificación → **Mostrar todas las notas**); **Eliminar nota** requiere un segundo clic.
- **Listas Markdown y enlaces clicables**: admite listas Markdown y direcciones `http://`, `https://` y `www.` subrayadas que se abren en el navegador predeterminado al hacer clic. Arrastra o usa las flechas para editar dentro de un enlace.
- **Herramientas de selección de texto**: al seleccionar texto aparece la barra **B / I / − / + / H** para **Negrita**, **Cursiva**, **Tamaño del texto** y **Resaltador** (6 colores predefinidos más selector libre y paso en pt configurable), compatible con deshacer, rehacer y sincronización.
- **Fuente e imagen de fondo**: elige la fuente predeterminada (Pretendard) en **Fuente** o por nota individual. Añade imágenes JPG, PNG o WebP en **Diseño → Imagen de fondo**; mantienen su proporción centradas al llenar la nota y tienen **Transparencia de la imagen** propia.

### 3. Calendario de notas por fecha de creación

- **Calendario de notas** muestra recuentos y vistas previas según la **fecha de creación**. Pulsar una tarjeta abre solo esa nota.
- Marca las casillas de varias tarjetas y pulsa dos veces la papelera (**Eliminar las notas seleccionadas**) para borrarlas en lote; el borrado se sincroniza igual que desde una nota.
- La **Posición del calendario** se recuerda por separado en este PC.

### 4. Sincronización en la nube y copia ZIP

- La ubicación predeterminada es **Este PC**, sin tráfico a la nube.
- En **Configuración → Sincronización**, cambia a **Nube externa** para conectar una carpeta sincronizada (Google Drive for Desktop en Windows; rclone o Insync en Linux — ver [guía de carpeta en la nube en inglés](docs/google-drive-setup.md)). Las notas se sincronizan mediante `Pinboard/notes`, mientras que la posición y la fijación quedan locales en cada PC.
- **Protección ante conflictos**: una edición siempre prevalece sobre una eliminación, y las ediciones simultáneas en dos dispositivos conservan la otra versión como copia de conflicto separada.
- **Copia ZIP**: **Configuración → Sincronización → Exportar configuración y notas** (**Exportar** / **Importar**) guarda notas, imágenes de fondo, formato, configuración y posiciones en Descargas como `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`. Al importar se hace primero una copia automática del estado anterior.

### 5. Colaboración con IA opcional (MCP)

- Desactivada por defecto y estrictamente local a este PC (**Configurar MCP** → **Permitir conexiones MCP**). El inicio, abrir configuración e importar un ZIP nunca configuran MCP en silencio ni editan archivos de aplicaciones de IA externas.
- En **Configuración → Trabajar con IA**, selecciona **ChatGPT** (Codex), **Claude** o **Gemini** (Antigravity) y pulsa **Conectar automáticamente** para configurar MCP, permitir conexiones y registrar `pinboard` en un clic. Los archivos existentes se respaldan como `*.pinboard.bak` conservando el resto de ajustes y comentarios TOML. **Configurar manualmente** permite copiar la configuración si prefieres hacerlo a mano.
- Con las conexiones permitidas, las aplicaciones de IA pueden llamar a cinco herramientas MCP stdio locales: `list_notes`, `read_note`, `create_note`, `update_note` y `delete_note`. No puede acceder a archivos ni ajustes fuera de tus notas ([guía de colaboración IA en inglés](docs/ai-collaboration.md)).

### 6. Privacidad y fiabilidad

- Sin cuentas, sin inicio de sesión, sin telemetría ni envío automático de informes de fallos.
- **Protección ante errores de guardado**: si falta espacio o fallan los permisos de carpeta, la nota mantiene el texto sin guardar visible para reintentar y evita ocultar, cerrar o exportar ZIP en silencio hasta completar el guardado.
- **Seis idiomas y temas**: cambia al instante entre 한국어, English, 简体中文, 日本語, Français y Español en **General → Idioma** sin traducir el contenido de tus notas. **Apariencia** admite **Sistema**, **Modo claro** y **Modo oscuro**.
- Las notas y copias ZIP se guardan sin cifrar: no uses Pinboard como gestor de contraseñas.

## Instalación y ejecución

### Windows 11 x64

1. Instalador: descarga y ejecuta [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) y abre **Pinboard** desde el menú Inicio.
2. Portátil (sin instalación): descomprime [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) y ejecuta `Pinboard.exe` (no lo ejecutes desde dentro del ZIP).

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

Descarga [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) e instálalo:

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

Ejecuta `pinboard --settings` para abrir directamente la configuración; ejecutar `pinboard` mientras ya está abierto crea una nota nueva.

La aplicación inicia en coreano la primera vez. Para cambiar al español, pulsa el engranaje de una nota y elige **일반 → 언어 (Language Setting) → Español**. El inicio al iniciar sesión (**General → Abrir Pinboard al iniciar sesión**) y los atajos globales (**Activar atajos**) están desactivados por defecto.

> Esta primera versión pública 0.1.0 (`v0.1.0-r3`) no tiene firma Authenticode, por lo que Windows puede mostrar un aviso de editor desconocido. Comprueba la [versión oficial](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), las [indicaciones de descarga](docs/user-guide.es.md#download-safety) y la [guía de verificación en inglés](docs/download-verification.md), y mantén activadas las protecciones de Windows.

**[Ver la guía con imágenes →](docs/user-guide.es.md)**

Idiomas de la guía: [한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Diferencias entre Windows y Linux

<div align="center">

| Función | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| Fondo translúcido | Translúcido + desenfoque acrílico de Windows 11 (sin desenfoque desde 70 % de transparencia) | Translúcido sin desenfoque acrílico |
| Arrastre y acople | Acople magnético a los bordes del área de trabajo y a otras notas manteniendo el tamaño | Arrastre libre y restauración de posición en X11/XWayland (sin acople magnético; Wayland puro limita la posición) |
| Cambio de tamaño | Borde nativo + tirador inferior derecho en las notas | Tiradores en 8 direcciones (4 bordes + 4 esquinas) en notas, calendario y configuración sin bordes |
| Atajos globales | Funcionan globalmente en cualquier aplicación (Ctrl / Alt / Windows) | Funcionan en ventanas X11/XWayland con foco; en GNOME Wayland, vincula un atajo personalizado del sistema a `pinboard` |
| Icono en bandeja | Área de notificación nativa (clic derecho menú, doble clic izquierdo nueva nota) | StatusNotifier/AppIndicator (la barra superior GNOME de Ubuntu requiere una extensión AppIndicator) |
| Inicio automático | Entrada de inicio de sesión de Windows (opcional) | Archivo `~/.config/autostart/Pinboard.desktop` (opcional) |
| Almacén de credenciales | Administrador de credenciales de Windows (`keyring`) | Linux Secret Service (`keyring`) |

</div>

## Compilar desde el código fuente

Requiere Node.js (20.19+ o 22.12+), npm y Rust stable compatibles con `package-lock.json` y `src-tauri/Cargo.lock`. Windows necesita el conjunto de herramientas MSVC y WebView2; en Ubuntu Linux, `bash scripts/setup-linux.sh` instala los paquetes de desarrollo GTK3/WebKitGTK.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
node scripts/test-links.mjs
node scripts/test-formatting.mjs
node scripts/test-calendar-dates.mjs
node scripts/test-i18n.mjs
node scripts/test-save-queue.mjs
node scripts/test-shortcut-capture.mjs
node scripts/test-window-drag.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

`build-linux.sh` compila el frontend, genera los avisos de terceros, ejecuta las comprobaciones de seguridad y del parche de GLib (`node scripts/test-security.mjs` y `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`), y empaqueta `Pinboard_0.1.0_amd64.deb`.

<div align="center">

| Capa | Tecnología |
| :---: | :---: |
| Base de escritorio y backend | Tauri 2 · Rust (Edition 2021) |
| Frontend y editor | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Iconos y fuente base | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| Carpeta de datos base | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes` (aislable con `PINBOARD_DATA_DIR`) |

</div>

```text
src/
  lib/note/       Interfaz de notas, editor CodeMirror, formato, enlaces y cola de guardado
  lib/calendar/   Interfaz del calendario de notas y cálculo de fechas
  lib/settings/   Paneles de General, Fuente, Diseño, Sincronización, IA y Acerca de
  lib/mcp/        Interfaz de colaboración IA (MCP) y generación de configuración cliente
  lib/locales/    Catálogos en 6 idiomas (junto a i18n.ts: ko, en, zh, ja, fr, es)

src-tauri/src/
  model.rs        Esquema JSON de notas y hashes de sincronización retrocompatibles
  store.rs        Almacenamiento local de notas y estado de ventanas por dispositivo (local-state.json)
  sync/           Sincronización de carpetas a tres vías, copias de conflicto, worker y llavero OS
  platform/       Windows (acrílico, acople, fijación) y Linux (indicaciones X11/Wayland)
  windows.rs      Ciclo de vida de ventanas y ubicación independiente por PC
  transfer.rs     Exportación/importación ZIP, validación, copia automática y reversión
  mcp/            Servidor MCP stdio local, configuración explícita y registro de clientes IA
```

## Limitaciones conocidas

- **Binarios 0.1.0 sin firmar**: la primera versión pública 0.1.0 no incluye firma Authenticode, por lo que Windows puede mostrar una advertencia de editor desconocido. Las versiones firmadas saldrán a partir de `0.1.1` ([política de firma de código en inglés](docs/code-signing-policy.md)).
- **Alcance de atajos globales en GNOME Wayland**: en la sesión XWayland predeterminada de Linux, los atajos globales X11 (`XGrabKey`) solo se activan cuando una ventana XWayland tiene el foco. Para crear una nota desde cualquier aplicación Wayland, vincula un atajo personalizado de GNOME (**Configuración → Teclado → Ver y personalizar atajos → Atajos personalizados**) al comando `pinboard`.
- **Sin desenfoque acrílico en Linux**: Linux admite transparencia, pero no el desenfoque acrílico ni el acople magnético de Windows 11. En Wayland puro (`GDK_BACKEND=wayland`), la política del compositor también restringe restaurar posiciones y fijar en el escritorio.
- **Icono en la barra superior de Ubuntu GNOME**: el paquete `.deb` recomienda soporte AppIndicator, pero el icono no aparecerá si la extensión AppIndicator (`ubuntu-appindicators@ubuntu.com` o equivalente) está desactivada. Ejecuta `pinboard --settings` para abrir la configuración directamente.

## Licencia y documentación

El código propio de Pinboard se distribuye bajo la [Licencia MIT](LICENSE). El icono de la aplicación es pixel art original creado para este proyecto; los iconos de interfaz usan Lucide (ISC) y la fuente predeterminada es Pretendard (OFL-1.1). Todos los avisos de terceros y la nota de modificación del parche de GLib para Linux están incluidos en [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[Guía de uso](docs/user-guide.es.md) · [Informar de un problema](https://github.com/CookiePiano/Pinboard/issues) · [Referencia técnica (English)](docs/technical-reference.md) · [Guía de Ubuntu Linux (English)](docs/linux-ubuntu-26.04.md)

[Privacidad (English)](docs/privacy.md) · [Seguridad (English)](SECURITY.md) · [Firma de código (English)](docs/code-signing-policy.md) · [Licencia MIT](LICENSE) · [Avisos de terceros](THIRD-PARTY-NOTICES.txt)

<details>
<summary>¿Buscas la descripción detallada anterior?</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

El funcionamiento detallado, el almacenamiento y las instrucciones de compilación están en la [referencia técnica en inglés](docs/technical-reference.md).

</details>
