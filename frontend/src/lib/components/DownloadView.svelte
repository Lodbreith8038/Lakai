<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore } from '../stores/appStore.svelte';

  const p = $derived(appStore.downloadProgress);
  const failed = $derived(p?.failedTracks ?? []);

  function formatGb(bytes: number): string {
    if (!bytes) return '—';
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }
</script>

{#if p}
  <section class="card">
    <div class="progress-top">
      <div>
        <strong>{p.completedCount} de {p.totalCount} canciones</strong>
        <span class="muted" style="margin-left: 8px;">({p.percent.toFixed(1)}%)</span>
      </div>
      <span class="muted">Libre en disco: {formatGb(p.freeBytesRemaining)} (margen 100 MB)</span>
    </div>

    <div class="progress-track" style="margin: 12px 0;">
      <div class="progress-fill" style="width: {p.percent}%"></div>
    </div>

    {#if p.currentTitle}
      <div class="now-playing">
        {#if p.currentCoverUrl}
          <img src={p.currentCoverUrl} alt="Portada" class="cover" />
        {:else}
          <div class="cover placeholder">♪</div>
        {/if}
        <div>
          <strong style="display: block; font-size: 16px;">{p.currentTitle}</strong>
          <span class="muted" style="display: block;">{p.currentArtist ?? ''}</span>
          <span class="pill-badge" style="margin-top: 6px;">
            {p.currentHasLyrics ? '♪ Con letra incrustada' : p.statusText}
          </span>
        </div>
      </div>
    {:else}
      <p class="muted" style="margin: 6px 0 0;">{p.statusText}</p>
    {/if}

    <div class="controls">
      {#if !appStore.isPaused}
        <button class="btn-secondary" onclick={() => appStore.pauseDownload()}>
          Pausar descarga
        </button>
        <span class="muted">Si apagas o sales, al volver a abrir continuarás exactamente aquí.</span>
      {:else}
        <button class="btn-primary" onclick={() => appStore.resumeDownload(false)}>
          Reanudar descarga
        </button>
        <button class="btn-secondary" onclick={() => appStore.startFreshPlaylist()}>
          Cancelar y empezar otra
        </button>
      {/if}
    </div>
  </section>

  {#if failed.length > 0}
    <section class="card error-section">
      <div class="error-head">
        <div>
          <h3>Lista automática de errores ({failed.length})</h3>
          <span class="muted">
            Canciones afectadas por fallos de red, cortes de energía o errores inesperados.
          </span>
        </div>
        <button
          class="btn-primary"
          disabled={!appStore.isPaused && p.state === 'downloading'}
          onclick={() => appStore.resumeDownload(true)}
        >
          Reintentar lista de errores ({failed.length})
        </button>
      </div>

      <div class="error-list">
        {#each failed as item (item.videoId)}
          <div class="error-row">
            <div>
              <span class="error-type-tag">{item.categoryLabel}</span>
              <strong class="track-name">{item.artist} - {item.title}</strong>
              <small class="muted">{item.errorMessage}</small>
            </div>
            {#if item.reportable && item.issueUrl}
              <button
                class="btn-secondary"
                onclick={() => lakaiClient.openExternalUrl(item.issueUrl!)}
              >
                Reportar en repo
              </button>
            {/if}
          </div>
        {/each}
      </div>
    </section>
  {/if}
{/if}

<style>
  .progress-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .now-playing {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 12px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    margin-top: 10px;
  }

  .cover {
    width: 68px;
    height: 68px;
    border-radius: 8px;
    object-fit: cover;
    border: 1px solid var(--border);
    flex-shrink: 0;
  }

  .cover.placeholder {
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--surface-elevated);
    color: var(--wine-light);
    font-size: 24px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 16px;
    flex-wrap: wrap;
  }

  .error-section {
    border-color: rgba(200, 62, 85, 0.4);
  }

  .error-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
    margin-bottom: 14px;
  }

  .error-head h3 {
    margin: 0 0 2px;
    font-size: 16px;
  }

  .error-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: 280px;
    overflow-y: auto;
  }

  .error-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  .error-type-tag {
    display: inline-block;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    color: #ff7b89;
    background: var(--wine-surface);
    border: 1px solid rgba(200, 62, 85, 0.5);
    border-radius: 4px;
    padding: 2px 7px;
    margin-bottom: 4px;
  }

  .track-name {
    display: block;
    font-size: 14px;
    margin-bottom: 2px;
  }
</style>
