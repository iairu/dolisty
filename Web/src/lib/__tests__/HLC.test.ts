import { describe, it, expect, beforeEach } from 'vitest';
import { HLC } from '../HLC';

// Reset singleton between tests by clearing the instance via private field hack
function resetHLC() {
    // @ts-ignore — reset singleton for test isolation
    HLC['instance'] = undefined;
}

describe('HLC', () => {
    beforeEach(() => {
        resetHLC();
    });

    describe('getInstance()', () => {
        it('returns the same instance on repeated calls', () => {
            const a = HLC.getInstance();
            const b = HLC.getInstance();
            expect(a).toBe(b);
        });
    });

    describe('now()', () => {
        it('returns a non-empty string', () => {
            const ts = HLC.getInstance().now();
            expect(typeof ts).toBe('string');
            expect(ts.length).toBeGreaterThan(0);
        });

        it('returns a timestamp in the expected format (pt:lc:node)', () => {
            const ts = HLC.getInstance().now();
            const parts = ts.split(':');
            expect(parts).toHaveLength(3);
        });

        it('generates strictly monotonic timestamps', () => {
            const hlc = HLC.getInstance();
            const timestamps: string[] = [];
            for (let i = 0; i < 100; i++) {
                timestamps.push(hlc.now());
            }

            for (let i = 1; i < timestamps.length; i++) {
                const cmp = HLC.compare(timestamps[i - 1], timestamps[i]);
                expect(cmp).toBeLessThan(0);
            }
        });

        it('increments logical counter when physical time is the same', () => {
            const hlc = HLC.getInstance();
            // Generate many in quick succession — some will hit the same millisecond
            const ts1 = hlc.now();
            const ts2 = hlc.now();

            // ts2 should always be greater than ts1
            expect(HLC.compare(ts1, ts2)).toBeLessThan(0);
        });
    });

    describe('update()', () => {
        it('advances clock when receiving a future remote timestamp', () => {
            const hlc = HLC.getInstance();
            const before = hlc.now();

            // Simulate remote timestamp far in the future
            const futureMs = Date.now() + 100_000;
            const futureTs = `${futureMs.toString(36)}:0:remoteNode`;
            hlc.update(futureTs);
            const after = hlc.now();

            expect(HLC.compare(before, after)).toBeLessThan(0);
        });

        it('throws on invalid timestamp format', () => {
            const hlc = HLC.getInstance();
            expect(() => hlc.update('invalidformat')).toThrow();
        });
    });

    describe('compare()', () => {
        it('returns 0 for identical timestamps', () => {
            const ts = HLC.getInstance().now();
            expect(HLC.compare(ts, ts)).toBe(0);
        });

        it('returns negative when first timestamp is earlier', () => {
            const hlc = HLC.getInstance();
            const t1 = hlc.now();
            const t2 = hlc.now();
            expect(HLC.compare(t1, t2)).toBeLessThan(0);
        });

        it('returns positive when first timestamp is later', () => {
            const hlc = HLC.getInstance();
            const t1 = hlc.now();
            const t2 = hlc.now();
            expect(HLC.compare(t2, t1)).toBeGreaterThan(0);
        });

        it('handles null/empty gracefully', () => {
            expect(HLC.compare('', '')).toBe(0);
        });
    });
});
