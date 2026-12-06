<script lang="ts">
  import { appStore } from '../stores/appStore.svelte';

  function formatSize(bytes: number): string {
    const gb = bytes / (1024 * 1024 * 1024);
    if (gb >= 1) return `${gb.toFixed(2)} GB`;
    const mb = bytes / (1024 * 1024);
    return `${mb.toFixed(0)} MB`;
  }

  const usagePercent = $derived.by(() => {
    const r = appStore.diskReport;
    if (!r || r.usableBytes === 0) return 100;
    return Math.min(100, (r.estimatedRequiredBytes / r.usableBytes) * 100);
  });
</script>

{#if appStore.diskReport}
  <section class="card">
    <div class="disk-head">
      <h2>Verificación de espacio en disco ({appStore.diskReport.driveLabel})</h2>
      <span class="pill-badge" style="color: var(--wine-light); border-color: var(--wine-light);">
        Margen reservado: 100 MB libres
      </span>
    </div>

    <div class="progress-track" style="margin: 14px 0;">
      <div class="progress-fill" style="width: {usagePercent}%"></div>
    </div>

    <div class="stats-grid">
      <div class="stat-box">
        <span class="muted">Espacio requerido</span>
        <strong>{formatSize(appStore.diskReport.estimatedRequiredBytes)}</strong>
        <small class="muted">{appStore.diskReport.totalTracks} canciones</small>
      </div>
      <div class="stat-box">
        <span class="muted">Espacio disponible (usable)</span>
        <strong>{formatSize(appStore.diskReport.usableBytes)}</strong>
        <small class="muted">Libre real: {formatSize(appStore.diskReport.freeBytes)}</small>
      </div>
    </div>

    {#if !appStore.diskReport.fitsCompletely}
      <div class="wine-notice" style="margin-top: 16px;">
        <strong>Espacio insuficiente para descargar toda la playlist completa</strong>
        El disco no alcanza para las {appStore.diskReport.totalTracks} canciones, pero puedes
        descargar aproximadamente <strong>{appStore.diskReport.estimatedFittingTracks} canciones</strong>
        hasta respetar el margen de seguridad de 100 MB, o volver atrás para bajar los kbps o
        desmarcar portadas.
      </div>
    {/if}

    <div class="actions">
      <button class="btn-secondary" onclick={() => (appStore.view = 'options')}>
        ← Volver atrás y reducir peso
      </button>

      {#if appStore.diskReport.fitsCompletely}
        <button class="btn-primary" onclick={() => appStore.startDownload(false)}>
          Iniciar descarga completa →
        </button>
      {:else}
        <button
          class="btn-primary"
          disabled={appStore.diskReport.estimatedFittingTracks === 0}
          onclick={() => appStore.startDownload(true)}
        >
          Descargar hasta donde alcance el espacio
        </button>
      {/if}
    </div>
  </section>
{/if}

<style>
  .disk-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  h2 {
    margin: 0;
    font-size: 18px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .stat-box {
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 14px;
  }

  .stat-box strong {
    display: block;
    font-size: 22px;
    margin: 4px 0;
  }

  .actions {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    margin-top: 20px;
    flex-wrap: wrap;
  }
</style>
