<script lang="ts">
  import Icon from './Icon.svelte';
  import {
    app,
    closeOverlay,
    previewGap,
    previewOpacity,
    reloadConfig,
    setImage,
    setLayout,
    setLocale,
    setTheme,
    t,
    toggleTiling,
    toggleWidget,
  } from '../stores/daemon.svelte';
  import { WIDGET_NAMES, WIDGET_REGISTRY } from '@hyprlandcypher/shared';
  import type { WidgetName } from '@hyprlandcypher/shared';

  const widgets = WIDGET_NAMES;

  function onLocaleChange(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    void setLocale(value);
  }

  function onGapInput(event: Event): void {
    previewGap(Number((event.currentTarget as HTMLInputElement).value));
  }

  function onOpacityInput(event: Event): void {
    previewOpacity(Number((event.currentTarget as HTMLInputElement).value));
  }

  function onImagePick(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files && input.files[0];
    if (!file) return;
    if (!/^image\/(png|jpeg|webp)$/.test(file.type) || file.size > 1_400_000) {
      input.value = '';
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') void setImage(reader.result);
    };
    reader.readAsDataURL(file);
    input.value = '';
  }

  function swatch(themeId: string): string[] {
    const theme = app.themes.find((item) => item.id === themeId);
    if (!theme) return ['#C9A7FF', '#8B5CF6', '#1A152B'];
    return [theme.colors.accent, theme.colors.accentAlt, theme.colors.bgAlt];
  }

  function widgetLabel(name: WidgetName): string {
    return t(WIDGET_REGISTRY[name].labelKey);
  }
</script>

<div class="overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) closeOverlay(); }}>
  <aside class="panel" role="dialog" aria-modal="true" aria-label={t('settings.title')}>
    <header class="head">
      <div class="title-row">
        <span class="icon"><Icon name="settings" size={16} /></span>
        <h2>{t('settings.title')}</h2>
        <span class={['state', app.online && 'online']}>{app.online ? t('status.running') : 'Demo'}</span>
      </div>
      <button type="button" class="ghost" title={t('common.close')} aria-label={t('common.close')} onclick={() => closeOverlay()}>
        <Icon name="close" size={15} />
      </button>
    </header>

    <div class="hypr-divider"></div>

    <div class="content hypr-scroll">
      <section class="section">
        <h3 class="section-title">{t('settings.language')}</h3>
        <select class="select" aria-label={t('settings.language')} value={app.locale} onchange={onLocaleChange}>
          {#each app.locales as locale (locale.code)}
            <option value={locale.code}>{locale.nativeName} — {locale.name}</option>
          {/each}
        </select>
      </section>

      <section class="section">
        <h3 class="section-title">{t('settings.theme')}</h3>
        <div class="themes" role="listbox" aria-label={t('settings.theme')}>
          {#each app.themes as theme (theme.id)}
            {@const colors = swatch(theme.id)}
            <button
              type="button"
              class={['theme', app.theme.id === theme.id && 'is-active']}
              role="option"
              aria-selected={app.theme.id === theme.id}
              onclick={() => setTheme(theme.id)}
            >
              <span class="swatches" aria-hidden="true">
                <span style={`background:${colors[0]}`}></span>
                <span style={`background:${colors[1]}`}></span>
                <span style={`background:${colors[2]}`}></span>
              </span>
              <span class="theme-name">{theme.name}</span>
              {#if app.theme.id === theme.id}
                <span class="check"><Icon name="check" size={12} /></span>
              {/if}
            </button>
          {/each}
        </div>
      </section>

      <section class="section">
        <h3 class="section-title">{t('settings.layout')}</h3>
        <div class="segmented" role="group" aria-label={t('settings.layout')}>
          <button type="button" class={[app.layout.mode === 'dwindle' && 'is-active']} onclick={() => setLayout('dwindle')}>
            <Icon name="dwindle" size={14} />
            <span>{t('layout.dwindle')}</span>
          </button>
          <button type="button" class={[app.layout.mode === 'master' && 'is-active']} onclick={() => setLayout('master')}>
            <Icon name="master" size={14} />
            <span>{t('layout.master')}</span>
          </button>
        </div>
        <div class="row">
          <span class="row-label">{t('status.tilingOn')} / {t('status.tilingOff')}</span>
          <button
            type="button"
            class={['switch', app.layout.enabled && 'is-on']}
            role="switch"
            aria-checked={app.layout.enabled}
            aria-label={t('status.tilingOn')}
            onclick={() => toggleTiling()}
          >
            <span class="knob"></span>
          </button>
        </div>
      </section>

      <section class="section">
        <h3 class="section-title">{t('settings.gaps')}</h3>
        <div class="row">
          <span class="row-label">{t('settings.gaps')}</span>
          <input
            class="range"
            type="range"
            min="0"
            max="28"
            step="1"
            value={app.config.gaps.inner}
            aria-label={t('settings.gaps')}
            oninput={onGapInput}
          />
          <span class="row-value">{app.config.gaps.inner}px</span>
        </div>
        <div class="row">
          <span class="row-label">{t('settings.opacity')}</span>
          <input
            class="range"
            type="range"
            min="0.2"
            max="1"
            step="0.02"
            value={app.theme.glass.opacity}
            aria-label={t('settings.opacity')}
            oninput={onOpacityInput}
          />
          <span class="row-value">{Math.round(app.theme.glass.opacity * 100)}%</span>
        </div>
      </section>

      <section class="section">
        <h3 class="section-title">{t('settings.widgets')}</h3>
        <div class="widgets">
          {#each widgets as name (name)}
            <div class="widget-row">
              <div class="widget-meta">
                <span class="widget-name">{widgetLabel(name)}</span>
                <span class="widget-desc">{WIDGET_REGISTRY[name].description}</span>
              </div>
              <button
                type="button"
                class={['switch', app.widgets[name] && 'is-on']}
                role="switch"
                aria-checked={app.widgets[name]}
                aria-label={widgetLabel(name)}
                onclick={() => toggleWidget(name, !app.widgets[name])}
              >
                <span class="knob"></span>
              </button>
            </div>
          {/each}
        </div>
      </section>

      <section class="section">
        <h3 class="section-title">{t('widget.fastfetch')}</h3>
        <div class="row">
          <label class="file-btn">
            <Icon name="image" size={14} />
            <span>Choose image…</span>
            <input class="file" type="file" accept="image/png,image/jpeg,image/webp" onchange={onImagePick} />
          </label>
          {#if app.image}
            <button type="button" class="link-btn" onclick={() => setImage(null)}>Remove</button>
          {/if}
        </div>
      </section>

      <section class="section">
        <button type="button" class="reload" onclick={() => reloadConfig()}>
          <Icon name="reload" size={14} />
          <span>{t('common.reload')}</span>
        </button>
      </section>

      {#if app.lastError}
        <p class="error">{app.lastError}</p>
      {/if}
    </div>
  </aside>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 300;
    display: flex;
    justify-content: flex-end;
    background: color-mix(in srgb, var(--hypr-bg) 30%, transparent);
    animation: hypr-fade-in 160ms ease;
  }

  .panel {
    width: min(25rem, 94vw);
    height: 100%;
    display: flex;
    flex-direction: column;
    padding-top: 4.75rem;
    background: color-mix(in srgb, var(--hypr-surface) 88%, transparent);
    backdrop-filter: blur(30px) saturate(1.6);
    -webkit-backdrop-filter: blur(30px) saturate(1.6);
    border-inline-start: 1px solid var(--hypr-border);
    box-shadow: -24px 0 60px rgba(0, 0, 0, 0.5);
    color: var(--hypr-text);
    animation: hypr-slide-in-right 300ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 1rem 0.75rem;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .icon {
    color: var(--hypr-accent);
    display: inline-flex;
  }

  h2 {
    font-size: 0.9375rem;
    font-weight: 700;
    margin: 0;
  }

  .state {
    font-size: 0.5625rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    padding: 0.1rem 0.4rem;
    border-radius: 999px;
    border: 1px solid var(--hypr-border);
    color: var(--hypr-warning);
  }

  .state.online {
    color: var(--hypr-success);
    border-color: color-mix(in srgb, var(--hypr-success) 50%, transparent);
  }

  .ghost {
    width: 1.9rem;
    height: 1.9rem;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 999px;
    border: 1px solid transparent;
    color: var(--hypr-text-muted);
    transition: all 140ms ease;
  }

  .ghost:hover {
    border-color: var(--hypr-border);
    color: var(--hypr-text);
    background: color-mix(in srgb, var(--hypr-surface-alt) 70%, transparent);
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 0.85rem 1rem 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .section-title {
    font-size: 0.625rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--hypr-text-muted);
    margin: 0;
  }

  .select {
    width: 100%;
    padding: 0.5rem 0.65rem;
    border-radius: 0.65rem;
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-surface-alt) 80%, transparent);
    color: var(--hypr-text);
    font-size: 0.8125rem;
  }

  .themes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.4rem;
  }

  .theme {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    padding: 0.5rem;
    border-radius: 0.7rem;
    border: 1px solid color-mix(in srgb, var(--hypr-border) 75%, transparent);
    background: color-mix(in srgb, var(--hypr-surface-alt) 50%, transparent);
    color: var(--hypr-text);
    text-align: start;
    transition: all 160ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .theme:hover {
    border-color: color-mix(in srgb, var(--hypr-accent) 55%, var(--hypr-border));
    transform: translateY(-1px);
  }

  .theme.is-active {
    border-color: var(--hypr-accent);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--hypr-accent) 40%, transparent), 0 0 16px color-mix(in srgb, var(--hypr-accent) 28%, transparent);
  }

  .swatches {
    display: flex;
    gap: 3px;
  }

  .swatches span {
    height: 0.55rem;
    flex: 1;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.12);
  }

  .theme-name {
    font-size: 0.6875rem;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .check {
    position: absolute;
    top: 0.35rem;
    inset-inline-end: 0.35rem;
    width: 1.05rem;
    height: 1.05rem;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--hypr-accent);
    color: #0b0912;
  }

  .segmented {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.35rem;
  }

  .segmented button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    padding: 0.45rem 0.6rem;
    border-radius: 0.65rem;
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-surface-alt) 55%, transparent);
    color: var(--hypr-text-muted);
    font-size: 0.75rem;
    font-weight: 600;
    transition: all 150ms ease;
  }

  .segmented button.is-active {
    color: var(--hypr-text);
    border-color: var(--hypr-accent);
    background: color-mix(in srgb, var(--hypr-accent) 16%, transparent);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-height: 1.9rem;
  }

  .row-label {
    flex: 1;
    font-size: 0.75rem;
    color: var(--hypr-text);
  }

  .row-value {
    font-size: 0.6875rem;
    font-variant-numeric: tabular-nums;
    color: var(--hypr-text-muted);
    min-width: 2.5rem;
    text-align: end;
  }

  .range {
    flex: 1.4;
    accent-color: var(--hypr-accent);
    height: 0.25rem;
  }

  .switch {
    width: 2.35rem;
    height: 1.3rem;
    border-radius: 999px;
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-bg) 55%, transparent);
    position: relative;
    flex: 0 0 auto;
    transition: all 180ms ease;
  }

  .switch.is-on {
    background: color-mix(in srgb, var(--hypr-accent) 45%, transparent);
    border-color: var(--hypr-accent);
  }

  .knob {
    position: absolute;
    top: 50%;
    inset-inline-start: 0.16rem;
    width: 0.9rem;
    height: 0.9rem;
    border-radius: 999px;
    background: var(--hypr-text);
    transform: translateY(-50%);
    transition: inset-inline-start 180ms cubic-bezier(0.34, 1.56, 0.64, 1), background 160ms ease;
  }

  .switch.is-on .knob {
    inset-inline-start: calc(100% - 1.06rem);
    background: #0b0912;
  }

  .widgets {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .widget-row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.5rem 0.6rem;
    border-radius: 0.65rem;
    border: 1px solid color-mix(in srgb, var(--hypr-border) 65%, transparent);
    background: color-mix(in srgb, var(--hypr-surface-alt) 40%, transparent);
  }

  .widget-meta {
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    min-width: 0;
    flex: 1;
  }

  .widget-name {
    font-size: 0.75rem;
    font-weight: 700;
  }

  .widget-desc {
    font-size: 0.6875rem;
    color: var(--hypr-text-muted);
    line-height: 1.35;
  }

  .file-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.4rem 0.65rem;
    border-radius: 0.6rem;
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-surface-alt) 60%, transparent);
    font-size: 0.75rem;
    font-weight: 600;
    cursor: pointer;
    color: var(--hypr-text);
  }

  .file {
    display: none;
  }

  .link-btn {
    font-size: 0.6875rem;
    color: var(--hypr-danger);
    text-decoration: underline;
    background: none;
  }

  .reload {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.45rem;
    padding: 0.55rem 0.75rem;
    border-radius: 0.65rem;
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-surface-alt) 55%, transparent);
    color: var(--hypr-text);
    font-size: 0.75rem;
    font-weight: 600;
    transition: all 150ms ease;
  }

  .reload:hover {
    border-color: var(--hypr-accent);
    color: var(--hypr-accent);
  }

  .error {
    font-size: 0.6875rem;
    color: var(--hypr-danger);
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
