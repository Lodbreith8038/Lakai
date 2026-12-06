<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore } from '../stores/appStore.svelte';

  const estimatedGb = $derived.by(() => {
    const count = appStore.analysis?.uniqueCount ?? 0;
    const perTrack =
      appStore.options.bitrate === '320'
        ? 7.2
        : appStore.options.bitrate === '192'
          ? 4.3
          : 2.9;
    const extra =
      (appStore.options.includeCover ? 0.22 : 0) + (appStore.options.includeLyrics ? 0.004 : 0);
    return ((count * (perTrack + extra)) / 1024).toFixed(2);
  });

  async function chooseFolder() {
    const picked = await lakaiClient.pickDestinationFolder(appStore.options.destinationDir);
    if (picked) {
      appStore.options.destinationDir = picked;
    }
  }
</script>

{#if appStore.analysis}
  <section class="card">
    <div class="summary-strip">
      <div>
        <h2>{appStore.analysis.playlistTitle}</h2>
        <span class="muted">
          {appStore.analysis.totalFound} pistas en YouTube ·
          <strong style="color: var(--text);">{appStore.analysis.uniqueCount} únicas</strong> ·
          {appStore.analysis.duplicatesSkipped} repetidas omitidas
        </span>
      </div>
      <button class="btn-secondary" onclick={() => (appStore.view = 'account')}>
        ← Cambiar cuenta
      </button>
    </div>
  </section>

  <section class="card">
    <h3>Qué datos incluir (ahorra espacio desmarcando lo que no necesites)</h3>

    <div class="checks">
      <div class="check-row">
        <label class="locked">
          <input type="checkbox" checked disabled />
          <span>
            <strong>Música MP3 (Obligatorio)</strong>
            <small>La calidad en kbps es lo que más espacio define en el disco.</small>
          </span>
        </label>

        <select bind:value={appStore.options.bitrate} class="bitrate-select">
          <option value="320">320 kbps (Máxima calidad)</option>
          <option value="192">192 kbps (Ahorra ~40% espacio)</option>
          <option value="128">128 kbps (Muy ligero)</option>
        </select>
      </div>

      <label class="check-row">
        <input type="checkbox" bind:checked={appStore.options.includeCover} />
        <span>
          <strong>Portada cuadrada HD</strong>
          <small>Incrusta carátula 1000×1000 en cada canción (~220 KB por tema).</small>
        </span>
      </label>

      <label class="check-row">
        <input type="checkbox" bind:checked={appStore.options.includeLyrics} />
        <span>
          <strong>Letras sincronizadas (.lrc + incrustadas)</strong>
          <small>Incluye letras para el reproductor (~4 KB por tema).</small>
        </span>
      </label>

      <label class="check-row">
        <input type="checkbox" bind:checked={appStore.options.includeMetadata} />
        <span>
          <strong>Metadatos oficiales (Autor, Álbum, Año, Género, N° pista)</strong>
          <small>No ocupa espacio extra; desmarcarlo acelera un poco la descarga.</small>
        </span>
      </label>

      <label class="check-row">
        <input
          type="checkbox"
          bind:checked={appStore.options.skipDuplicates}
          onchange={() => appStore.reanalyzeWithCurrentOptions()}
        />
        <span>
          <strong>Omitir canciones repetidas</strong>
          <small>Conserva la versión oficial de estudio y respeta Remix / Live / Acoustic.</small>
        </span>
      </label>

      <label class="check-row">
        <input
          type="checkbox"
          bind:checked={appStore.options.skipLongMixes}
          onchange={() => appStore.reanalyzeWithCurrentOptions()}
        />
        <span>
          <strong>Omitir videos largos o mixes (&gt; 15 min)</strong>
          <small>Evita que compilaciones de 1 hora ocupen cientos de megas.</small>
        </span>
      </label>
    </div>
  </section>

  <section class="card">
    <h3>Carpeta de destino en Windows</h3>
    <div class="folder-row">
      <input
        type="text"
        bind:value={appStore.options.destinationDir}
        placeholder="Ej: D:\Mi Música\Lakai"
      />
      <button class="btn-secondary" onclick={chooseFolder}>Elegir carpeta...</button>
    </div>

    <div class="footer-row">
      <span class="muted">
        Peso estimado: <strong style="color: var(--text);">~{estimatedGb} GB</strong>
        ({appStore.analysis.uniqueCount} canciones)
      </span>
      <button
        class="btn-primary"
        disabled={appStore.loading || !appStore.options.destinationDir.trim()}
        onclick={() => appStore.checkDiskAndProceed()}
      >
        {appStore.loading ? 'Calculando espacio...' : 'Verificar espacio y continuar →'}
      </button>
    </div>
  </section>
{/if}

<style>
  h2 {
    margin: 0 0 4px;
    font-size: 18px;
  }

  h3 {
    margin: 0 0 12px;
    font-size: 15px;
  }

  .summary-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .checks {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .check-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 11px 13px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    cursor: pointer;
  }

  .check-row label.locked {
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: default;
  }

  label.check-row {
    justify-content: flex-start;
  }

  .check-row input[type='checkbox'] {
    accent-color: var(--wine-light);
    width: 17px;
    height: 17px;
    flex-shrink: 0;
  }

  .check-row span strong {
    display: block;
    font-size: 14px;
  }

  .check-row span small {
    display: block;
    font-size: 12px;
    color: var(--text-muted);
    margin-top: 2px;
  }

  .bitrate-select {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-btn);
    padding: 8px 10px;
    font-size: 13px;
    font-weight: 600;
  }

  .folder-row {
    display: flex;
    gap: 10px;
  }

  .folder-row input {
    flex: 1;
    padding: 10px 12px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-btn);
    font-size: 13px;
  }

  .footer-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 16px;
    flex-wrap: wrap;
  }
</style>
