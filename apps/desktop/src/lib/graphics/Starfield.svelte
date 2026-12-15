<script lang="ts">
  import { onMount } from 'svelte';
  import { stars, rasterSize } from './starfield';
  import { mountGpu } from './gpu';
  let canvas: HTMLCanvasElement;
  onMount(() => {
    const surface=mountGpu(canvas,message=>{canvas.dataset.renderer=message?'unavailable':'webgl2';});
    const field = stars(900);
    const motion = matchMedia('(prefers-reduced-motion: reduce)');
    let frame = 0;
    const start = performance.now();
    function draw(now: number) {
      const [width, height] = rasterSize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
      if (width && height && surface.renderer) {
        if (canvas.width !== width) canvas.width = width;
        if (canvas.height !== height) canvas.height = height;
        surface.renderer.background(field, motion.matches ? 0 : (now - start) / 1000);
      }
    }
    function animate(now: number) {
      frame = 0;
      draw(now);
      if (!motion.matches && !document.hidden) frame = requestAnimationFrame(animate);
    }
    function refresh() {
      if (frame) cancelAnimationFrame(frame);
      frame = 0;
      if (!document.hidden) animate(performance.now());
    }
    const observer = new ResizeObserver(refresh);
    observer.observe(canvas);
    motion.addEventListener('change', refresh);
    document.addEventListener('visibilitychange', refresh);
    window.addEventListener('resize', refresh);
    canvas.addEventListener('webglcontextrestored',refresh);
    refresh();
    return () => {
      if (frame) cancelAnimationFrame(frame);
      observer.disconnect();
      motion.removeEventListener('change', refresh);
      document.removeEventListener('visibilitychange', refresh);
      window.removeEventListener('resize', refresh);
      canvas.removeEventListener('webglcontextrestored',refresh);
      surface.dispose();
    };
  });
</script>
<canvas bind:this={canvas} aria-hidden="true"></canvas>
<style>
  canvas { position: absolute; inset: 0; display: block; width: 100%; height: 100%; pointer-events: none; z-index: var(--layer-background); image-rendering: pixelated; }
</style>
