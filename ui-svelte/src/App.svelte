<script lang="ts">
  import { onMount } from 'svelte';
  import TopBar from './lib/components/TopBar.svelte';
  import WidgetLayer from './lib/components/WidgetLayer.svelte';
  import AppLauncher from './lib/components/AppLauncher.svelte';
  import NotificationCenter from './lib/components/NotificationCenter.svelte';
  import SettingsPanel from './lib/components/SettingsPanel.svelte';
  import {
    app,
    closeOverlay,
    cycleLayout,
    disposeDaemon,
    initDaemon,
    reloadConfig,
    setOverlay,
    switchWorkspace,
    toggleTiling,
  } from './lib/stores/daemon.svelte';

  onMount(() => {
    void initDaemon();
    return () => disposeDaemon();
  });

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      if (app.overlay !== null) {
        event.preventDefault();
        closeOverlay();
      }
      return;
    }

    // Alt+Space opens the launcher (same default as config.toml hotkeys.launcher).
    if (event.altKey && (event.code === 'Space' || event.key === ' ')) {
      event.preventDefault();
      setOverlay('launcher');
      return;
    }

    if (event.altKey && event.shiftKey) {
      const key = event.key.toLowerCase();
      if (key === 'l') {
        event.preventDefault();
        void cycleLayout();
      } else if (key === 't') {
        event.preventDefault();
        void toggleTiling();
      } else if (key === 'r') {
        event.preventDefault();
        void reloadConfig();
      }
      return;
    }

    if (event.altKey && !event.shiftKey && !event.ctrlKey && /^[1-5]$/.test(event.key)) {
      event.preventDefault();
      void switchWorkspace(Number(event.key));
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<main class="hypr-root">
  <div class="backdrop" aria-hidden="true"></div>

  <TopBar />

  <WidgetLayer />

  {#if app.overlay === 'launcher'}
    <AppLauncher />
  {/if}

  {#if app.overlay === 'notifications'}
    <NotificationCenter />
  {/if}

  {#if app.overlay === 'settings'}
    <SettingsPanel />
  {/if}
</main>

<style>
  .hypr-root {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    isolation: isolate;
  }

  .backdrop {
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    background:
      radial-gradient(1100px 620px at 12% -10%, color-mix(in srgb, var(--hypr-accent) 22%, transparent), transparent 62%),
      radial-gradient(900px 600px at 105% 20%, color-mix(in srgb, var(--hypr-accent-alt) 20%, transparent), transparent 60%),
      radial-gradient(800px 700px at 50% 120%, color-mix(in srgb, var(--hypr-info) 12%, transparent), transparent 65%),
      linear-gradient(160deg, var(--hypr-bg) 0%, var(--hypr-bg-alt) 55%, var(--hypr-bg) 100%);
  }

  .backdrop::after {
    content: '';
    position: absolute;
    inset: 0;
    background-image: radial-gradient(color-mix(in srgb, var(--hypr-text) 9%, transparent) 1px, transparent 1px);
    background-size: 28px 28px;
    opacity: 0.35;
    mask-image: radial-gradient(circle at 50% 40%, #000 0%, transparent 78%);
    -webkit-mask-image: radial-gradient(circle at 50% 40%, #000 0%, transparent 78%);
  }
</style>
