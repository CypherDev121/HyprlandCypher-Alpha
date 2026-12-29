<script lang="ts">
  import MetricsPills from './MetricsPills.svelte';
  import WorkspacePills from './WorkspacePills.svelte';
  import Dock from './Dock.svelte';
  import QuickControls from './QuickControls.svelte';
  import { app } from '../stores/daemon.svelte';
</script>

<header class="topbar" style={`top:${app.config.bar.top}px; left:${app.config.bar.margin}px; right:${app.config.bar.margin}px;`}>
  <div class="side left">
    <div class="group">
      <MetricsPills />
    </div>
  </div>

  <div class="center">
    <div class="group">
      <WorkspacePills />
    </div>
    <Dock />
  </div>

  <div class="side right">
    <div class="group">
      <QuickControls />
    </div>
  </div>
</header>

<style>
  .topbar {
    position: fixed;
    z-index: 100;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 0.75rem;
    pointer-events: none;
    animation: hypr-slide-down 420ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .side {
    display: flex;
    min-width: 0;
  }

  .side.left {
    justify-self: start;
  }

  .side.right {
    justify-self: end;
  }

  .center {
    justify-self: center;
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .group {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.3rem;
    border-radius: var(--hypr-radius-pill, 999px);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 55%, transparent);
    background: color-mix(in srgb, var(--hypr-bg-alt) 35%, transparent);
    backdrop-filter: blur(calc(var(--hypr-glass-blur, 22px) * 0.65));
    -webkit-backdrop-filter: blur(calc(var(--hypr-glass-blur, 22px) * 0.65));
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.28);
    pointer-events: auto;
    min-width: 0;
  }

  @media (max-width: 900px) {
    .topbar {
      grid-template-columns: auto 1fr auto;
    }

    .center {
      justify-self: center;
    }
  }
</style>
