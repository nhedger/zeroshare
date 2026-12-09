import { expect, test } from 'vite-plus/test';
import { Concurrency } from './concurrency';

const MiB = 1024 * 1024;
const PART = 8 * MiB;

/** Uploads parts for one window, each round taking over a second, at a throughput that depends on how many are in flight. */
function window(concurrency: Concurrency, clock: { time: number }, throughput: (limit: number) => number) {
    const limit = concurrency.limit;
    const seconds = (limit * PART) / throughput(limit);
    for (let part = 0; part < limit; part += 1) {
        clock.time += (seconds * 1000) / limit;
        concurrency.uploaded(PART);
    }
}

function controller() {
    const clock = { time: 0 };

    return { clock, concurrency: new Concurrency(PART, () => clock.time) };
}

test('adds parts while throughput keeps rising', () => {
    const { clock, concurrency } = controller();
    expect(concurrency.limit).toBe(4);
    // Every part in flight adds 5 MiB/s: a fast link with high latency.
    for (let round = 0; round < 10; round += 1) {
        window(concurrency, clock, (limit) => limit * 5 * MiB);
    }
    expect(concurrency.limit).toBe(16);
});

test('goes back to the last good number when more parts stop helping', () => {
    const { clock, concurrency } = controller();
    // The link tops out at 6 parts in flight.
    const throughput = (limit: number) => Math.min(limit, 6) * 5 * MiB;
    for (let round = 0; round < 6; round += 1) {
        window(concurrency, clock, throughput);
    }
    expect(concurrency.limit).toBe(6);
});

test('halves when the storage struggles', () => {
    const { concurrency } = controller();
    concurrency.struggled();
    expect(concurrency.limit).toBe(2);
    concurrency.struggled();
    expect(concurrency.limit).toBe(2);
});

test('holds no more parts than its memory allows', () => {
    const clock = { time: 0 };
    const concurrency = new Concurrency(64 * MiB, () => clock.time);
    expect(concurrency.limit).toBe(2);
});
