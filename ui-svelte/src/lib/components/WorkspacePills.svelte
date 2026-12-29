<script lang="ts">
  import Pill from './Pill.svelte';
  import { app, switchWorkspace, t } from '../stores/daemon.svelte';

  const workspaces = $derived(
    app.workspaces.length >= 5
      ? app.workspaces
      : [...app.workspaces, ...Array.from({ length: 5 - app.workspaces.length }, (_, i) => ({
          id: app.workspaces.length + i + 1,
          name: String(app.workspaces.length + i + 1),
          active: false,
          windows: 0,
        }))],
  );
</script>

<div class="workspaces" role="group" aria-label={t('bar.workspaces')}>
  {#each workspaces as ws (ws.id)}
    <Pill
      active={ws.active || ws.id === app.activeWorkspace}
      onclick={() => switchWorkspace(ws.id)}
      title={`${t('bar.workspaces')} ${ws.name}`}
      label={`${t('bar.workspaces')} ${ws.name}`}
      className="ws"
    >
      <span class="num">{ws.name}</span>
      {#if ws.windows > 0}
        <span class="dots" aria-hidden="true">
          {#each Array.from({ length: Math.min(ws.windows, 3) }) as _, index (index)}
            <span class="dot"></span>
          {/each}
        </span>
      {/if}
    </Pill>
  {/each}
</div>

<style>
  .workspaces {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  :global(.pill.ws) {
    height: 2rem;
    min-width: 2.25rem;
    padding: 0 0.55rem;
    justify-content: center;
    position: relative;
  }

  .num {
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    font-size: 0.8125rem;
  }

  .dots {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }

  .dot {
    width: 4px;
    height: 4px;
    border-radius: 999px;
    background: var(--hypr-accent);
    opacity: 0.85;
  }
</style>
