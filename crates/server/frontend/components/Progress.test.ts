import { expect, test } from 'vite-plus/test';
import { Eta } from './Progress';

test('waits for enough progress before estimating', () => {
    const eta = new Eta();
    eta.update(0, 0);
    eta.update(100, 1000);
    expect(eta.secondsLeft(1000)).toBeNull();
    eta.update(200, 2000);
    expect(eta.secondsLeft(1000)).toBe(8);
});

test('follows the recent speed', () => {
    const eta = new Eta();
    // 100 bytes a second for 10 seconds, then 400.
    for (let second = 0; second <= 10; second += 1) {
        eta.update(second * 100, second * 1000);
    }
    for (let second = 1; second <= 5; second += 1) {
        eta.update(1000 + second * 400, (10 + second) * 1000);
    }
    // 2,000 bytes left at 400 a second, the old speed forgotten.
    expect(eta.secondsLeft(5000)).toBe(5);
});

test('has no estimate while nothing moves', () => {
    const eta = new Eta();
    eta.update(500, 0);
    eta.update(500, 3000);
    expect(eta.secondsLeft(1000)).toBeNull();
});
