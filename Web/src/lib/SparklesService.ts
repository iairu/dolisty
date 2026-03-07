/**
 * SparklesService - Manages sparkles effects independently of task DOM
 * Creates sparkles that persist even when the triggering element is removed
 */

export interface SparklesConfig {
    x: number;
    y: number;
    duration?: number;
}

class SparklesService {
    private container: HTMLDivElement | null = null;

    constructor() {
        this.init();
    }

    private init() {
        // Create a fixed container for all sparkles
        this.container = document.createElement('div');
        this.container.className = 'sparkles-overlay';
        this.container.style.cssText = `
            position: fixed;
            top: 0;
            left: 0;
            width: 100%;
            height: 100%;
            pointer-events: none;
            z-index: 100000;
            overflow: visible;
        `;
        document.body.appendChild(this.container);
    }

    public show(config: SparklesConfig) {
        if (!this.container) return;

        const { x, y, duration = 1000 } = config;

        // Create sparkles container at the specified position
        const sparklesContainer = document.createElement('div');
        sparklesContainer.className = 'sparkles-burst';
        sparklesContainer.style.cssText = `
            position: absolute;
            left: ${x}px;
            top: ${y}px;
            width: 0;
            height: 0;
            pointer-events: none;
        `;

        // Create 12 sparkles (8 ✨ + 4 ⭐)
        const sparkleConfigs = [
            // 8 sparkles in cardinal/intercardinal directions
            { angle: 0, distance: 25, type: 'spark' },
            { angle: 45, distance: 25, type: 'spark' },
            { angle: 90, distance: 25, type: 'spark' },
            { angle: 135, distance: 25, type: 'spark' },
            { angle: 180, distance: 25, type: 'spark' },
            { angle: 225, distance: 25, type: 'spark' },
            { angle: 270, distance: 25, type: 'spark' },
            { angle: 315, distance: 25, type: 'spark' },
            // 4 stars at diagonal positions, farther out
            { angle: 22.5, distance: 35, type: 'star' },
            { angle: 112.5, distance: 35, type: 'star' },
            { angle: 202.5, distance: 35, type: 'star' },
            { angle: 292.5, distance: 35, type: 'star' },
        ];

        sparkleConfigs.forEach((cfg, i) => {
            const sparkle = document.createElement('span');
            sparkle.className = `sparkle sparkle-${cfg.type}`;
            sparkle.textContent = cfg.type === 'spark' ? '✨' : '⭐';
            sparkle.style.cssText = `
                position: absolute;
                left: 0;
                top: 0;
                font-size: ${cfg.type === 'spark' ? '16px' : '13px'};
                opacity: 0;
                --angle: ${cfg.angle}deg;
                --distance: ${cfg.distance}px;
                --rad-x: calc(cos(var(--angle)) * var(--distance));
                --rad-y: calc(sin(var(--angle)) * var(--distance));
                animation: sparkleBurst ${duration}ms cubic-bezier(0.25, 0.46, 0.45, 0.94) ${i * 0.03}s both;
                filter: drop-shadow(0 0 ${cfg.type === 'spark' ? '4px' : '6px'} rgba(255, 215, 0, ${cfg.type === 'spark' ? '0.6' : '0.8'}));
            `;
            sparklesContainer.appendChild(sparkle);
        });

        this.container.appendChild(sparklesContainer);

        // Remove after animation completes
        setTimeout(() => {
            sparklesContainer.remove();
        }, duration);
    }

    public destroy() {
        if (this.container) {
            this.container.remove();
            this.container = null;
        }
    }
}

// Add CSS for sparkle animation
if (typeof document !== 'undefined' && !document.getElementById('sparkles-styles')) {
    const style = document.createElement('style');
    style.id = 'sparkles-styles';
    style.textContent = `
        @keyframes sparkleBurst {
            0% {
                opacity: 0;
                transform: translate(0, 0) scale(0) rotate(0deg);
            }
            10% {
                opacity: 1;
                transform: translate(0, 0) scale(1.5) rotate(90deg);
            }
            25% {
                opacity: 1;
                transform: translate(0, 0) scale(1) rotate(180deg);
            }
            50% {
                opacity: 1;
                transform: translate(calc(var(--rad-x) * 0.5), calc(var(--rad-y) * 0.5)) scale(0.7) rotate(270deg);
            }
            75% {
                opacity: 0.7;
                transform: translate(calc(var(--rad-x) * 0.8), calc(var(--rad-y) * 0.8)) scale(0.4) rotate(315deg);
            }
            100% {
                opacity: 0;
                transform: translate(var(--rad-x), var(--rad-y)) scale(0.3) rotate(360deg);
            }
        }
    `;
    document.head.appendChild(style);
}

// Singleton export
export const sparklesService = new SparklesService();
