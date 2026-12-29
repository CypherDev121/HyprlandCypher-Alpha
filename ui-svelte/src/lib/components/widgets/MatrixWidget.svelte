<script lang="ts">
  import { onMount } from 'svelte';
  import { app, t } from '../../stores/daemon.svelte';

  let canvas: HTMLCanvasElement | undefined = $state();

  onMount(() => {
    const el = canvas;
    if (!el) return;
    const ctx = el.getContext('2d');
    if (!ctx) return;

    const GLYPHS = 'アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン0123456789<>[]{}#$%&@';
    const FRAME_MS = 50; // ~20 fps cap
    let width = 1;
    let height = 1;
    let raf = 0;
    let running = true;
    let last = 0;
    let color = '#C9A7FF';
    let columns: { y: number; speed: number }[] = [];
    const root = document.documentElement;

    const refreshColor = () => {
      const styles = getComputedStyle(root);
      color = styles.getPropertyValue('--hypr-accent').trim() || '#C9A7FF';
    };

    const seedColumns = () => {
      const fontSize = 14;
      const count = Math.max(1, Math.floor(width / fontSize));
      columns = Array.from({ length: count }, () => ({
        y: Math.random() * height,
        speed: 1 + Math.random() * 2.2,
      }));
    };

    const resize = () => {
      const rect = el.getBoundingClientRect();
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = Math.max(1, Math.floor(rect.width));
      height = Math.max(1, Math.floor(rect.height));
      el.width = Math.max(1, Math.floor(width * dpr));
      el.height = Math.max(1, Math.floor(height * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      seedColumns();
    };

    const draw = (time: number) => {
      if (!running) return;
      raf = requestAnimationFrame(draw);
      if (document.hidden) return;
      if (time - last < FRAME_MS) return;
      last = time;

      ctx.clearRect(0, 0, width, height);
      const fontSize = 14;
      ctx.font = `${fontSize}px monospace`;
      ctx.textBaseline = 'top';
      const trail = 7;

      for (let i = 0; i < columns.length; i++) {
        const col = columns[i];
        col.y += col.speed * 2.4;
        if (col.y > height + trail * fontSize) {
          col.y = -Math.random() * 80;
          col.speed = 1 + Math.random() * 2.2;
        }
        const x = i * fontSize + 2;
        for (let t = 0; t < trail; t++) {
          const y = col.y - t * fontSize;
          if (y < -fontSize || y > height) continue;
          const glyph = GLYPHS[Math.floor(Math.random() * GLYPHS.length)];
          ctx.globalAlpha = t === 0 ? 0.95 : Math.max(0, 0.5 - t * 0.07);
          ctx.fillStyle = color;
          ctx.fillText(glyph, x, y);
        }
      }
      ctx.globalAlpha = 1;
    };

    refreshColor();
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(el);
    draw(0);

    return () => {
      running = false;
      cancelAnimationFrame(raf);
      observer.disconnect();
    };
  });
</script>

<section class="matrix" aria-label={t('widget.matrix')} aria-hidden="true">
  <canvas bind:this={canvas} class="canvas"></canvas>
</section>

<style>
  .matrix {
    position: absolute;
    inset: 0;
    pointer-events: none;
    opacity: 0.32;
    mask-image: linear-gradient(to bottom, transparent 0%, #000 18%, #000 82%, transparent 100%);
    -webkit-mask-image: linear-gradient(to bottom, transparent 0%, #000 18%, #000 82%, transparent 100%);
  }

  .canvas {
    width: 100%;
    height: 100%;
    display: block;
  }
</style>
