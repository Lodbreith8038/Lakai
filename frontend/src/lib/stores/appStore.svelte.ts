import { lakaiClient } from '../api/lakaiClient';
import type {
  AccountInfo,
  AppView,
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
} from '../types/models';

export const LIKED_MUSIC_URL = 'https://music.youtube.com/playlist?list=LM';

/**
 * Store central reactivo (Svelte 5 Runes) orientado a objetos.
 * Controla las transiciones de flujo, recuperación tras apagado y reporte global de errores.
 */
class AppStore {
  view = $state<AppView>('dependencies');
  loading = $state(false);
  globalError = $state<ErrorReport | null>(null);

  // Paso 0: Dependencias
  depCheck = $state<DependencyCheckResult | null>(null);
  depProgress = $state<DependencyProgressEvent | null>(null);

  // Paso 1: Navegador y cuenta
  selectedBrowser = $state<BrowserKind>('chrome');
  cookiesFile = $state<string | undefined>(undefined);
  playlistUrl = $state<string>(LIKED_MUSIC_URL);
  accountInfo = $state<AccountInfo | null>(null);
  waitingAccountSwitch = $state(false);
  integratedLoginOpen = $state(false);

  // Paso 2: Opciones y carpeta
  analysis = $state<PlaylistAnalysis | null>(null);
  options = $state<DownloadOptions>({
    includeAudio: true,
    bitrate: '320',
    includeCover: true,
    includeLyrics: true,
    includeMetadata: true,
    skipDuplicates: true,
    skipLongMixes: true,
    destinationDir: '',
    allowPartialUntilMargin: false,
  });

  // Paso 3: Espacio en disco
  diskReport = $state<DiskSpaceReport | null>(null);

  // Paso 4 y 5: Descarga, pausa, errores y éxito
  recoverableSession = $state<SessionState | null>(null);
  downloadProgress = $state<DownloadProgressEvent | null>(null);
  summary = $state<DownloadSummary | null>(null);
  isPaused = $state(false);

  async bootstrap(): Promise<void> {
    this.loading = true;
    try {
      const defaultFolder = await lakaiClient.getDefaultMusicFolder();
      this.options.destinationDir = defaultFolder;

      const deps = await lakaiClient.checkDependencies();
      this.depCheck = deps;
      if (!deps.allReady) {
        this.view = 'dependencies';
        return;
      }

      await this.continueAfterDependencies();
    } catch (err) {
      this.captureError(err);
    } finally {
      this.loading = false;
    }
  }

  async installMissingDependencies(): Promise<void> {
    this.loading = true;
    const unlisten = await lakaiClient.onDependencyProgress((ev) => {
      this.depProgress = ev;
    });
    try {
      const res = await lakaiClient.installMissingDependencies();
      this.depCheck = res;
      if (res.allReady) {
        await this.continueAfterDependencies();
      }
    } catch (err) {
      this.captureError(err);
    } finally {
      unlisten();
      this.loading = false;
    }
  }

  async continueAfterDependencies(): Promise<void> {
    const saved = await lakaiClient.checkRecoverableSession();
    if (saved) {
      this.recoverableSession = saved;
      this.options = { ...saved.options };
      this.isPaused = saved.paused;
      this.downloadProgress = {
        state: 'paused',
        completedCount: saved.downloadedIds.length,
        totalCount: saved.allTracks.length,
        failedCount: saved.failedTracks.length,
        percent:
          saved.allTracks.length > 0
            ? (saved.downloadedIds.length / saved.allTracks.length) * 100
            : 0,
        currentTitle: undefined,
        currentArtist: undefined,
        currentCoverUrl: undefined,
        currentHasLyrics: false,
        freeBytesRemaining: 0,
        sleepInhibited: false,
        statusText:
          saved.failedTracks.length > 0
            ? 'Sesión recuperada. Revisa las pistas interrumpidas o continúa la descarga.'
            : 'Sesión pausada lista para continuar exactamente donde quedó.',
        failedTracks: saved.failedTracks,
      };
      this.view = 'download';
      return;
    }

    this.view = 'account';
    try {
      this.selectedBrowser = await lakaiClient.detectDefaultBrowser();
    } catch {
      this.selectedBrowser = 'chrome';
    }
    await this.checkBrowserAccount();
  }

  async openIntegratedLogin(): Promise<void> {
    try {
      await lakaiClient.openIntegratedLogin();
      this.integratedLoginOpen = true;
    } catch (err) {
      this.captureError(err);
    }
  }

  async captureIntegratedLogin(): Promise<void> {
    this.loading = true;
    try {
      const [cookiePath, info] = await lakaiClient.captureIntegratedCookies(this.selectedBrowser);
      this.cookiesFile = cookiePath;
      this.accountInfo = info;
      this.integratedLoginOpen = false;
      if (info.authenticated) {
        this.waitingAccountSwitch = false;
      }
    } catch (err) {
      this.captureError(err);
    } finally {
      this.loading = false;
    }
  }

  async checkBrowserAccount(): Promise<void> {
    this.loading = true;
    try {
      this.accountInfo = await lakaiClient.inspectBrowserAccount(
        this.selectedBrowser,
        this.cookiesFile
      );
      if (this.accountInfo.authenticated) {
        this.waitingAccountSwitch = false;
      }
    } catch (err) {
      this.captureError(err);
    } finally {
      this.loading = false;
    }
  }

  enterAccountSwitchWait(): void {
    this.waitingAccountSwitch = true;
  }

  async confirmAccountAndAnalyze(): Promise<void> {
    this.loading = true;
    try {
      this.analysis = await lakaiClient.analyzePlaylist({
        playlistUrl: this.playlistUrl,
        browser: this.selectedBrowser,
        cookiesFile: this.cookiesFile,
        skipDuplicates: this.options.skipDuplicates,
        skipLongMixes: this.options.skipLongMixes,
      });
      this.view = 'options';
    } catch (err) {
      this.captureError(err);
    } finally {
      this.loading = false;
    }
  }

  async reanalyzeWithCurrentOptions(): Promise<void> {
    if (!this.analysis) return;
    await this.confirmAccountAndAnalyze();
  }

  async checkDiskAndProceed(): Promise<void> {
    if (!this.analysis) return;
    this.loading = true;
    try {
      this.diskReport = await lakaiClient.inspectDiskSpace(
        this.analysis.uniqueCount,
        this.options
      );
      this.view = 'disk';
    } catch (err) {
      this.captureError(err);
    } finally {
      this.loading = false;
    }
  }

  async startDownload(allowPartial: boolean): Promise<void> {
    if (!this.analysis) return;
    this.options.allowPartialUntilMargin = allowPartial;
    this.isPaused = false;
    this.view = 'download';

    const unlisten = await lakaiClient.onDownloadProgress((ev) => {
      this.downloadProgress = ev;
      if (ev.state === 'paused' || ev.state === 'disk_limit') {
        this.isPaused = true;
      }
    });

    try {
      const res = await lakaiClient.startPlaylistDownload({
        playlistTitle: this.analysis.playlistTitle,
        playlistUrl: this.analysis.playlistUrl,
        browser: this.selectedBrowser,
        cookiesFile: this.cookiesFile,
        options: this.options,
        tracks: this.analysis.tracks,
        duplicatesSkipped: this.analysis.duplicatesSkipped,
      });
      this.summary = res;
      if (res.failedCount === 0 && !this.isPaused && !res.stoppedDueToDiskMargin) {
        this.view = 'success';
      }
    } catch (err) {
      this.captureError(err);
    } finally {
      unlisten();
    }
  }

  async resumeDownload(retryFailedOnly: boolean): Promise<void> {
    this.isPaused = false;
    this.view = 'download';

    const unlisten = await lakaiClient.onDownloadProgress((ev) => {
      this.downloadProgress = ev;
      if (ev.state === 'paused' || ev.state === 'disk_limit') {
        this.isPaused = true;
      }
    });

    try {
      const res = await lakaiClient.resumeSavedSession(retryFailedOnly);
      this.summary = res;
      if (res.failedCount === 0 && !this.isPaused && !res.stoppedDueToDiskMargin) {
        this.view = 'success';
      }
    } catch (err) {
      this.captureError(err);
    } finally {
      unlisten();
    }
  }

  async pauseDownload(): Promise<void> {
    try {
      await lakaiClient.pauseDownload();
      this.isPaused = true;
    } catch (err) {
      this.captureError(err);
    }
  }

  async startFreshPlaylist(): Promise<void> {
    try {
      await lakaiClient.discardSavedSession();
      this.recoverableSession = null;
      this.downloadProgress = null;
      this.summary = null;
      this.analysis = null;
      this.view = 'account';
    } catch (err) {
      this.captureError(err);
    }
  }

  captureError(err: unknown): void {
    if (err && typeof err === 'object' && 'category' in err && 'message' in err) {
      this.globalError = err as ErrorReport;
      return;
    }
    this.globalError = {
      category: 'unhandled',
      categoryLabel: 'Error no controlado',
      title: 'Error inesperado en la interfaz',
      message:
        'Ocurrió un error inesperado en lakai. Puedes reportarlo en el repositorio para corregirlo.',
      technicalDetail: err instanceof Error ? err.stack || err.message : String(err),
      reportable: true,
    };
  }

  clearGlobalError(): void {
    this.globalError = null;
  }
}

export const appStore = new AppStore();
