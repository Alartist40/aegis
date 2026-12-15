interface LayerSpec {
  el: HTMLElement | null;
  start: number;
  end: number;
  fromY: number;
  toY: number;
  fromScale?: number;
}

const clamp01 = (v: number): number => Math.max(0, Math.min(1, v));
const easeOutCubic = (t: number): number => 1 - Math.pow(1 - t, 3);
const seg = (p: number, a: number, b: number): number => easeOutCubic(clamp01((p - a) / (b - a)));

export function initAegisScroll(): void {
  const runway = document.querySelector<HTMLElement>('.hero-runway');
  const overlay = document.querySelector<HTMLElement>('.hero-overlay');
  const layers: LayerSpec[] = [
    { el: document.querySelector('.layer-sun'), start: 0.04, end: 0.38, fromY: 18, toY: 0, fromScale: 0.94 },
    { el: document.querySelector('.layer-mountain'), start: 0.26, end: 0.66, fromY: 32, toY: 6 },
    { el: document.querySelector('.layer-ground'), start: 0.52, end: 0.90, fromY: 34, toY: 14 },
  ];

  let target = 0;
  let current = 0;
  let rafId = 0;

  const readTarget = (): number => {
    if (!runway) return 0;
    const maxScroll = Math.max(1, runway.offsetHeight - window.innerHeight);
    return clamp01(window.scrollY / maxScroll);
  };

  const render = (): void => {
    current += (target - current) * 0.085;
    if (Math.abs(target - current) < 0.0005) current = target;

    for (const l of layers) {
      if (!l.el) continue;
      const t = seg(current, l.start, l.end);
      const y = l.fromY + (l.toY - l.fromY) * t;
      const s = l.fromScale ? l.fromScale + (1 - l.fromScale) * t : 1;
      l.el.style.opacity = t.toFixed(4);
      l.el.style.transform = `translate3d(0, ${y.toFixed(2)}vh, 0) scale(${s.toFixed(4)})`;
    }

    if (overlay) {
      const t = seg(current, 0.05, 0.55);
      overlay.style.transform = `translate3d(0, ${(-14 * (1 - t)).toFixed(2)}vh, 0)`;
    }

    rafId = Math.abs(target - current) > 0.0005 ? requestAnimationFrame(render) : 0;
  };

  const onScroll = (): void => {
    target = readTarget();
    if (!rafId) rafId = requestAnimationFrame(render);
  };

  window.addEventListener('scroll', onScroll, { passive: true });
  window.addEventListener('resize', onScroll, { passive: true });
  target = readTarget();
  current = target;
  render();

  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (e.isIntersecting) {
          e.target.classList.add('is-visible');
          io.unobserve(e.target);
        }
      }
    },
    { threshold: 0.12 }
  );
  document.querySelectorAll('.reveal-section').forEach((el) => io.observe(el));
}
