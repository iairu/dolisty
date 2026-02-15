export class HLC {
    private static instance: HLC;
    private node: string;
    private lastPhysicalTime: number;
    private logicalCounter: number;

    private constructor() {
        // Generate a random node ID if not persisted
        // Ideally should be consistent per device.
        this.node = Math.random().toString(36).substring(2, 10);
        this.lastPhysicalTime = 0;
        this.logicalCounter = 0;
    }

    public static getInstance(): HLC {
        if (!HLC.instance) {
            HLC.instance = new HLC();
        }
        return HLC.instance;
    }

    /**
     * Generates a new timestamp for a local event or message send.
     * Ensures strict monotonicity.
     */
    public now(): string {
        const pt = Date.now();

        if (pt > this.lastPhysicalTime) {
            this.lastPhysicalTime = pt;
            this.logicalCounter = 0;
        } else {
            // Physical time hasn't moved or moved backwards (clock skew)
            // Increment logical counter
            this.logicalCounter++;
        }

        return this.pack(this.lastPhysicalTime, this.logicalCounter, this.node);
    }

    /**
     * Updates the local clock based on a received remote timestamp.
     * Used when receiving data from sync.
     */
    public update(remoteTimestampStr: string): void {
        const { pt: remotePt, lc: remoteLc } = this.unpack(remoteTimestampStr);
        const pt = Date.now();

        // Algorithm:
        // temp_pt = max(local_pt, remote_pt, physical_time)
        // if (temp_pt == local_pt == remote_pt) {
        //     temp_lc = max(local_lc, remote_lc) + 1
        // } else if (temp_pt == local_pt) {
        //     temp_lc = local_lc + 1
        // } else if (temp_pt == remote_pt) {
        //     temp_lc = remote_lc + 1
        // } else {
        //     temp_lc = 0
        // }

        let nextPt = Math.max(this.lastPhysicalTime, remotePt, pt);
        let nextLc = 0;

        if (nextPt === this.lastPhysicalTime && nextPt === remotePt) {
            nextLc = Math.max(this.logicalCounter, remoteLc) + 1;
        } else if (nextPt === this.lastPhysicalTime) {
            nextLc = this.logicalCounter + 1;
        } else if (nextPt === remotePt) {
            nextLc = remoteLc + 1;
        } else {
            nextLc = 0;
        }

        this.lastPhysicalTime = nextPt;
        this.logicalCounter = nextLc;
    }

    private pack(pt: number, lc: number, node: string): string {
        // Format: pt:lc:node
        // Use base36 for compactness
        return `${pt.toString(36)}:${lc.toString(36)}:${node}`;
    }

    private unpack(timestamp: string): { pt: number, lc: number, node: string } {
        const parts = timestamp.split(':');
        if (parts.length !== 3) {
            throw new Error(`Invalid HLC timestamp format: ${timestamp}`);
        }
        return {
            pt: parseInt(parts[0], 36),
            lc: parseInt(parts[1], 36),
            node: parts[2]
        };
    }

    // Helper to compare two timestamps
    public static compare(ts1: string, ts2: string): number {
        if (!ts1 || !ts2) return 0;

        // Simple string comparison works if fields are fixed width, 
        // but here they are variable base36.
        // So we must unpack.
        // ACTUALLY: String comparison of "pt:lc:node" works ONLY if
        // pt and lc are padded. Ours are NOT padded.
        // So "z" (35) > "10" (36) is FALSE in string ("z" > "1").
        // We MUST unpack to compare correctly.

        // Optimization: We can just use the instance's unpack if static method wasn't static
        // But let's duplicate or expose unpack.

        const parse = (t: string) => {
            const parts = t.split(':');
            return { pt: parseInt(parts[0], 36), lc: parseInt(parts[1], 36), node: parts[2] };
        };

        const t1 = parse(ts1);
        const t2 = parse(ts2);

        if (t1.pt !== t2.pt) return t1.pt - t2.pt;
        if (t1.lc !== t2.lc) return t1.lc - t2.lc;
        if (t1.node !== t2.node) return t1.node.localeCompare(t2.node);
        return 0;
    }
}
