<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <b>Español</b>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Notas adhesivas translúcidas que permanecen en tu escritorio</b><br>
Locales sin cuenta, con carpeta en la nube, copia ZIP y conexión con IA (MCP) opcionales<br>
para Windows 11 y Ubuntu Linux</p>

<div align="center">

| Elemento | Detalles |
| :---: | :---: |
| Última versión | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Plataformas | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| Descarga | [Instalador Windows](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows portátil](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| Licencia | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Por qué Pinboard

Una nota rápida se olvida mientras abres una aplicación pesada o inicias sesión. **Pinboard se queda en tu escritorio como una nota translúcida** para escribir al instante y conectar la nube o una IA solo cuando lo necesites.

## Pantallas

**Nota** — La primera línea aparece como título y se guarda al escribir.

![Pantalla de nota](docs/images/guide/es/note.png)

**Calendario de notas** — Elige una fecha de creación para abrir las notas de ese día o eliminar varias juntas.

![Pantalla del calendario de notas](docs/images/guide/es/calendar.png)

<details>
<summary>Ver más pantallas (Color y transparencia · Posición de la nota · Configuración general · Copia ZIP)</summary>

<div align="center">

| Color y transparencia · Fuente | Posición de la nota |
| :---: | :---: |
| ![Color y transparencia · Fuente](docs/images/guide/es/appearance.png) | ![Posición de la nota](docs/images/guide/es/pin.png) |

</div>

<div align="center">

| Configuración general | Sincronización · Copia ZIP |
| :---: | :---: |
| ![Configuración general](docs/images/guide/es/settings.png) | ![Sincronización · Copia ZIP](docs/images/guide/es/backup.png) |

</div>

</details>

## Funciones principales

### 1. Notas translúcidas y fijación

Seis tonos (**Escarcha**, **Salvia**, **Lila**, **Ámbar**, **Rosa**, **Tinta**) y **Transparencia** por nota. **＋** crea una nota heredando tono, transparencia, tamaño e imagen de fondo.

<div align="center">

| Posición de la nota | Comportamiento |
| :---: | :---: |
| **Normal** | Se superpone como cualquier ventana |
| **Siempre visible** | Permanece sobre las demás ventanas |
| **Escritorio** | Se queda en el escritorio, detrás de las demás ventanas |

</div>

### 2. Edición y apariencia

- **Guardado automático**: guarda al escribir. **×** (**Ocultar**) se recupera desde la bandeja → **Mostrar todas las notas**; **Eliminar nota** pide dos clics.
- **Formato y enlaces**: listas Markdown y enlaces `http://`, `https://`, `www.` clicables. Seleccionar texto muestra **Negrita**, **Cursiva**, **Tamaño del texto** y **Resaltador**.
- **Fuente y fondo**: fuente base (Pretendard) o por nota en **Fuente**, foto JPG/PNG/WebP con **Transparencia de la imagen** en **Diseño → Imagen de fondo**.
- **Idiomas y temas**: 6 idiomas en **General → Idioma**, **Apariencia** en **Sistema**, **Modo claro** o **Modo oscuro**.

### 3. Calendario de notas

Consulta y abre notas por fecha de creación en **Calendario de notas**, o marca varias tarjetas y pulsa dos veces **Eliminar las notas seleccionadas**. La **Posición del calendario** se recuerda en cada PC.

### 4. Almacenamiento local, sincronización y copia ZIP

- **Local por defecto**: modo **Este PC**, sin cuenta ni tráfico externo.
- **Carpeta en la nube**: conecta una carpeta de **Nube externa** (Google Drive for Desktop, rclone, Insync…) en **Configuración → Sincronización** para sincronizar por `Pinboard/notes` ([guía](docs/google-drive-setup.md)). Posición y fijación quedan locales; editar prevalece sobre borrar y los conflictos guardan una copia aparte.
- **Copia ZIP**: **Exportar** en **Exportar configuración y notas** crea `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`. **Importar** respalda primero el estado actual.
- **Protección de guardado**: si falla la escritura, el texto sigue visible para reintentar. Las notas y ZIP no están cifrados: no guardes contraseñas.

### 5. Colaboración con IA opcional (MCP)

Desactivada por defecto y activa solo tras configurarla manualmente en **Configuración → Trabajar con IA**. Permite **Conectar automáticamente** (respaldo `*.pinboard.bak`) o **Configurar manualmente** para **ChatGPT** (Codex), **Claude** y **Gemini** (Antigravity), con cinco herramientas MCP stdio locales (`list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`) ([documentación IA](docs/ai-collaboration.md)).

## Instalación y ejecución

**Windows 11 x64**
- Instalador: ejecuta [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) y abre **Pinboard** desde Inicio
- Portátil: descomprime [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) y ejecuta `Pinboard.exe`

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

Descarga [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) e instálalo:

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # nueva nota (ajustes: pinboard --settings)
```

Inicia en coreano la primera vez (**일반 → 언어 (Language Setting) → Español** para cambiar). **General → Abrir Pinboard al iniciar sesión** y **Activar atajos** vienen desactivados.

> `0.1.0` (`v0.1.0-r3`) no está firmada, por lo que Windows puede mostrar un aviso de editor desconocido. Consulta la [versión oficial](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), las [indicaciones de descarga](docs/user-guide.es.md#download-safety) y la [verificación (English)](docs/download-verification.md).

**[Guía de uso →](docs/user-guide.es.md)** ([한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md))

## Diferencias Windows · Linux

<div align="center">

| Área | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| Transparencia | Translúcido + desenfoque acrílico (desactivado ≥70 %) | Translúcido (sin desenfoque acrílico) |
| Arrastre | Acople magnético a bordes y notas | Libre + restauración X11/XWayland (sin acople) |
| Cambio de tamaño | Borde nativo + tirador inferior derecho | Tiradores en 8 direcciones en todas las ventanas |
| Atajos globales | Globales en cualquier aplicación | Ventanas XWayland con foco (vincula `pinboard` en atajos del sistema para Wayland) |
| Icono en bandeja | Área de notificación nativa | Requiere extensión AppIndicator (alternativa: `pinboard --settings`) |
| Inicio automático | Entrada de sesión de Windows | `~/.config/autostart/Pinboard.desktop` |
| Carpeta de datos | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> En Wayland puro (`GDK_BACKEND=wayland`), el compositor restringe restaurar la posición y fijar en el escritorio.

## Compilar desde el código fuente

Requiere Node.js (20.19+ o 22.12+), npm y Rust stable. Windows necesita MSVC y WebView2; en Ubuntu, `scripts/setup-linux.sh` instala las dependencias GTK3/WebKitGTK.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

<div align="center">

| Capa | Tecnología |
| :---: | :---: |
| Escritorio y backend | Tauri 2 · Rust (Edition 2021) |
| Frontend y editor | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Iconos y fuente | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note (editor, formato, cola) · calendar · settings · mcp · locales (6 idiomas)
src-tauri/src/  model · store · sync · platform (Windows/Linux) · windows · transfer · mcp
```

## Documentación y licencia

Publicado bajo [Licencia MIT](LICENSE). Los avisos de terceros y la nota del parche GLib de Linux están en [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[Guía de uso](docs/user-guide.es.md) · [Informar de un problema](https://github.com/CookiePiano/Pinboard/issues) · [Referencia técnica (English)](docs/technical-reference.md) · [Guía Ubuntu (English)](docs/linux-ubuntu-26.04.md) · [Privacidad](docs/privacy.md) · [Seguridad](SECURITY.md) · [Firma de código](docs/code-signing-policy.md)
