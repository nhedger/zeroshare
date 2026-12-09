/** How much recent progress the speed is measured over, so that it follows changes but not noise. */
const WINDOW_MS = 5000;
/** How long progress must run before an estimate means anything. */
const MIN_SPAN_MS = 2000;

/** Estimates how long a transfer has left from its recent speed. */
export class Eta {
    private samples: { time: number; done: number }[] = [];

    update(done: number, now: number): void {
        const last = this.samples.at(-1);
        if (last && done < last.done) {
            this.samples = [];
        }
        this.samples.push({ time: now, done });
        // Keep the oldest sample that still covers the whole window.
        while (this.samples.length > 2 && (this.samples[1]?.time ?? now) <= now - WINDOW_MS) {
            this.samples.shift();
        }
    }

    /** Bytes a second over the recent window, or null until there's enough progress to go on. */
    rate(): number | null {
        const first = this.samples[0];
        const last = this.samples.at(-1);
        if (!first || !last || last.time - first.time < MIN_SPAN_MS) {
            return null;
        }

        return ((last.done - first.done) / (last.time - first.time)) * 1000;
    }

    /** Seconds left, or null until there's enough progress to go on. */
    secondsLeft(total: number): number | null {
        const perSecond = this.rate();
        const done = this.samples.at(-1)?.done ?? 0;

        return perSecond !== null && perSecond > 0 ? Math.max(0, total - done) / perSecond : null;
    }
}
