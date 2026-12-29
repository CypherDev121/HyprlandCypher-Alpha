<script lang="ts">
  import Icon from './Icon.svelte';
  import Pill from './Pill.svelte';
  import { app, t } from '../stores/daemon.svelte';

  const metrics = $derived(app.metrics);

  function clampPercent(value: number | null | undefined): number {
    if (typeof value !== 'number' || !Number.isFinite(value)) return 0;
    return Math.min(100, Math.max(0, value));
  }

  function formatNet(kbps: number): string {
    if (!Number.isFinite(kbps)) return '0';
    if (kbps >= 1024) return `${(kbps / 1024).toFixed(1)}M`;
    return `${Math.round(kbps)}K`;
  }
</script>

<div class="metrics" aria-label={t('bar.workspaces')}>
  <Pill title={`${t('metrics.cpu')} ${metrics.cpu.toFixed(0)}%`}>
    <Icon name="cpu" size={14} />
    <span class="label">{t('metrics.cpu')}</span>
    <span class="value">{metrics.cpu.toFixed(0)}%</span>
    <span class="meter"><span class="fill fill-cpu" style={`width:${clampPercent(metrics.cpu)}%`}></span></span>
  </Pill>

  <Pill title={`${t('metrics.ram')} ${metrics.ram.usedMb} / ${metrics.ram.totalMb} MB`}>
    <Icon name="memory" size={14} />
    <span class="label">{t('metrics.ram')}</span>
    <span class="value">{metrics.ram.percent.toFixed(0)}%</span>
    <span class="meter"><span class="fill fill-ram" style={`width:${clampPercent(metrics.ram.percent)}%`}></span></span>
  </Pill>

  {#if metrics.gpu !== null && metrics.gpu !== undefined}
    <Pill className="optional" title={`${t('metrics.gpu')} ${metrics.gpu.toFixed(0)}%`}>
      <Icon name="gpu" size={14} />
      <span class="label">{t('metrics.gpu')}</span>
      <span class="value">{metrics.gpu.toFixed(0)}%</span>
      <span class="meter"><span class="fill fill-gpu" style={`width:${clampPercent(metrics.gpu)}%`}></span></span>
    </Pill>
  {/if}

  {#if metrics.tempC !== null && metrics.tempC !== undefined}
    <Pill className="optional" title={`${t('metrics.temp')} ${metrics.tempC.toFixed(0)}°C`}>
      <Icon name="temp" size={14} />
      <span class="value">{metrics.tempC.toFixed(0)}°C</span>
    </Pill>
  {/if}

  {#if metrics.battery}
    <Pill className="optional" title={`${t('metrics.battery')} ${metrics.battery.percent}%`}>
      <Icon name="battery" size={14} />
      <span class="value">{metrics.battery.percent}%{metrics.battery.charging ? ' ⚡' : ''}</span>
    </Pill>
  {/if}

  <Pill className="optional" title={t('metrics.network')}>
    <Icon name="network" size={14} />
    <span class="value">↓{formatNet(metrics.net.rxKbps)}</span>
    <span class="value up">↑{formatNet(metrics.net.txKbps)}</span>
  </Pill>
</div>

<style>
  .metrics {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    flex-wrap: nowrap;
  }

  .label {
    color: var(--hypr-text-muted);
    font-weight: 600;
    letter-spacing: 0.02em;
    font-size: 0.6875rem;
  }

  .value {
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    font-size: 0.6875rem;
  }

  .up {
    color: var(--hypr-text-muted);
  }

  .meter {
    width: 2rem;
    height: 0.25rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--hypr-border) 70%, transparent);
    overflow: hidden;
  }

  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    transition: width 600ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .fill-cpu {
    background: linear-gradient(90deg, var(--hypr-accent-alt), var(--hypr-accent));
  }

  .fill-ram {
    background: linear-gradient(90deg, var(--hypr-info), var(--hypr-accent));
  }

  .fill-gpu {
    background: linear-gradient(90deg, var(--hypr-success), var(--hypr-info));
  }

  @media (max-width: 1280px) {
    .optional {
      display: none;
    }
  }

  @media (max-width: 980px) {
    .label {
      display: none;
    }
  }
</style>
