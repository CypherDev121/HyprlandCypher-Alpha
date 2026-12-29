<script lang="ts">
  import Icon from './Icon.svelte';
  import Pill from './Pill.svelte';
  import { app, launchEntry, setOverlay, t } from '../stores/daemon.svelte';

  const entries = $derived(app.launcher.slice(0, 6));
</script>

<div class="dock" role="group" aria-label={t('bar.launcher')}>
  <Pill
    active={app.overlay === 'launcher'}
    onclick={() => setOverlay('launcher')}
    title={`${t('bar.launcher')} (Alt+Space)`}
    label={t('bar.launcher')}
    className="launch-btn"
  >
    <Icon name="launcher" size={15} />
  </Pill>

  <span class="sep" aria-hidden="true"></span>

  {#each entries as entry (entry.id)}
    <Pill onclick={() => launchEntry(entry.id)} title={entry.name} label={entry.name} className="dock-item">
      <Icon name={entry.icon} size={15} />
    </Pill>
  {/each}
</div>

<style>
  .dock {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.25rem;
    border-radius: var(--hypr-radius-pill, 999px);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 70%, transparent);
    background: color-mix(in srgb, var(--hypr-bg-alt) 45%, transparent);
    backdrop-filter: blur(calc(var(--hypr-glass-blur, 22px) * 0.8));
    -webkit-backdrop-filter: blur(calc(var(--hypr-glass-blur, 22px) * 0.8));
  }

  :global(.pill.launch-btn) {
    color: var(--hypr-accent);
  }

  :global(.pill.dock-item) {
    width: 2rem;
    padding: 0;
    justify-content: center;
  }

  .sep {
    width: 1px;
    height: 1.25rem;
    background: var(--hypr-border);
    margin: 0 0.1rem;
  }
</style>
