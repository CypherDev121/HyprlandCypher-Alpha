<script lang="ts">
  import { onMount } from 'svelte';
  import { app, t } from '../../stores/daemon.svelte';

  let canvas: HTMLCanvasElement | undefined = $state();

  onMount(() => {
    const el = canvas;
    if (!el) return;
    const ctx = el.getContext('2d');
    if (!ctx) return;

    const COUNT = 36;
    const GAP = 3;
    const FALLBACK_ACCENT = '#C9A7FF';
    const FALLBACK_ACCENT_ALT = '#8B5CF6';
    let width = 1;
    let height = 1;
    let raf = 0;
    let running = true;
    let frame = 0;
    let accent = FALLBACK_ACCENT;
    let accentAlt = FALLBACK_ACCENT_ALT;
    let smoothed: number[] = new Array(COUNT).fill(0);
    const root = document.documentElement;

    const refreshColors = () => {
      const styles = getComputedStyle(root);
      accent = styles.getPropertyValue('--hypr-accent').trim() || FALLBACK_ACCENT;
      accentAlt = styles.getPropertyValue('--hypr-accent-alt').trim() || FALLBACK_ACCENT_ALT;
    };

    const resize = () => {
      const rect = el.getBoundingClientRect();
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = Math.max(1, Math.floor(rect.width));
      height = Math.max(1, Math.floor(rect.height));
      el.width = Math.max(1, Math.floor(width * dpr));
      el.height = Math.max(1, Math.floor(height * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const draw = () => {
      if (!running) return;
      raf = requestAnimationFrame(draw);
      if (document.hidden) return;
      if (frame % 60 === 0) refreshColors();
      frame++;

      const bands = app.metrics.audioBands;
      const count = bands && bands.length > 0 ? bands.length : 0;
      ctx.clearRect(0, 0, width, height);

      const barW = Math.max(2, (width - GAP * (COUNT - 1)) / COUNT);
      const gradient = ctx.createLinearGradient(0, height, 0, 0);
      gradient.addColorStop(0, accentAlt);
      gradient.addColorStop(1, accent);

      for (let i = 0; i < COUNT; i++) {
        const raw = count > 0 ? (bands[Math.floor((i * count) / COUNT)] ?? 0) : 0;
        const target = Math.min(1, Math.max(0.04, Number.isFinite(raw) ? raw : 0));
        smoothed[i] += (target - smoothed[i]) * 0.2;
        const barH = Math.max(3, smoothed[i] * (height - 8));
        const x = i * (barW + GAP);
        const y = height - barH;

        ctx.fillStyle = gradient;
        ctx.globalAlpha = 0.92;
        ctx.fillRect(x, y, barW, barH);

        ctx.globalAlpha = 1;
        ctx.fillStyle = accent;
        ctx.fillRect(x, y - 2, barW, 2);
      }
      ctx.globalAlpha = 1;
    };

    refreshColors();
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(el);
    draw();

    return () => {
      running = false;
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  });
</script>

<section class="cava" aria-label={t('widget.cava')}>
  <header class="head">
    <span class="dot"></span>
    <span class="label">{t('widget.cava')}</span>
  </header>
  <canvas bind:this={canvas} class="canvas"></canvas>
</section>

<style>
  .cava {
    width: 20rem;
    max-width: 100%;
    padding: 0.65rem 0.8rem 0.7rem;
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
    align-items: center;
    gap: 0.4rem;
    margin-bottom: 0.4rem;
  }

  .dot {
    width: 0.45rem;
    height: 0.45rem;
    border-radius: 999px;
    background: var(--hypr-accent);
    box-shadow: 0 0 8px var(--hypr-accent);
    animation: hypr-pulse 2.2s ease-in-out infinite;
  }

  .label {
    font-size: 0.6875rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--hypr-text-muted);
  }

  .canvas {
    width: 100%;
    height: 5.25rem;
    display: block;
  }
</style>
