<script lang="ts">
  import { onMount } from 'svelte';

  import AccountView from './lib/components/AccountView.svelte';
  import DependencyView from './lib/components/DependencyView.svelte';
  import DiskSpaceView from './lib/components/DiskSpaceView.svelte';
  import DownloadView from './lib/components/DownloadView.svelte';
  import ErrorModal from './lib/components/ErrorModal.svelte';
  import Header from './lib/components/Header.svelte';
  import OptionsFolderView from './lib/components/OptionsFolderView.svelte';
  import SuccessView from './lib/components/SuccessView.svelte';
  import { appStore } from './lib/stores/appStore.svelte';

  onMount(() => {
    appStore.bootstrap();
  });
</script>

<main class="app-shell">
  <Header />

  {#if appStore.view === 'dependencies'}
    <DependencyView />
  {:else if appStore.view === 'account'}
    <AccountView />
  {:else if appStore.view === 'options'}
    <OptionsFolderView />
  {:else if appStore.view === 'disk'}
    <DiskSpaceView />
  {:else if appStore.view === 'download'}
    <DownloadView />
  {:else if appStore.view === 'success'}
    <SuccessView />
  {/if}
</main>

<ErrorModal />
