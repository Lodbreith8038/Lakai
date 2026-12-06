<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore } from '../stores/appStore.svelte';

  const summary = $derived(appStore.summary);
</script>

{#if summary}
  <section class="card success-card">
    <div class="check-circle">✓</div>
    <h2>Descargas completadas con éxito</h2>
    <p class="muted">
      lakai cumplió con su función. Toda tu música se guardó lista con metadatos, portadas y letras.
    </p>

    <div class="stats">
      <div class="stat">
        <strong>{summary.savedCount}</strong>
        <span>Canciones guardadas</span>
      </div>
      <div class="stat">
        <strong>{summary.duplicatesSkipped}</strong>
        <span>Repetidas omitidas</span>
      </div>
      <div class="stat">
        <strong>{summary.failedCount}</strong>
        <span>Errores pendientes</span>
      </div>
    </div>

    <div class="actions">
      <button
        class="btn-primary"
        onclick={() => lakaiClient.openFolderInExplorer(summary.destinationDir)}
      >
        Abrir carpeta en Windows
      </button>
      <button class="btn-secondary" onclick={() => appStore.startFreshPlaylist()}>
        Descargar otra playlist
      </button>
    </div>
  </section>
{/if}

<style>
  .success-card {
    text-align: center;
    padding: 32px 24px;
  }

  .check-circle {
    width: 56px;
    height: 56px;
    margin: 0 auto 14px;
    border-radius: 50%;
    background: var(--wine-surface);
    border: 2px solid var(--wine-light);
    color: var(--wine-light);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 26px;
    font-weight: 800;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 22px;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin: 22px 0;
  }

  .stat {
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 14px;
  }

  .stat strong {
    display: block;
    font-size: 22px;
  }

  .stat span {
    font-size: 12px;
    color: var(--text-muted);
  }

  .actions {
    display: flex;
    justify-content: center;
    gap: 12px;
    flex-wrap: wrap;
  }
</style>
