<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { app, closeOverlay, launchEntry, t } from '../stores/daemon.svelte';

  let query = $state('');
  let selected = $state(0);
  let input: HTMLInputElement | undefined = $state();

  const results = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const entries = app.launcher;
    if (!q) return entries.slice(0, 9);
    return entries
      .filter((entry) =>
        entry.name.toLowerCase().includes(q) ||
        entry.id.toLowerCase().includes(q) ||
        entry.category.toLowerCase().includes(q),
      )
      .slice(0, 9);
  });

  $effect(() => {
    if (selected >= results.length) selected = 0;
  });

  onMount(() => {
    input?.focus();
  });

  function move(delta: number): void {
    if (results.length === 0) return;
    selected = (selected + delta + results.length) % results.length;
  }

  function activate(index: number): void {
    const entry = results[index];
    if (entry) void launchEntry(entry.id);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      move(1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      move(-1);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      activate(selected);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      closeOverlay();
    }
  }
</script>

<div class="overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) closeOverlay(); }}>
  <section class="launcher" role="dialog" aria-modal="true" aria-label={t('bar.launcher')}>
    <div class="search">
      <Icon name="search" size={18} />
      <input
        bind:this={input}
        class="input"
        type="text"
        spellcheck="false"
        autocomplete="off"
        placeholder={t('launcher.placeholder')}
        aria-label={t('launcher.placeholder')}
        value={query}
        oninput={(e) => { query = e.currentTarget.value; selected = 0; }}
        onkeydown={onKeydown}
      />
      <span class="hypr-kbd">Esc</span>
    </div>

    <div class="hypr-divider"></div>

    {#if results.length === 0}
      <p class="empty">{t('launcher.empty')}</p>
    {:else}
      <ul class="results" role="listbox" aria-label={t('bar.launcher')}>
        {#each results as entry, index (entry.id)}
          <li>
            <button
              type="button"
              class={['result', index === selected && 'is-selected']}
              role="option"
              aria-selected={index === selected}
              onmouseenter={() => { selected = index; }}
              onclick={() => activate(index)}
            >
              <span class="icon"><Icon name={entry.icon} size={17} /></span>
              <span class="meta">
                <span class="name">{entry.name}</span>
                <span class="cat">{entry.category}</span>
              </span>
              {#if index === selected}
                <span class="enter"><Icon name="chevron" size={14} /></span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 200;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 16vh;
    background: color-mix(in srgb, var(--hypr-bg) 42%, transparent);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
    animation: hypr-fade-in 180ms ease;
  }

  .launcher {
    width: min(34rem, calc(100vw - 2rem));
    border-radius: var(--hypr-radius-window, 16px);
    border: 1px solid var(--hypr-border);
    background: color-mix(in srgb, var(--hypr-surface) 88%, transparent);
    backdrop-filter: blur(30px) saturate(1.6);
    -webkit-backdrop-filter: blur(30px) saturate(1.6);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.09),
      0 30px 80px rgba(0, 0, 0, 0.6),
      0 0 0 1px color-mix(in srgb, var(--hypr-accent) 22%, transparent);
    color: var(--hypr-text);
    overflow: hidden;
    animation: hypr-slide-down 280ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .search {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    padding: 0.85rem 1rem;
    color: var(--hypr-accent);
  }

  .input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    outline: none;
    font-size: 1rem;
    color: var(--hypr-text);
    user-select: text;
  }

  .input::placeholder {
    color: var(--hypr-text-muted);
  }

  .results {
    padding: 0.45rem;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    max-height: 20rem;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  .result {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.55rem 0.65rem;
    border-radius: 0.65rem;
    text-align: start;
    color: var(--hypr-text);
    transition: background 120ms ease;
  }

  .result.is-selected {
    background: color-mix(in srgb, var(--hypr-accent) 18%, transparent);
    box-shadow: inset 2px 0 0 var(--hypr-accent);
  }

  .icon {
    width: 2.1rem;
    height: 2.1rem;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.6rem;
    background: color-mix(in srgb, var(--hypr-surface-alt) 80%, transparent);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 80%, transparent);
    color: var(--hypr-accent);
    flex: 0 0 auto;
  }

  .meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }

  .name {
    font-size: 0.875rem;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cat {
    font-size: 0.6875rem;
    color: var(--hypr-text-muted);
  }

  .enter {
    color: var(--hypr-accent);
    display: inline-flex;
  }

  .empty {
    padding: 1.5rem 1rem;
    text-align: center;
    color: var(--hypr-text-muted);
    font-size: 0.8125rem;
  }
</style>
