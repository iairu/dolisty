// @vitest-environment jsdom
import { describe, it, expect, beforeEach, vi } from 'vitest';
import { HLC } from './HLC';

describe('HLC', () => {
    let hlc: HLC;

    beforeEach(() => {
        // We can't easily reset singleton without exposing method or mocking.
        // But we can just use the instance.
        hlc = HLC.getInstance();
    });

    it('generates a valid timestamp structure', () => {
        const ts = hlc.now();
        // Format: pt:lc:node (base36)
        const parts = ts.split(':');
        expect(parts.length).toBe(3);

        // PT should be base36
        const pt = parseInt(parts[0], 36);
        expect(pt).toBeGreaterThan(0);

        // LC should be base36
        const lc = parseInt(parts[1], 36);
        expect(lc).toBeGreaterThan(-1);

        // Node should be string
        expect(parts[2].length).toBeGreaterThan(0);
    });

    it('increments logical counter if physical time is same', () => {
        // Mock Date.now to stay constant
        const now = Date.now();
        vi.spyOn(Date, 'now').mockReturnValue(now);

        const ts1 = hlc.now();
        const ts2 = hlc.now();

        const parts1 = ts1.split(':');
        const parts2 = ts2.split(':');

        expect(parts1[0]).toBe(parts2[0]); // PT same

        const lc1 = parseInt(parts1[1], 36);
        const lc2 = parseInt(parts2[1], 36);

        expect(lc2).toBeGreaterThan(lc1);

        vi.restoreAllMocks();
    });

    it('updates local clock based on remote future timestamp', () => {
        const futurePt = Date.now() + 60000; // 1 minute in future
        const remoteLc = 5;
        const remoteNode = 'remote';
        const remoteTs = `${futurePt.toString(36)}:${remoteLc.toString(36)}:${remoteNode}`;

        hlc.update(remoteTs);

        // Next local event should be > futurePt + remoteLc
        const now = Date.now();
        // Even if local clock is "now", HLC should be ahead

        const localTs = hlc.now();
        const parts = localTs.split(':');
        const localPt = parseInt(parts[0], 36);
        const localLc = parseInt(parts[1], 36);

        // Expect local PT to catch up to future
        expect(localPt).toBeGreaterThanOrEqual(futurePt);

        // If exact match of PT, LC should be > remoteLc
        if (localPt === futurePt) {
            expect(localLc).toBeGreaterThan(remoteLc);
        }
    });

    it('compares timestamps correctly', () => {
        // t1 < t2
        const t1 = "100:0:a";
        const t2 = "101:0:a";
        expect(HLC.compare(t1, t2)).toBeLessThan(0);

        // t1 > t2 (same PT, higher LC)
        const t3 = "100:1:a";
        expect(HLC.compare(t3, t1)).toBeGreaterThan(0);

        // t1 == t1
        expect(HLC.compare(t1, t1)).toBe(0);
    });
});
