<script lang="ts">
  import { app, t } from '../../stores/daemon.svelte';

  const image = $derived(app.image ?? app.config.widgetsConfig.image ?? null);

  function formatUptime(totalSeconds: number): string {
    const s = Math.max(0, Math.floor(totalSeconds));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    return `${h}h ${m}m`;
  }

  const rows = $derived([
    { key: 'os', label: 'OS', value: 'Windows 11', color: 'var(--hypr-info)' },
    { key: 'de', label: 'DE', value: `HyprlandCypher ${app.version}`, color: 'var(--hypr-accent)' },
    { key: 'theme', label: 'Theme', value: app.theme.name, color: 'var(--hypr-accent-alt)' },
    { key: 'locale', label: 'Locale', value: app.locale, color: 'var(--hypr-success)' },
    { key: 'layout', label: 'Layout', value: app.layout.mode, color: 'var(--hypr-warning)' },
    { key: 'cpu', label: 'CPU', value: `${app.metrics.cpu.toFixed(0)}%`, color: 'var(--hypr-danger)' },
    {
      key: 'ram',
      label: 'RAM',
      value: `${app.metrics.ram.usedMb} / ${app.metrics.ram.totalMb} MB`,
      color: 'var(--hypr-info)',
    },
    {
      key: 'gpu',
      label: 'GPU',
      value: app.metrics.gpu === null ? 'n/a' : `${app.metrics.gpu.toFixed(0)}%`,
      color: 'var(--hypr-success)',
    },
    { key: 'uptime', label: 'Uptime', value: formatUptime(app.uptimeSecs), color: 'var(--hypr-text-muted)' },
  ]);
</script>

<section class="card" aria-label={t('widget.fastfetch')}>
  <header class="head">
    <span class="title">{t('widget.fastfetch')}</span>
    <span class="host">{t('app.name').toLowerCase()}@windows</span>
  </header>

  <div class="body">
    <div class="visual">
      {#if image}
        <img class="custom" src={image} alt="Custom system image" />
      {:else}
        <div class="logo" aria-hidden="true">
          <span class="glyph">◈</span>
          <span class="hc">HC</span>
        </div>
      {/if}
    </div>

    <dl class="rows">
      {#each rows as row (row.key)}
        <div class="row">
          <dt style={`color:${row.color}`}>{row.label}</dt>
          <dd>{row.value}</dd>
        </div>
      {/each}
    </dl>
  </div>

  <div class="palette" aria-hidden="true">
    <span style="background:var(--hypr-accent)"></span>
    <span style="background:var(--hypr-accent-alt)"></span>
    <span style="background:var(--hypr-info)"></span>
    <span style="background:var(--hypr-success)"></span>
    <span style="background:var(--hypr-warning)"></span>
    <span style="background:var(--hypr-danger)"></span>
  </div>
</section>

<style>
  .card {
    width: 22rem;
    max-width: 100%;
    padding: 0.9rem 1rem;
    border-radius: var(--hypr-radius-window, 16px);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 80%, transparent);
    background: color-mix(in srgb, var(--hypr-surface) calc(var(--hypr-glass-opacity, 0.6) * 100%), transparent);
    backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    -webkit-backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      0 16px 40px rgba(0, 0, 0, 0.4);
    color: var(--hypr-text);
  }

  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.5rem;
    margin-bottom: 0.65rem;
  }

  .title {
    font-size: 0.8125rem;
    font-weight: 700;
    letter-spacing: 0.02em;
    color: var(--hypr-accent);
  }

  .host {
    font-family: var(--hypr-mono, monospace);
    font-size: 0.6875rem;
    color: var(--hypr-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .body {
    display: flex;
    gap: 0.9rem;
    align-items: stretch;
  }

  .visual {
    flex: 0 0 5.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .logo {
    width: 5rem;
    height: 5rem;
    border-radius: 1.1rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    background:
      radial-gradient(circle at 30% 25%, color-mix(in srgb, var(--hypr-accent) 55%, transparent), transparent 65%),
      linear-gradient(140deg, var(--hypr-surface-alt), var(--hypr-bg-alt));
    border: 1px solid color-mix(in srgb, var(--hypr-accent) 55%, transparent);
    box-shadow: 0 0 22px color-mix(in srgb, var(--hypr-accent) 30%, transparent);
  }

  .glyph {
    font-size: 1.5rem;
    line-height: 1;
    color: var(--hypr-accent);
  }

  .hc {
    font-size: 0.75rem;
    font-weight: 800;
    letter-spacing: 0.14em;
    background: linear-gradient(120deg, var(--hypr-accent), var(--hypr-accent-alt));
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .custom {
    width: 5rem;
    height: 5rem;
    object-fit: cover;
    border-radius: 1.1rem;
    border: 1px solid var(--hypr-border);
  }

  .rows {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    font-family: var(--hypr-mono, monospace);
    font-size: 0.6875rem;
  }

  .row {
    display: flex;
    gap: 0.4rem;
    min-width: 0;
  }

  dt {
    flex: 0 0 3.4rem;
    font-weight: 700;
  }

  dd {
    margin: 0;
    color: var(--hypr-text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .palette {
    display: flex;
    gap: 0.25rem;
    margin-top: 0.7rem;
  }

  .palette span {
    height: 0.25rem;
    flex: 1;
    border-radius: 999px;
    opacity: 0.9;
  }
</style>
