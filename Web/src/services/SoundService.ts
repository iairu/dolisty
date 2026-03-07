export class SoundService {
    private static audioCtx: AudioContext | null = null;
    private static enabled: boolean = true;

    private static getContext(): AudioContext | null {
        if (!this.audioCtx) {
            try {
                this.audioCtx = new (window.AudioContext || (window as any).webkitAudioContext)();
            } catch (e) {
                console.warn('AudioContext not available');
                return null;
            }
        }
        return this.audioCtx;
    }

    static playSound(type: 'complete' | 'click' | 'notification') {
        if (!this.enabled) return;
        
        try {
            const ctx = this.getContext();
            if (!ctx) return;

            const osc = ctx.createOscillator();
            const gain = ctx.createGain();

            osc.connect(gain);
            gain.connect(ctx.destination);

            switch (type) {
                case 'complete':
                    // Nice "ding" sound for task completion
                    osc.type = 'sine';
                    osc.frequency.setValueAtTime(523.25, ctx.currentTime); // C5
                    osc.frequency.exponentialRampToValueAtTime(1046.5, ctx.currentTime + 0.1); // C6
                    gain.gain.setValueAtTime(0.1, ctx.currentTime);
                    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.3);
                    osc.start();
                    osc.stop(ctx.currentTime + 0.3);
                    break;
                case 'click':
                    // Subtle click sound
                    osc.type = 'triangle';
                    osc.frequency.setValueAtTime(800, ctx.currentTime);
                    gain.gain.setValueAtTime(0.05, ctx.currentTime);
                    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.05);
                    osc.start();
                    osc.stop(ctx.currentTime + 0.05);
                    break;
                case 'notification':
                    // Gentle notification sound
                    osc.type = 'sine';
                    osc.frequency.setValueAtTime(440, ctx.currentTime);
                    osc.frequency.exponentialRampToValueAtTime(880, ctx.currentTime + 0.15);
                    gain.gain.setValueAtTime(0.08, ctx.currentTime);
                    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.4);
                    osc.start();
                    osc.stop(ctx.currentTime + 0.4);
                    break;
            }
        } catch (e) {
            // Silently fail - sound is not critical
        }
    }

    static playCompletion() {
        this.playSound('complete');
    }

    static setEnabled(enabled: boolean) {
        this.enabled = enabled;
    }

    static isEnabled(): boolean {
        return this.enabled;
    }
}
