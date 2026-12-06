<script lang="ts">
  import { appStore } from '../stores/appStore.svelte';

  const stepLabel = $derived.by(() => {
    switch (appStore.view) {
      case 'dependencies':
        return 'Inicio · Dependencias del sistema';
      case 'account':
        return 'Paso 1 de 4 · Cuenta de YouTube';
      case 'options':
        return 'Paso 2 de 4 · Datos y Carpeta';
      case 'disk':
        return 'Paso 3 de 4 · Espacio en Disco';
      case 'download':
        return 'Paso 4 de 4 · Descarga en curso';
      case 'success':
        return 'Completado';
    }
  });

  const sleepActive = $derived(
    appStore.view === 'download' && (appStore.downloadProgress?.sleepInhibited ?? false)
  );
</script>

<header class="top-header">
  <div class="brand">
    <span class="dot"></span>
    <span class="name">lakai</span>
  </div>

  <div class="header-meta">
    {#if sleepActive}
      <span class="pill-badge sleep-pill">● Suspensión bloqueada</span>
    {/if}
    <span class="step-label">{stepLabel}</span>
  </div>
</header>

<style>
  .top-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 24px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .dot {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--wine-light);
    box-shadow: 0 0 12px rgba(200, 62, 85, 0.45);
  }

  .name {
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.03em;
  }

  .header-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .step-label {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .sleep-pill {
    color: var(--ok);
    border-color: rgba(63, 185, 80, 0.35);
    background: rgba(63, 185, 80, 0.08);
  }
</style>
