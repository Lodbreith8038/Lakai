<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore } from '../stores/appStore.svelte';

  const err = $derived(appStore.globalError);
  let showDetail = $state(false);
</script>

{#if err}
  <div class="overlay" role="dialog" aria-modal="true">
    <div class="card modal-box">
      <span class="error-badge">{err.categoryLabel}</span>
      <h3>{err.title}</h3>
      <p class="muted" style="color: var(--text); margin-bottom: 12px;">{err.message}</p>

      <button class="toggle-btn" onclick={() => (showDetail = !showDetail)}>
        {showDetail ? 'Ocultar detalle técnico' : 'Ver detalle técnico'}
      </button>

      {#if showDetail}
        <pre class="detail-box">{err.technicalDetail}</pre>
      {/if}

      <div class="modal-actions">
        {#if err.reportable && err.issueUrl}
          <button
            class="btn-primary"
            onclick={() => lakaiClient.openExternalUrl(err.issueUrl!)}
          >
            Reportar error en el repositorio
          </button>
        {/if}
        <button class="btn-secondary" onclick={() => appStore.clearGlobalError()}>
          Cerrar aviso
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
    z-index: 100;
  }

  .modal-box {
    max-width: 520px;
    width: 100%;
    border-color: var(--wine-light);
  }

  .error-badge {
    display: inline-block;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    padding: 3px 8px;
    border-radius: 5px;
    background: var(--wine-surface);
    color: #ff7b89;
    border: 1px solid var(--wine-light);
    margin-bottom: 8px;
  }

  h3 {
    margin: 0 0 8px;
    font-size: 18px;
  }

  .toggle-btn {
    border: none;
    background: none;
    color: var(--wine-light);
    font-size: 13px;
    font-weight: 600;
    padding: 0;
    margin-bottom: 10px;
  }

  .detail-box {
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 10px;
    font-size: 12px;
    max-height: 150px;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 14px;
    flex-wrap: wrap;
  }
</style>
