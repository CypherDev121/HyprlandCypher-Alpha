<script lang="ts">
  import { app, t } from '../../stores/daemon.svelte';

  function points(values: number[], max = 100): string {
    if (values.length === 0) return '0,30 100,30';
    const step = 100 / Math.max(1, values.length - 1);
    return values
      .map((value, index) => {
        const v = Math.min(max, Math.max(0, Number.isFinite(value) ? value : 0));
        const y = 30 - (v / max) * 28;
        return `${(index * step).toFixed(2)},${y.toFixed(2)}`;
      })
      .join(' ');
  }

  const history = $derived(app.history);
  const metrics = $derived(app.metrics);
  const netMax = $derived(Math.max(512, ...history.net));
</script>

<section class="btop" aria-label={t('widget.btop')}>
  <header class="head">
    <span class="title">{t('widget.btop')}</span>
    <span class="badge">{app.online ? 'live' : 'demo'}</span>
  </header>

  <div class="graphs">
    <div class="graph cpu">
      <div class="meta">
        <span class="name">{t('metrics.cpu')}</span>
        <span class="val">{metrics.cpu.toFixed(1)}%</span>
      </div>
      <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
        <polyline class="line" points={points(history.cpu)} />
        <polygon class="area" points={`0,30 ${points(history.cpu)} 100,30`} />
      </svg>
    </div>

    <div class="graph ram">
      <div class="meta">
        <span class="name">{t('metrics.ram')}</span>
        <span class="val">{metrics.ram.percent.toFixed(1)}%</span>
      </div>
      <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
        <polyline class="line" points={points(history.ram)} />
        <polygon class="area" points={`0,30 ${points(history.ram)} 100,30`} />
      </svg>
    </div>

    <div class="graph gpu">
      <div class="meta">
        <span class="name">{t('metrics.gpu')}</span>
        <span class="val">{metrics.gpu === null ? 'n/a' : `${metrics.gpu.toFixed(1)}%`}</span>
      </div>
      <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
        <polyline class="line" points={points(history.gpu)} />
        <polygon class="area" points={`0,30 ${points(history.gpu)} 100,30`} />
      </svg>
    </div>
  </div>

  <div class="foot">
    <span class="chip net">
      <span class="chip-name">{t('metrics.network')}</span>
      <span class="chip-val">↓ {Math.round(metrics.net.rxKbps)} · ↑ {Math.round(metrics.net.txKbps)} kb/s</span>
    </span>
    {#if metrics.tempC !== null}
      <span class="chip temp">
        <span class="chip-name">{t('metrics.temp')}</span>
        <span class="chip-val">{metrics.tempC.toFixed(0)}°C</span>
      </span>
    {/if}
    {#if metrics.battery}
      <span class="chip batt">
        <span class="chip-name">{t('metrics.battery')}</span>
        <span class="chip-val">{metrics.battery.percent}%</span>
      </span>
    {/if}
  </div>

  <div class="bar-net" aria-hidden="true">
    <span class="rx" style={`width:${Math.min(100, (metrics.net.rxKbps / netMax) * 100)}%`}></span>
  </div>
</section>

<style>
  .btop {
    width: 22rem;
    max-width: 100%;
    padding: 0.85rem 0.95rem 0.75rem;
    border-radius: var(--hypr-radius-window, 16px);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 80%, transparent);
    background: color-mix(in srgb, var(--hypr-surface) calc(var(--hypr-glass-opacity, 0.6) * 100%), transparent);
    backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    -webkit-backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      0 16px 40px rgba(0, 0, 0, 0.4);
    color: var(--hypr-text);
    font-family: var(--hypr-mono, monospace);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.5rem;
    font-family: inherit;
  }

  .title {
    font-size: 0.6875rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--hypr-text-muted);
  }

  .badge {
    font-size: 0.5625rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    padding: 0.0625rem 0.4rem;
    border-radius: 999px;
    border: 1px solid var(--hypr-border);
    color: var(--hypr-accent);
  }

  .graphs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem 0.7rem;
  }

  .graph.cpu {
    grid-column: 1 / -1;
  }

  .meta {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 0.625rem;
    margin-bottom: 0.15rem;
  }

  .name {
    font-weight: 700;
    color: var(--hypr-text-muted);
    letter-spacing: 0.05em;
  }

  .val {
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    color: var(--hypr-text);
  }

  svg {
    width: 100%;
    height: 2.1rem;
    display: block;
    border-radius: 0.375rem;
    background: color-mix(in srgb, var(--hypr-bg) 45%, transparent);
    overflow: visible;
  }

  .line {
    fill: none;
    stroke-width: 1.4;
    vector-effect: non-scaling-stroke;
  }

  .area {
    opacity: 0.18;
  }

  .cpu .line {
    stroke: var(--hypr-accent);
  }
  .cpu .area {
    fill: var(--hypr-accent);
  }
  .ram .line {
    stroke: var(--hypr-info);
  }
  .ram .area {
    fill: var(--hypr-info);
  }
  .gpu .line {
    stroke: var(--hypr-success);
  }
  .gpu .area {
    fill: var(--hypr-success);
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin-top: 0.55rem;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--hypr-surface-alt) 70%, transparent);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 70%, transparent);
    font-size: 0.5625rem;
  }

  .chip-name {
    color: var(--hypr-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    font-weight: 700;
  }

  .chip-val {
    font-variant-numeric: tabular-nums;
  }

  .bar-net {
    margin-top: 0.5rem;
    height: 0.2rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--hypr-border) 65%, transparent);
    overflow: hidden;
  }

  .rx {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--hypr-info), var(--hypr-accent));
    transition: width 500ms cubic-bezier(0.16, 1, 0.3, 1);
  }
</style>
