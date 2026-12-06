<script lang="ts">
  import { lakaiClient } from '../api/lakaiClient';
  import { appStore, LIKED_MUSIC_URL } from '../stores/appStore.svelte';
  import type { BrowserKind } from '../types/models';

  const browsers: { id: BrowserKind; label: string }[] = [
    { id: 'firefox', label: 'Firefox' },
    { id: 'chrome', label: 'Chrome' },
    { id: 'brave', label: 'Brave' },
    { id: 'edge', label: 'Edge' },
    { id: 'opera', label: 'Opera' },
  ];

  async function selectBrowser(id: BrowserKind) {
    appStore.selectedBrowser = id;
    appStore.cookiesFile = undefined;
    await appStore.checkBrowserAccount();
  }

  async function pickCookiesFile() {
    const file = await lakaiClient.pickCookiesFile();
    if (file) {
      appStore.cookiesFile = file;
      await appStore.checkBrowserAccount();
    }
  }
</script>

<section class="card">
  <h2>1. Elige tu navegador y verifica tu cuenta</h2>
  <p class="muted">
    Selecciona el navegador donde tienes abierta tu cuenta de YouTube. lakai leerá tus cookies para
    confirmar de qué cuenta descargarás la playlist.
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
      {appStore.cookiesFile ? 'cookies.txt cargado ✓' : 'Usar cookies.txt...'}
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
        <strong>Modo espera de cambio de cuenta</strong>
        No cierres lakai para evitar errores en ejecución. Abre tu navegador, cambia a la cuenta de
        Google correcta en <em>music.youtube.com</em> y <strong>cierra el navegador por completo</strong>
        para que se guarden las cookies.
        {#if appStore.accountInfo.blockedByBrowserEncryption}
          <div style="margin-top: 8px; color: #f5c2c7;">
            Consejo Windows: Chrome/Edge a veces bloquean la lectura externa de cookies. Si persiste,
            usa <strong>Firefox</strong> o carga un archivo <strong>cookies.txt</strong>.
          </div>
        {/if}

        <div style="margin-top: 12px; display: flex; gap: 10px; flex-wrap: wrap;">
          <button
            class="btn-primary"
            disabled={appStore.loading}
            onclick={() => appStore.checkBrowserAccount()}
          >
            {appStore.loading ? 'Leyendo cookies...' : 'Ya cambié mi cuenta y reinicié el navegador'}
          </button>
        </div>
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
