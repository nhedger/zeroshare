import { useEffect, useRef } from 'react';

const GLYPHS = '0123456789abcdef';
const CELL_WIDTH = 14;
const CELL_HEIGHT = 20;
const FONT = '11px "Atkinson Hyperlegible Mono Variable", ui-monospace, monospace';
const FRAME_MS = 1000 / 30;
/** Brightness steps, so that a cell is only redrawn when it visibly changes. */
const LEVELS = 16;
/** How far the pointer's light reaches, in pixels. */
const POINTER_RADIUS = 110;
/** Half the width of the page's column (`max-w-2xl`), with a little room, which the field keeps clear of. */
const CLEAR_HALF_WIDTH = 672 / 2 + 24;
/** How far past the column the field takes to fade in, in pixels. */
const FADE_WIDTH = 160;
const RIPPLE_MS = 1400;
const RIPPLE_SPEED = 0.6;
const RIPPLE_WIDTH = 28;

type Rgb = readonly [number, number, number];

const COLORS: Record<'light' | 'dark', { base: Rgb; peak: Rgb; baseAlpha: number; peakAlpha: number }> = {
    light: { base: [24, 24, 27], peak: [15, 118, 110], baseAlpha: 0.06, peakAlpha: 0.55 },
    dark: { base: [255, 255, 255], peak: [102, 212, 196], baseAlpha: 0.05, peakAlpha: 0.6 },
};

/**
 * A faint field of ciphertext behind the page: hex digits that slow waves of light sweep across,
 * scrambling them as they pass. The pointer carries a light of its own, and a press sends out a ring.
 * The field keeps clear of the page's column, whose buttons may be translucent, and isn't shown at all to people who prefer reduced motion.
 */
export function Background() {
    const ref = useRef<HTMLCanvasElement>(null);

    useEffect(() => {
        const canvas = ref.current;
        const context = canvas?.getContext('2d');
        if (!canvas || !context) {
            return;
        }
        const still = matchMedia('(prefers-reduced-motion: reduce)');
        let columns = 0;
        let rows = 0;
        let glyphs = new Uint8Array(0);
        let levels = new Int8Array(0);
        /** How much of the field shows in each cell: none behind the page's column, all of it in the margins. */
        let visibility = new Float32Array(0);
        let frame = 0;
        let last = 0;
        const pointer = { x: 0, y: 0, targetX: 0, targetY: 0, presence: 0, inside: false };
        let ripples: { x: number; y: number; start: number }[] = [];

        const colors = () => COLORS[document.documentElement.classList.contains('dark') ? 'dark' : 'light'];

        const wave = (column: number, row: number, time: number) => {
            // Two slow waves at different angles and speeds, so the light never repeats exactly.
            const a = Math.sin(column * 0.09 + row * 0.05 - time * 0.00045);
            const b = Math.sin(column * -0.04 + row * 0.08 - time * 0.0003 + 1.7);
            return Math.max(0, a * 0.6 + b * 0.4) ** 6;
        };

        const touch = (x: number, y: number, time: number) => {
            let light = 0;
            if (pointer.presence > 0.01) {
                const distance = (x - pointer.x) ** 2 + (y - pointer.y) ** 2;
                light = pointer.presence * Math.exp(-distance / POINTER_RADIUS ** 2);
            }
            for (const ripple of ripples) {
                const age = time - ripple.start;
                const distance = Math.hypot(x - ripple.x, y - ripple.y);
                const ring = Math.exp(-(((distance - age * RIPPLE_SPEED) / RIPPLE_WIDTH) ** 2));
                light = Math.max(light, ring * (1 - age / RIPPLE_MS) ** 2);
            }
            return light;
        };

        const draw = (index: number, column: number, row: number, level: number) => {
            const { base, peak, baseAlpha, peakAlpha } = colors();
            const t = level / (LEVELS - 1);
            const mix = (i: 0 | 1 | 2) => Math.round(base[i] + (peak[i] - base[i]) * t);
            const floor = baseAlpha * (visibility[index] ?? 0);
            const alpha = floor + (peakAlpha - floor) * t;
            const x = column * CELL_WIDTH;
            const y = row * CELL_HEIGHT;
            context.clearRect(x, y, CELL_WIDTH, CELL_HEIGHT);
            if (alpha > 0.004) {
                context.fillStyle = `rgb(${mix(0)} ${mix(1)} ${mix(2)} / ${alpha})`;
                context.fillText(GLYPHS.charAt(glyphs[index] ?? 0), x + CELL_WIDTH / 2, y + CELL_HEIGHT / 2);
            }
        };

        const paint = (time: number, all: boolean) => {
            const touched = pointer.presence > 0.01 || ripples.length > 0;
            for (let row = 0; row < rows; row++) {
                for (let column = 0; column < columns; column++) {
                    const index = row * columns + column;
                    const shown = visibility[index] ?? 0;
                    let value = wave(column, row, time) * shown;
                    if (touched) {
                        const x = (column + 0.5) * CELL_WIDTH;
                        const y = (row + 0.5) * CELL_HEIGHT;
                        value = Math.max(value, touch(x, y, time) * shown);
                    }
                    const level = Math.round(value * (LEVELS - 1));
                    const scramble = value > 0.1 && Math.random() < value * 0.35;
                    if (scramble) {
                        glyphs[index] = Math.floor(Math.random() * GLYPHS.length);
                    }
                    if (all || scramble || level !== levels[index]) {
                        levels[index] = level;
                        draw(index, column, row, level);
                    }
                }
            }
        };

        const resize = () => {
            const ratio = window.devicePixelRatio || 1;
            const width = window.innerWidth;
            const height = window.innerHeight;
            canvas.width = Math.round(width * ratio);
            canvas.height = Math.round(height * ratio);
            context.setTransform(ratio, 0, 0, ratio, 0, 0);
            context.font = FONT;
            context.textAlign = 'center';
            context.textBaseline = 'middle';
            columns = Math.ceil(width / CELL_WIDTH);
            rows = Math.ceil(height / CELL_HEIGHT);
            glyphs = Uint8Array.from({ length: columns * rows }, () => Math.floor(Math.random() * GLYPHS.length));
            levels = new Int8Array(columns * rows).fill(-1);
            visibility = new Float32Array(columns * rows);
            for (let row = 0; row < rows; row++) {
                for (let column = 0; column < columns; column++) {
                    const outside = Math.abs((column + 0.5) * CELL_WIDTH - width / 2) - CLEAR_HALF_WIDTH;
                    const t = Math.min(1, Math.max(0, outside / FADE_WIDTH));
                    visibility[row * columns + column] = t * t * (3 - 2 * t);
                }
            }
            paint(performance.now(), true);
        };

        const tick = (time: number) => {
            frame = requestAnimationFrame(tick);
            if (time - last < FRAME_MS) {
                return;
            }
            last = time;
            pointer.x += (pointer.targetX - pointer.x) * 0.3;
            pointer.y += (pointer.targetY - pointer.y) * 0.3;
            pointer.presence += ((pointer.inside ? 1 : 0) - pointer.presence) * 0.12;
            ripples = ripples.filter((ripple) => time - ripple.start < RIPPLE_MS);
            paint(time, false);
        };

        const start = () => {
            cancelAnimationFrame(frame);
            if (!still.matches && !document.hidden) {
                frame = requestAnimationFrame(tick);
            }
        };

        const move = (event: PointerEvent) => {
            if (event.pointerType !== 'mouse') {
                return;
            }
            if (!pointer.inside && pointer.presence < 0.01) {
                pointer.x = event.clientX;
                pointer.y = event.clientY;
            }
            pointer.targetX = event.clientX;
            pointer.targetY = event.clientY;
            pointer.inside = true;
        };
        const leave = () => {
            pointer.inside = false;
        };
        const press = (event: PointerEvent) => {
            ripples.push({ x: event.clientX, y: event.clientY, start: performance.now() });
        };

        const repaint = () => paint(performance.now(), true);
        const theme = new MutationObserver(repaint);
        theme.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });

        resize();
        start();
        void document.fonts.ready.then(() => {
            context.font = FONT;
            repaint();
        });
        window.addEventListener('resize', resize);
        window.addEventListener('pointermove', move, { passive: true });
        window.addEventListener('pointerdown', press, { passive: true });
        document.documentElement.addEventListener('pointerleave', leave);
        window.addEventListener('blur', leave);
        document.addEventListener('visibilitychange', start);
        still.addEventListener('change', start);

        return () => {
            cancelAnimationFrame(frame);
            theme.disconnect();
            window.removeEventListener('resize', resize);
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerdown', press);
            document.documentElement.removeEventListener('pointerleave', leave);
            window.removeEventListener('blur', leave);
            document.removeEventListener('visibilitychange', start);
            still.removeEventListener('change', start);
        };
    }, []);

    return (
        <canvas
            ref={ref}
            aria-hidden="true"
            className="pointer-events-none fixed inset-0 -z-10 size-full motion-reduce:hidden"
        />
    );
}
