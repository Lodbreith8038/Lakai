import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';

import type {
  AccountInfo,
  BrowserKind,
  DependencyCheckResult,
  DependencyProgressEvent,
  DiskSpaceReport,
  DownloadOptions,
  DownloadProgressEvent,
  DownloadSummary,
  ErrorReport,
  PlaylistAnalysis,
  SessionState,
  TrackItem,
} from '../types/models';

/** URL del repositorio oficial en GitHub para reportes de errores. */
export const GITHUB_REPO_URL = 'https://github.com/Lodbreith8038/Lakai';

/**
 * Cliente tipado (patrón Facade / Repository) que encapsula toda la comunicación
 * IPC entre el frontend Svelte y el backend Rust de Tauri.
 */
export class LakaiClient {
  private normalizeError(err: unknown, context: string): ErrorReport {
    if (err && typeof err === 'object' && 'category' in err && 'message' in err) {
      return err as ErrorReport;
    }
    const detail = err instanceof Error ? err.message : String(err);
    const issueUrl = `${GITHUB_REPO_URL}/issues/new?title=${encodeURIComponent(
      `[Bug] Error en ${context}`
    )}&body=${encodeURIComponent(`Contexto: ${context}\nDetalle:\n${detail}`)}`;
    return {
      category: 'unhandled',
      categoryLabel: 'Error no controlado (Reportar en repo)',
      title: `Error inesperado en ${context}`,
      message:
        'Ocurrió una excepción que no pudo ser controlada automáticamente. Por favor publícala en el repositorio.',
      technicalDetail: detail,
      reportable: true,
      issueUrl,
    };
  }

  private async call<T>(cmd: string, args: Record<string, unknown>, context: string): Promise<T> {
    try {
      return await invoke<T>(cmd, args);
    } catch (err) {
      throw this.normalizeError(err, context);
    }
  }

  checkDependencies(): Promise<DependencyCheckResult> {
    return this.call('check_dependencies', {}, 'Verificación de dependencias');
  }

  installMissingDependencies(): Promise<DependencyCheckResult> {
    return this.call('install_missing_dependencies', {}, 'Instalación de dependencias');
  }

  detectDefaultBrowser(): Promise<BrowserKind> {
    return this.call('detect_default_browser', {}, 'Detección de navegador predeterminado');
  }

  inspectBrowserAccount(browser: BrowserKind, cookiesFile?: string): Promise<AccountInfo> {
    return this.call(
      'inspect_browser_account',
      { browser, cookiesFile: cookiesFile ?? null },
      'Lectura de cookies y cuenta'
    );
  }

  openIntegratedLogin(): Promise<void> {
    return this.call('open_integrated_login', {}, 'Ventana de inicio de sesión');
  }

  captureIntegratedCookies(browser: BrowserKind): Promise<[string, AccountInfo]> {
    return this.call('capture_integrated_cookies', { browser }, 'Captura de cookies de sesión');
  }

  analyzePlaylist(params: {
    playlistUrl: string;
    browser: BrowserKind;
    cookiesFile?: string;
    skipDuplicates: boolean;
    skipLongMixes: boolean;
  }): Promise<PlaylistAnalysis> {
    return this.call('analyze_playlist', params, 'Análisis de playlist');
  }

  inspectDiskSpace(totalTracks: number, options: DownloadOptions): Promise<DiskSpaceReport> {
    return this.call('inspect_disk_space', { totalTracks, options }, 'Espacio en disco');
  }

  checkRecoverableSession(): Promise<SessionState | null> {
    return this.call('check_recoverable_session', {}, 'Recuperación de sesión');
  }

  startPlaylistDownload(params: {
    playlistTitle: string;
    playlistUrl: string;
    browser: BrowserKind;
    cookiesFile?: string;
    options: DownloadOptions;
    tracks: TrackItem[];
    duplicatesSkipped: number;
  }): Promise<DownloadSummary> {
    return this.call('start_playlist_download', params, 'Descarga de playlist');
  }

  resumeSavedSession(retryFailedOnly: boolean): Promise<DownloadSummary> {
    return this.call('resume_saved_session', { retryFailedOnly }, 'Reanudación de descarga');
  }

  pauseDownload(): Promise<void> {
    return this.call('pause_download', {}, 'Pausar descarga');
  }

  discardSavedSession(): Promise<void> {
    return this.call('discard_saved_session', {}, 'Limpiar sesión');
  }

  getDefaultMusicFolder(): Promise<string> {
    return this.call('get_default_music_folder', {}, 'Carpeta por defecto');
  }

  openFolderInExplorer(path: string): Promise<void> {
    return this.call('open_folder_in_explorer', { path }, 'Abrir carpeta');
  }

  openExternalUrl(url: string): Promise<void> {
    return this.call('open_external_url', { url }, 'Abrir enlace');
  }

  async pickDestinationFolder(defaultPath?: string): Promise<string | null> {
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath,
      title: 'Elige la carpeta donde lakai guardará tu música',
    });
    return typeof selected === 'string' ? selected : null;
  }

  async pickCookiesFile(): Promise<string | null> {
    const selected = await open({
      directory: false,
      multiple: false,
      filters: [{ name: 'Cookies', extensions: ['txt'] }],
      title: 'Selecciona tu archivo cookies.txt',
    });
    return typeof selected === 'string' ? selected : null;
  }

  onDependencyProgress(cb: (ev: DependencyProgressEvent) => void): Promise<UnlistenFn> {
    return listen<DependencyProgressEvent>('dependency-progress', (e) => cb(e.payload));
  }

  onDownloadProgress(cb: (ev: DownloadProgressEvent) => void): Promise<UnlistenFn> {
    return listen<DownloadProgressEvent>('download-progress', (e) => cb(e.payload));
  }
}

export const lakaiClient = new LakaiClient();
