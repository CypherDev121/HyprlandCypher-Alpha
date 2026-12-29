<script lang="ts">
  import FastfetchWidget from './widgets/FastfetchWidget.svelte';
  import ClockWidget from './widgets/ClockWidget.svelte';
  import CavaWidget from './widgets/CavaWidget.svelte';
  import BtopWidget from './widgets/BtopWidget.svelte';
  import MatrixWidget from './widgets/MatrixWidget.svelte';
  import { app } from '../stores/daemon.svelte';

  const top = $derived(Math.max(64, app.config.bar.top + app.config.bar.height + 18));
</script>

<div class="widget-layer" aria-hidden={app.overlay !== null}>
  {#if app.widgets.matrix}
    <MatrixWidget />
  {/if}

  <div class="slots" style={`top:${top}px;`}>
    <div class="slot top-center">
      {#if app.widgets.clock}
        <ClockWidget />
      {/if}
    </div>

    <div class="slot left-col">
      {#if app.widgets.fastfetch}
        <div class="card-enter"><FastfetchWidget /></div>
      {/if}
    </div>

    <div class="slot right-col">
      {#if app.widgets.btop}
        <div class="card-enter"><BtopWidget /></div>
      {/if}
    </div>

    <div class="slot bottom-left">
      {#if app.widgets.cava}
        <div class="card-enter"><CavaWidget /></div>
      {/if}
    </div>
  </div>
</div>

<style>
  .widget-layer {
    position: absolute;
    inset: 0;
    z-index: 50;
    pointer-events: none;
  }

  .slots {
    position: absolute;
    left: 1.25rem;
    right: 1.25rem;
    bottom: 1.25rem;
    display: grid;
    grid-template-columns: minmax(0, auto) 1fr minmax(0, auto);
    grid-template-rows: auto 1fr auto;
    grid-template-areas:
      'clock clock clock'
      'left . right'
      'cava . .';
    gap: 0.75rem;
  }

  .slot {
    display: flex;
    min-width: 0;
  }

  .top-center {
    grid-area: clock;
    justify-content: center;
  }

  .left-col {
    grid-area: left;
    align-items: flex-start;
  }

  .right-col {
    grid-area: right;
    justify-content: flex-end;
    align-items: flex-start;
  }

  .bottom-left {
    grid-area: cava;
    align-items: flex-end;
  }

  .card-enter {
    pointer-events: auto;
    animation: hypr-pop-in 420ms cubic-bezier(0.16, 1, 0.3, 1);
    max-width: 100%;
  }

  @media (max-width: 900px) {
    .slots {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas:
        'clock'
        'left'
        'right'
        'cava';
      gap: 0.5rem;
    }

    .right-col {
      justify-content: flex-start;
    }
  }
</style>
