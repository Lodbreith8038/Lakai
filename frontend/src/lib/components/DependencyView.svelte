<script lang="ts">
  import { appStore } from '../stores/appStore.svelte';

  function statusBadge(status: string): string {
    if (status === 'ok') return 'Instalado y sano';
    if (status === 'corrupted') return 'Archivo corrompido (se reparará)';
    return 'Faltante (se descargará)';
  }
</script>

{#if appStore.depCheck}
  <section class="card">
    <h2>Verificando herramientas necesarias</h2>
    <p class="muted">
      lakai revisa primero si ya tienes estas herramientas instaladas y sanas en Windows. Solo
      descargará o reparará las que falten, sin instalar ninguna copia extra de Python.
    </p>

    <div class="dep-list">
      {#each appStore.depCheck.items as dep (dep.kind)}
        <div class="dep-row">
          <div>
            <strong>{dep.name}</strong>
            <span class="dep-desc">{dep.description}</span>
          </div>
          <span class="pill-badge status-{dep.status}">
            {statusBadge(dep.status)}
          </span>
        </div>
      {/each}
    </div>

    {#if appStore.depProgress}
      <div class="progress-block">
        <div class="progress-head">
          <span>{appStore.depProgress.statusText}</span>
          <span>{appStore.depProgress.percent}%</span>
        </div>
        <div class="progress-track">
          <div class="progress-fill" style="width: {appStore.depProgress.percent}%"></div>
        </div>
      </div>
    {/if}

    <div class="wine-notice" style="margin-top: 16px;">
      <strong>Aviso de permisos en Windows</strong>
      {appStore.depCheck.permissionNotice}
    </div>

    <div class="footer-row">
      <span class="muted">
        {#if appStore.depCheck.estimatedSeconds > 0}
          Tiempo aproximado de descarga: ~{appStore.depCheck.estimatedSeconds} segundos
        {:else}
          Todo está verificado.
        {/if}
      </span>

      <button
        class="btn-primary"
        disabled={appStore.loading}
        onclick={() => appStore.installMissingDependencies()}
      >
        {appStore.loading ? 'Descargando y verificando...' : 'Descargar e instalar faltantes'}
      </button>
    </div>
  </section>
{/if}

<style>
  h2 {
    margin: 0 0 6px;
    font-size: 19px;
  }

  .dep-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 16px 0;
  }

  .dep-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 14px;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid var(--border);
  }

  .dep-row strong {
    display: block;
    font-size: 14px;
    margin-bottom: 2px;
  }

  .dep-desc {
    display: block;
    font-size: 12px;
    color: var(--text-muted);
  }

  .status-ok {
    color: var(--ok);
    border-color: rgba(63, 185, 80, 0.35);
  }

  .status-missing {
    color: var(--wine-light);
    border-color: rgba(200, 62, 85, 0.45);
  }

  .status-corrupted {
    color: var(--warn);
    border-color: rgba(210, 153, 34, 0.45);
  }

  .progress-block {
    margin-top: 14px;
  }

  .progress-head {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    margin-bottom: 6px;
  }

  .footer-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 18px;
    flex-wrap: wrap;
  }
</style>
