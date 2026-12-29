<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    active = false,
    onclick = undefined,
    title = '',
    label = '',
    className = '',
    children,
  }: {
    active?: boolean;
    onclick?: (() => void) | undefined;
    title?: string;
    label?: string;
    className?: string;
    children?: Snippet;
  } = $props();
</script>

<svelte:element
  this={onclick ? 'button' : 'div'}
  type={onclick ? 'button' : undefined}
  class={['pill', className, active && 'is-active', !!onclick && 'is-clickable']}
  role={onclick ? 'button' : 'presentation'}
  title={title || undefined}
  aria-label={label || title || undefined}
  aria-pressed={onclick ? active : undefined}
  onclick={() => onclick?.()}
>
  {@render children?.()}
</svelte:element>

<style>
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    height: 2rem;
    padding: 0 0.7rem;
    border-radius: var(--hypr-radius-pill, 999px);
    border: 1px solid color-mix(in srgb, var(--hypr-border) 85%, transparent);
    background: color-mix(in srgb, var(--hypr-surface) calc(var(--hypr-glass-opacity, 0.6) * 100%), transparent);
    backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    -webkit-backdrop-filter: blur(var(--hypr-glass-blur, 22px)) saturate(var(--hypr-glass-saturate, 1.5));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      0 6px 18px rgba(0, 0, 0, 0.32);
    color: var(--hypr-text);
    font-size: 0.75rem;
    font-weight: 500;
    white-space: nowrap;
    transition:
      border-color 140ms cubic-bezier(0.16, 1, 0.3, 1),
      box-shadow 220ms cubic-bezier(0.16, 1, 0.3, 1),
      background 220ms cubic-bezier(0.16, 1, 0.3, 1),
      transform 140ms cubic-bezier(0.16, 1, 0.3, 1),
      color 140ms ease;
  }

  .is-clickable {
    cursor: pointer;
  }

  .is-clickable:hover {
    border-color: color-mix(in srgb, var(--hypr-accent) 60%, var(--hypr-border));
    transform: translateY(-1px);
    color: var(--hypr-text);
  }

  .is-clickable:active {
    transform: translateY(0) scale(0.97);
  }

  .is-clickable:focus-visible {
    outline: 2px solid var(--hypr-accent);
    outline-offset: 2px;
  }

  .is-active {
    border-color: var(--hypr-border-active);
    color: var(--hypr-text);
    background: color-mix(in srgb, var(--hypr-accent) 16%, color-mix(in srgb, var(--hypr-surface) calc(var(--hypr-glass-opacity, 0.6) * 100%), transparent));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.14),
      0 0 0 1px color-mix(in srgb, var(--hypr-border-active) 35%, transparent),
      0 0 18px color-mix(in srgb, var(--hypr-accent) 40%, transparent),
      0 6px 18px rgba(0, 0, 0, 0.32);
  }
</style>
