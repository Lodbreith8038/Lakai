# lakai

> Descargador minimalista de playlists de **YouTube** y **YouTube Music** para **Windows**, compilado en un único `.exe` con **Rust (Tauri v2)** + **Svelte 5**, sin instalar Python ni copias duplicadas.

**lakai** resuelve el problema de bajar playlists enormes (incluidas listas privadas como *Canciones que te gustan*) dejando cada pista lista para cualquier reproductor: audio limpio en **MP3**, **metadatos oficiales**, **portada cuadrada HD**, **letras sincronizadas** y **deduplicación inteligente**, todo dentro de una interfaz oscura minimalista en negro y rojo vino.

---

## Qué ofrece lakai

- **Un solo `.exe` liviano (sin instalar Python):** Backend nativo en Rust + frontend en Svelte 5 sobre WebView2 (nativo de Windows 10/11).
- **Verificación inteligente de dependencias e integridad:** Al arrancar revisa si `ffmpeg`, `yt-dlp` y `deno` ya existen en el sistema y valida su integridad (`--version` + SHA-256). Si todo está sano, salta este paso; si falta alguno o está corrompido, explica qué hace cada herramienta, estima el tiempo, avisa sobre permisos de Windows y descarga/repara solo lo necesario en `%LOCALAPPDATA%\lakai\bin`.
- **Lectura de cuenta y Panel de Espera:** Permite elegir el navegador (`Firefox`, `Chrome`, `Brave`, `Edge`, `Opera` o `cookies.txt`), muestra la cuenta detectada y pregunta si es la correcta. Si quieres cambiar de cuenta, entra en un **Panel de Espera** (*sin cerrar lakai*) hasta que cambies de cuenta y reinicies el navegador.
- **Deduplicación inteligente:** Elimina canciones repetidas priorizando versiones oficiales de estudio (`- Topic` / `Official Audio`) sobre videoclips, respeta variantes reales (`Remix`, `Live`, `Acoustic`, `Slowed`, `Cover`), nunca fusiona artistas distintos con el mismo nombre de canción y permite filtrar mixes largos (`> 15 min`).
- **Control de peso y espacio en disco (margen de 100 MB):** Antes de bajar, permite elegir calidad (`320`, `192` o `128 kbps`) y qué datos incluir (`Portada cuadrada HD`, `Letras sincronizadas .lrc`, `Metadatos oficiales`) para ahorrar espacio. Revisa el disco elegido reservando **100 MB libres** y, si no cabe toda la playlist, deja elegir entre volver atrás para reducir peso o descargar hasta el límite seguro.
- **Pausa, reanudación y recuperación ante apagones:** Puedes pausar en cualquier momento y retomar exactamente donde quedaste al volver a abrir la app. Si la PC se apaga inesperadamente a mitad de una canción, al reiniciar salta directo a descargas y mueve la canción interrumpida a la lista de errores.
- **Bloqueo de suspensión en Windows:** Impide automáticamente que Windows entre en suspensión por inactividad (`SetThreadExecutionState`) mientras hay una descarga activa y lo libera al pausar o terminar.
- **Lista automática de errores + reporte a GitHub:** Cada fallo se etiqueta arriba del tema (`Error de Wi-Fi / Red`, `Archivo corrompido`, `PC apagada / Corte inesperado`, `Video no disponible` o `Error no controlado`) con botón para reintentar fallidas o reportar bugs nuevos directo al repositorio.

---

## Infraestructura Modular POO

Frontend y Backend están completamente desacoplados y organizados por responsabilidades dentro de un mismo paquete `.exe`:

```mermaid
flowchart LR
    subgraph FE["Frontend Svelte 5 + TypeScript (frontend/src)"]
        V["Vistas modulares (components/*.svelte)"]
        S["Estado reactivo (appStore.svelte.ts)"]
        C["Fachada IPC (lakaiClient.ts)"]
        V --> S --> C
    end

    C <-- "Tauri v2 IPC + Eventos" --> CMD

    subgraph BE["Backend Nativo Rust (src-tauri/src)"]
        CMD["Controladores (commands/*.rs)"]
        ST["Contenedor IoC (app_state.rs)"]
        ERR["Excepciones y Reporte GitHub (errors/lakai_error.rs)"]
        CMD --> ST
        ST --> SVC
        SVC --> ERR
        subgraph SVC["Servicios POO (services/)"]
            DEP["DependencyService (Integridad y SHA-256)"]
            BRW["BrowserService (Cookies y cuenta)"]
            DED["DedupService (Deduplicación inteligente)"]
            STO["StorageService (Disco y margen 100 MB)"]
            MET["MetadataService (iTunes, LRCLIB, Lofty, 1:1)"]
            POW["PowerService (Bloqueo suspensión Windows)"]
            STA["StateService (Sesión atómica y recuperación)"]
            DL["DownloadService (Orquestador reanudable)"]
        end
    end

    DL --> BIN["Binarios oficiales verificados: yt-dlp.exe · ffmpeg.exe · deno.exe"]
```

### Estructura de carpetas

```text
lakai/
├── .github/workflows/
│   └── build-windows.yml        # Compila lakai.exe + instalador NSIS en Windows
├── frontend/                    # Interfaz liviana en Svelte 5 + TypeScript
│   └── src/
│       ├── lib/
│       │   ├── api/             # lakaiClient.ts (puente Tauri IPC)
│       │   ├── components/      # Header, Dependency, Account, OptionsFolder, DiskSpace, Download, Success, ErrorModal
│       │   ├── stores/          # appStore.svelte.ts (flujo de estados)
│       │   └── types/           # models.ts (DTOs compartidos)
│       ├── styles/              # theme.css (paleta oscuro + rojo vino)
│       ├── App.svelte
│       └── main.ts
└── src-tauri/                   # Backend Rust (POO modular)
    ├── capabilities/
    ├── icons/
    └── src/
        ├── errors/              # Jerarquía LakaiError + ErrorReport + enlace a Issues
        ├── models/              # dependency.rs, account.rs, playlist.rs, download.rs
        ├── services/            # 8 servicios independientes
        ├── commands/            # 5 módulos #[tauri::command]
        ├── app_state.rs         # Inyección central de servicios
        ├── lib.rs               # Registro de plugins y comandos
        └── main.rs              # Punto de entrada Windows
```

---

## Flujo paso a paso de lakai

```mermaid
flowchart TD
    A["Abrir lakai.exe"] --> B{"¿ffmpeg, yt-dlp y deno existen y están sanos?"}
    B -- "Falta alguno o está corrompido" --> C["Pantalla Dependencias: explica cada herramienta, tiempo estimado y aviso de permisos. Descarga/repara solo lo necesario"]
    C --> D
    B -- "Todo verificado" --> D{"¿Hay sesión pausada o corte inesperado?"}

    D -- "Sí" --> M["Ir directo a Pantalla de Descarga con progreso guardado y lista de errores"]
    D -- "No" --> E["Paso 1: Elegir navegador y verificar cuenta de YouTube"]

    E --> F{"¿Es la cuenta correcta?"}
    F -- "No" --> G["Panel de Espera sin cerrar lakai: cambiar cuenta, cerrar navegador y pulsar 'Ya cambié mi cuenta y reinicié'"]
    G --> E
    F -- "Sí" --> H["Paso 2: Analizar playlist sin repetidas + elegir datos, kbps y carpeta de Windows"]

    H --> I["Paso 3: Verificar espacio libre en disco reservando 100 MB"]
    I --> J{"¿Alcanza el espacio?"}
    J -- "No" --> K["Alerta de espacio insuficiente: muestra cuántas canciones sí caben"]
    K -- "Volver atrás y reducir peso" --> H
    K -- "Descargar hasta el límite" --> M
    J -- "Sí" --> M

    M["Paso 4: Descarga activa con suspensión de Windows bloqueada y botón Pausar"] --> O{"¿Falló alguna pista?"}
    O -- "Sí" --> P["Se agrega a Lista Automática de Errores con etiqueta roja: Wi-Fi, Corrompido, PC apagada o Error no controlado"]
    P --> Q{"¿Reintentar o reportar?"}
    Q -- "Reintentar fallidas" --> M
    Q -- "Error no controlado" --> R["Botón: Reportar error en repositorio GitHub"]
    O -- "0 errores y cola completa" --> T["Pantalla Final: Descargas completadas con éxito — lakai cumplió con su función"]
```

---

## Cómo compilar `lakai.exe` para Windows

### Opción A: Compilar automáticamente con GitHub Actions
El repositorio incluye [.github/workflows/build-windows.yml](.github/workflows/build-windows.yml). Al subir cambios o lanzar el workflow manualmente en la pestaña **Actions → Build lakai for Windows**, GitHub compila en `windows-latest` y genera `lakai.exe` y el instalador NSIS.

### Opción B: Compilar localmente en Windows 10/11
Requisitos: [Node.js 20+](https://nodejs.org/) y [Rust (rustup)](https://rustup.rs/) con MSVC Build Tools.

```powershell
cd frontend
npm install
cd ..
npx --prefix frontend tauri build
```

El ejecutable queda en `src-tauri/target/release/lakai.exe` y el instalador en `src-tauri/target/release/bundle/nsis/`.

---

## Configurar URL de reportes de errores

Reemplaza la constante `GITHUB_REPO_URL` con la URL de este repositorio si creas un fork:
1. `src-tauri/src/errors/lakai_error.rs`
2. `frontend/src/lib/api/lakaiClient.ts`
