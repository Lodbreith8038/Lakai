<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore, LIKED_MUSIC_URL } from '../stores/appStore.svelte';
  import type { BrowserKind } from '../types/models';

  const browsers: { id: BrowserKind; label: string }[] = [
    { id: 'chrome', label: 'Chrome' },
    { id: 'edge', label: 'Edge' },
    { id: 'firefox', label: 'Firefox' },
    { id: 'brave', label: 'Brave' },
    { id: 'opera', label: 'Opera' },
  ];

  async function selectBrowser(id: BrowserKind) {
    appStore.selectedBrowser = id;
    appStore.cookiesFile = undefined;
    appStore.integratedLoginOpen = false;
    await appStore.checkBrowserAccount();
  }

  async function pickCookiesFile() {
    const file = await lakaiClient.pickCookiesFile();
    if (file) {
      appStore.cookiesFile = file;
      appStore.integratedLoginOpen = false;
      await appStore.checkBrowserAccount();
    }
  }
</script>

<section class="card">
  <h2>1. Tu navegador y cuenta de YouTube</h2>
  <p class="muted">
    lakai selecciona automáticamente tu navegador predeterminado de Windows y revisa tus cookies. Si
    Windows bloquea la lectura externa en Chrome/Edge, puedes iniciar sesión directo aquí dentro sin
    instalar otro navegador.
  </p>

  <div class="browser-pills">
    {#each browsers as b (b.id)}
      <button
        class="pill-btn"
        class:active={appStore.selectedBrowser === b.id && !appStore.cookiesFile}
        disabled={appStore.loading}
        onclick={() => selectBrowser(b.id)}
      >
        {b.label}
      </button>
    {/each}
    <button
      class="pill-btn"
      class:active={Boolean(appStore.cookiesFile)}
      disabled={appStore.loading}
      onclick={pickCookiesFile}
    >
      {appStore.cookiesFile ? 'Sesión activa / cookies ✓' : 'Cargar cookies.txt...'}
    </button>
  </div>

  <div class="url-field">
    <label for="playlistUrl">Playlist a descargar (por defecto tu lista de Me gusta):</label>
    <div class="url-row">
      <input
        id="playlistUrl"
        type="url"
        bind:value={appStore.playlistUrl}
        placeholder="https://music.youtube.com/playlist?list=LM"
      />
      <button
        class="btn-secondary"
        type="button"
        onclick={() => (appStore.playlistUrl = LIKED_MUSIC_URL)}
      >
        Mis Me gusta
      </button>
    </div>
  </div>
</section>

{#if appStore.accountInfo}
  <section class="card">
    <div class="account-box">
      <div>
        <span class="muted">Cuenta / Canal detectado</span>
        <strong class="account-name">
          {appStore.accountInfo.accountLabel ?? 'Sin sesión verificada'}
          {#if appStore.accountInfo.channelHandle}
            <span class="handle">({appStore.accountInfo.channelHandle})</span>
          {/if}
        </strong>
        <p class="muted" style="margin: 4px 0 0;">{appStore.accountInfo.message}</p>
      </div>

      {#if appStore.accountInfo.authenticated && !appStore.waitingAccountSwitch}
        <div class="confirm-actions">
          <button
            class="btn-secondary"
            disabled={appStore.loading}
            onclick={() => appStore.enterAccountSwitchWait()}
          >
            No, cambiar de cuenta
          </button>
          <button
            class="btn-primary"
            disabled={appStore.loading}
            onclick={() => appStore.confirmAccountAndAnalyze()}
          >
            {appStore.loading ? 'Leyendo playlist...' : 'Sí, descargar desde esta cuenta'}
          </button>
        </div>
      {/if}
    </div>

    {#if appStore.waitingAccountSwitch || !appStore.accountInfo.authenticated}
      <div class="wine-notice" style="margin-top: 16px;">
        {#if appStore.integratedLoginOpen}
          <strong>Inicia sesión en la ventana abierta de lakai</strong>
          Completa tu inicio de sesión de Google en YouTube Music dentro de la ventana que acaba de
          abrirse. Cuando ya veas tu biblioteca o tu lista de Me gusta, pulsa el botón de abajo.
          <div style="margin-top: 12px; display: flex; gap: 10px; flex-wrap: wrap;">
            <button
              class="btn-primary"
              disabled={appStore.loading}
              onclick={() => appStore.captureIntegratedLogin()}
            >
              {appStore.loading ? 'Verificando sesión...' : 'Ya inicié sesión, verificar cuenta'}
            </button>
            <button
              class="btn-secondary"
              disabled={appStore.loading}
              onclick={() => appStore.openIntegratedLogin()}
            >
              Reabrir ventana
            </button>
          </div>
        {:else}
          <strong>Modo espera de cuenta (No cierres lakai)</strong>
          {#if appStore.accountInfo.blockedByBrowserEncryption}
            Windows bloqueó la lectura directa de cookies en este navegador por su cifrado interno.
            Pulsa <strong>"Iniciar sesión directo aquí dentro de lakai"</strong> para conectarte sin
            cambiar de navegador ni exportar nada.
          {:else}
            No cierres lakai para evitar errores. Puedes abrir tu navegador predeterminado para
            cambiar de cuenta y luego cerrarlo por completo, o iniciar sesión directo aquí dentro.
          {/if}

          <div style="margin-top: 12px; display: flex; gap: 10px; flex-wrap: wrap;">
            <button
              class="btn-primary"
              disabled={appStore.loading}
              onclick={() => appStore.openIntegratedLogin()}
            >
              Iniciar sesión directo aquí dentro de lakai
            </button>
            <button
              class="btn-secondary"
              disabled={appStore.loading}
              onclick={() => lakaiClient.openExternalUrl('https://music.youtube.com')}
            >
              Abrir en mi navegador
            </button>
            <button
              class="btn-secondary"
              disabled={appStore.loading}
              onclick={() => appStore.checkBrowserAccount()}
            >
              {appStore.loading ? 'Leyendo cookies...' : 'Ya cambié mi cuenta y reinicié el navegador'}
            </button>
          </div>
        {/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  h2 {
    margin: 0 0 6px;
    font-size: 19px;
  }

  .browser-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 14px 0 18px;
  }

  .pill-btn {
    padding: 8px 14px;
    border-radius: var(--radius-pill);
    background: var(--bg);
    border: 1px solid var(--border);
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 600;
    transition: all 0.15s ease;
  }

  .pill-btn:hover:not(:disabled) {
    border-color: var(--text-muted);
    color: var(--text);
  }

  .pill-btn.active {
    background: var(--wine-surface);
    border-color: var(--wine-light);
    color: var(--text);
  }

  .url-field label {
    display: block;
    font-size: 12px;
    color: var(--text-muted);
    margin-bottom: 6px;
  }

  .url-row {
    display: flex;
    gap: 8px;
  }

  .url-row input {
    flex: 1;
    padding: 10px 12px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-btn);
    font-size: 13px;
  }

  .account-box {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .account-name {
    display: block;
    font-size: 16px;
    margin-top: 4px;
  }

  .handle {
    font-weight: 500;
    color: var(--text-muted);
    font-size: 13px;
  }

  .confirm-actions {
    display: flex;
    gap: 10px;
    justify-content: flex-end;
    flex-wrap: wrap;
  }
</style>
