<script lang="ts">
  import { onMount } from 'svelte';
  import { app, t } from '../../stores/daemon.svelte';

  let now = $state(new Date());
  let timer: ReturnType<typeof setInterval> | null = null;

  onMount(() => {
    timer = setInterval(() => {
      if (document.hidden) return;
      now = new Date();
    }, 1000);
    return () => {
      if (timer !== null) clearInterval(timer);
    };
  });

  const hours = $derived(String(now.getHours()).padStart(2, '0'));
  const minutes = $derived(String(now.getMinutes()).padStart(2, '0'));
  const seconds = $derived(String(now.getSeconds()).padStart(2, '0'));

  const dateLabel = $derived.by(() => {
    try {
      return new Intl.DateTimeFormat(app.locale || 'en', {
        weekday: 'long',
        day: 'numeric',
        month: 'long',
      }).format(now);
    } catch {
      return now.toDateString();
    }
  });
</script>

<section class="clock" aria-label={t('widget.clock')}>
  <div class="time" aria-live="off">
    <span class="hm">{hours}<span class="colon">:</span>{minutes}</span>
    <span class="sec">{seconds}</span>
  </div>
  <div class="date">{dateLabel}</div>
</section>

<style>
  .clock {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.1rem;
    padding: 0.35rem 1.1rem 0.5rem;
    border-radius: var(--hypr-radius-window, 16px);
    color: var(--hypr-text);
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.55);
    user-select: none;
  }

  .time {
    display: flex;
    align-items: baseline;
    gap: 0.3rem;
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }

  .hm {
    font-size: 2.6rem;
    font-weight: 300;
    letter-spacing: 0.02em;
    background: linear-gradient(120deg, var(--hypr-text) 20%, var(--hypr-accent) 100%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .colon {
    opacity: 0.65;
  }

  .sec {
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--hypr-accent);
    opacity: 0.9;
  }

  .date {
    font-size: 0.75rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--hypr-text-muted);
  }
</style>
