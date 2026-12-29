<script lang="ts">
  import Icon from './Icon.svelte';
  import Pill from './Pill.svelte';
  import {
    app,
    cycleLayout,
    cycleTheme,
    setOverlay,
    t,
    toggleTiling,
  } from '../stores/daemon.svelte';

  const unread = $derived(app.notifications.filter((n) => !n.read).length);
  const layoutLabel = $derived(app.layout.mode === 'master' ? t('layout.master') : t('layout.dwindle'));
  const langLabel = $derived((app.locale || 'en').split('-')[0].toUpperCase());
</script>

<div class="quick" role="group" aria-label={t('settings.title')}>
  <Pill
    active={app.layout.enabled}
    onclick={() => toggleTiling()}
    title={app.layout.enabled ? t('status.tilingOn') : t('status.tilingOff')}
    label={app.layout.enabled ? t('status.tilingOn') : t('status.tilingOff')}
  >
    <Icon name="tiling" size={14} />
    <span class="text">{app.layout.enabled ? t('status.tilingOn') : t('status.tilingOff')}</span>
  </Pill>

  <Pill onclick={() => cycleLayout()} title={`${t('settings.layout')}: ${layoutLabel}`} label={t('settings.layout')} className="layout">
    <Icon name={app.layout.mode === 'master' ? 'master' : 'dwindle'} size={14} />
    <span class="text">{layoutLabel}</span>
  </Pill>

  <Pill onclick={() => cycleTheme()} title={`${t('settings.theme')}: ${app.theme.name}`} label={t('settings.theme')} className="icon-only">
    <Icon name="palette" size={15} />
  </Pill>

  <Pill onclick={() => setOverlay('settings')} title={`${t('settings.language')}: ${app.locale}`} label={t('settings.language')} className="icon-only">
    <Icon name="globe" size={14} />
    <span class="lang">{langLabel}</span>
  </Pill>

  <Pill
    active={app.overlay === 'notifications'}
    onclick={() => setOverlay('notifications')}
    title={t('bar.notifications')}
    label={t('bar.notifications')}
    className="icon-only bell"
  >
    <Icon name="bell" size={15} />
    {#if unread > 0}
      <span class="badge">{unread > 9 ? '9+' : unread}</span>
    {/if}
  </Pill>

  <Pill
    active={app.overlay === 'settings'}
    onclick={() => setOverlay('settings')}
    title={t('bar.settings')}
    label={t('bar.settings')}
    className="icon-only"
  >
    <Icon name="settings" size={15} />
  </Pill>
</div>

<style>
  .quick {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }

  .text {
    font-size: 0.6875rem;
    font-weight: 600;
    letter-spacing: 0.01em;
  }

  .lang {
    font-size: 0.625rem;
    font-weight: 700;
    letter-spacing: 0.04em;
  }

  :global(.pill.icon-only) {
    padding: 0 0.55rem;
    gap: 0.25rem;
    position: relative;
  }

  .bell {
    overflow: visible;
  }

  .badge {
    position: absolute;
    top: -0.3rem;
    right: -0.3rem;
    min-width: 1rem;
    height: 1rem;
    padding: 0 0.2rem;
    border-radius: 999px;
    background: linear-gradient(135deg, var(--hypr-accent), var(--hypr-accent-alt));
    color: #0b0912;
    font-size: 0.5625rem;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 0 10px color-mix(in srgb, var(--hypr-accent) 65%, transparent);
    animation: hypr-pop-in 240ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }

  @media (max-width: 1180px) {
    .text {
      display: none;
    }
  }
</style>
