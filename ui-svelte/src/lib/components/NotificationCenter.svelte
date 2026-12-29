<script lang="ts">
  import Icon from './Icon.svelte';
  import { app, clearNotifications, closeOverlay, t } from '../stores/daemon.svelte';

  function relativeTime(time: number): string {
    const diff = Math.max(0, Date.now() - time);
    const mins = Math.floor(diff / 60_000);
    if (mins < 1) return 'now';
    if (mins < 60) return `${mins}m`;
    const hours = Math.floor(mins / 60);
    if (hours < 24) return `${hours}h`;
    return `${Math.floor(hours / 24)}d`;
  }

  const items = $derived([...app.notifications].sort((a, b) => b.time - a.time));
  const unread = $derived(items.filter((n) => !n.read).length);
</script>

<div class="overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) closeOverlay(); }}>
  <aside class="panel" role="dialog" aria-modal="true" aria-label={t('bar.notifications')}>
    <header class="head">
      <div class="title-row">
        <span class="icon"><Icon name="bell" size={16} /></span>
        <h2>{t('bar.notifications')}</h2>
        {#if unread > 0}
          <span class="unread">{unread}</span>
        {/if}
      </div>
      <div class="actions">
        <button type="button" class="ghost" title={t('common.cancel')} aria-label={t('common.cancel')} onclick={() => clearNotifications()}>
          <Icon name="close" size={14} />
        </button>
        <button type="button" class="ghost" title={t('common.close')} aria-label={t('common.close')} onclick={() => closeOverlay()}>
          <Icon name="chevron" size={16} />
        </button>
      </div>
    </header>

    <div class="hypr-divider"></div>

    <div class="list hypr-scroll">
      {#if items.length === 0}
        <p class="empty">{t('bar.noNotifications')}</p>
      {:else}
        {#each items as item (item.id)}
          <article class="item level-{item.level}">
            <header class="item-head">
              <span class="dot"></span>
              <h3 class="item-title">{item.title}</h3>
              <time class="time">{relativeTime(item.time)}</time>
            </header>
            <p class="item-body">{item.body}</p>
          </article>
        {/each}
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
    background: color-mix(in srgb, var(--hypr-bg) 25%, transparent);
    animation: hypr-fade-in 160ms ease;
  }

  .panel {
    width: min(22rem, 92vw);
    height: 100%;
    display: flex;
    flex-direction: column;
    padding-top: 4.75rem;
    background: color-mix(in srgb, var(--hypr-surface) 86%, transparent);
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

  .unread {
    font-size: 0.625rem;
    font-weight: 700;
    padding: 0.05rem 0.4rem;
    border-radius: 999px;
    background: linear-gradient(135deg, var(--hypr-accent), var(--hypr-accent-alt));
    color: #0b0912;
  }

  .actions {
    display: flex;
    gap: 0.3rem;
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

  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }

  .empty {
    text-align: center;
    color: var(--hypr-text-muted);
    font-size: 0.8125rem;
    padding: 2rem 1rem;
  }

  .item {
    padding: 0.65rem 0.75rem;
    border-radius: 0.75rem;
    border: 1px solid color-mix(in srgb, var(--hypr-border) 70%, transparent);
    border-inline-start: 3px solid var(--hypr-info);
    background: color-mix(in srgb, var(--hypr-surface-alt) 55%, transparent);
    animation: hypr-pop-in 260ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .item.level-warn {
    border-inline-start-color: var(--hypr-warning);
  }

  .item.level-error {
    border-inline-start-color: var(--hypr-danger);
  }

  .item-head {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    margin-bottom: 0.2rem;
  }

  .dot {
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 999px;
    background: var(--hypr-info);
    flex: 0 0 auto;
  }

  .level-warn .dot {
    background: var(--hypr-warning);
  }

  .level-error .dot {
    background: var(--hypr-danger);
  }

  .item-title {
    font-size: 0.8125rem;
    font-weight: 700;
    margin: 0;
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .time {
    font-size: 0.625rem;
    color: var(--hypr-text-muted);
    flex: 0 0 auto;
  }

  .item-body {
    margin: 0;
    font-size: 0.75rem;
    color: var(--hypr-text-muted);
    line-height: 1.45;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
