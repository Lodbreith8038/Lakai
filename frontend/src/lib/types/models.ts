export type AppView =
  | 'dependencies'
  | 'account'
  | 'options'
  | 'disk'
  | 'download'
  | 'success';

export type DependencyKind = 'ffmpeg' | 'yt_dlp' | 'deno';
export type DependencyStatus = 'ok' | 'missing' | 'corrupted';
export type BrowserKind = 'firefox' | 'chrome' | 'brave' | 'edge' | 'opera';
export type AudioBitrate = '320' | '192' | '128';

export type ErrorCategory =
  | 'network'
  | 'corrupted_file'
  | 'unexpected_shutdown'
  | 'video_unavailable'
  | 'browser_blocked'
  | 'disk_space'
  | 'dependency'
  | 'unhandled';

export interface ErrorReport {
  category: ErrorCategory;
  categoryLabel: string;
  title: string;
  message: string;
  technicalDetail: string;
  reportable: boolean;
  issueUrl?: string;
}

export interface DependencyInfo {
  kind: DependencyKind;
  name: string;
  description: string;
  status: DependencyStatus;
  path?: string;
  estimatedMb: number;
}

export interface DependencyCheckResult {
  allReady: boolean;
  items: DependencyInfo[];
  estimatedSeconds: number;
  permissionNotice: string;
}

export interface DependencyProgressEvent {
  kind: DependencyKind;
  name: string;
  statusText: string;
  percent: number;
  finished: boolean;
}

export interface AccountInfo {
  browser: BrowserKind;
  authenticated: boolean;
  accountLabel?: string;
  channelHandle?: string;
  blockedByBrowserEncryption: boolean;
  message: string;
}

export interface TrackItem {
  videoId: string;
  url: string;
  rawTitle: string;
  uploader: string;
  artist: string;
  title: string;
  durationSec?: number;
  variant: string;
  normKey: string;
  score: number;
}

export interface DuplicateRecord {
  skippedId: string;
  skippedTitle: string;
  keptId?: string;
  keptTitle?: string;
  reason: string;
}

export interface PlaylistAnalysis {
  playlistTitle: string;
  playlistUrl: string;
  totalFound: number;
  uniqueCount: number;
  duplicatesSkipped: number;
  unavailableCount: number;
  tracks: TrackItem[];
  duplicatesSample: DuplicateRecord[];
}

export interface DownloadOptions {
  includeAudio: boolean;
  bitrate: AudioBitrate;
  includeCover: boolean;
  includeLyrics: boolean;
  includeMetadata: boolean;
  skipDuplicates: boolean;
  skipLongMixes: boolean;
  destinationDir: string;
  allowPartialUntilMargin: boolean;
}

export interface DiskSpaceReport {
  driveLabel: string;
  freeBytes: number;
  reservedMarginBytes: number;
  usableBytes: number;
  estimatedRequiredBytes: number;
  fitsCompletely: boolean;
  estimatedFittingTracks: number;
  totalTracks: number;
}

export interface FailedTrack {
  videoId: string;
  title: string;
  artist: string;
  url: string;
  category: ErrorCategory;
  categoryLabel: string;
  errorMessage: string;
  technicalDetail: string;
  reportable: boolean;
  issueUrl?: string;
}

export interface SessionState {
  activeSession: boolean;
  paused: boolean;
  sleepInhibited: boolean;
  playlistTitle: string;
  playlistUrl: string;
  browser: BrowserKind;
  cookiesFile?: string;
  options: DownloadOptions;
  allTracks: TrackItem[];
  duplicatesSkipped: number;
  downloadedIds: string[];
  downloadedKeys: string[];
  inProgressTrackId?: string;
  failedTracks: FailedTrack[];
  completedSuccessfully: boolean;
  lastUpdated: string;
}

export interface DownloadProgressEvent {
  state: string;
  completedCount: number;
  totalCount: number;
  failedCount: number;
  percent: number;
  currentTitle?: string;
  currentArtist?: string;
  currentCoverUrl?: string;
  currentHasLyrics: boolean;
  freeBytesRemaining: number;
  sleepInhibited: boolean;
  statusText: string;
  failedTracks: FailedTrack[];
}

export interface DownloadSummary {
  savedCount: number;
  duplicatesSkipped: number;
  failedCount: number;
  destinationDir: string;
  bytesUsedEstimate: number;
  stoppedDueToDiskMargin: boolean;
}
