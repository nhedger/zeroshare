import { expect, test } from 'vite-plus/test';
import { Concurrency, Slots } from './concurrency';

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

test('runs no more tasks at once than the limit, in the order they came', async () => {
    let limit = 2;
    const slots = new Slots(() => limit);
    const signal = new AbortController().signal;
    const started: number[] = [];
    const finish = new Map<number, () => void>();
    const tasks = [1, 2, 3, 4].map((id) =>
        slots.run(signal, () => {
            started.push(id);
            return new Promise<void>((resolve) => finish.set(id, resolve));
        }),
    );
    await Promise.resolve();
    expect(started).toEqual([1, 2]);

    limit = 3;
    finish.get(1)?.();
    await tasks[0];
    await Promise.resolve();
    expect(started).toEqual([1, 2, 3, 4]);

    for (const resolve of finish.values()) {
        resolve();
    }
    await Promise.all(tasks);
});

test('stops waiting for a slot when cancelled', async () => {
    const slots = new Slots(() => 1);
    const cancel = new AbortController();
    let release = () => {};
    const first = slots.run(cancel.signal, () => new Promise<void>((resolve) => (release = resolve)));
    const second = slots.run(cancel.signal, () => Promise.resolve('ran'));

    cancel.abort(new Error('cancelled'));
    await expect(second).rejects.toThrow('cancelled');
    release();
    await first;
});
