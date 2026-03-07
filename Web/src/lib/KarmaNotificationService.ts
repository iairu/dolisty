/**
 * KarmaNotificationService - Shows subtle notifications for karma events
 * Displays at bottom of screen, auto-dismisses, doesn't interrupt workflow
 */

export interface KarmaNotification {
    id: string;
    type: 'firstTask' | 'achievement' | 'levelUp' | 'streakComplete';
    title: string;
    message: string;
    icon: string;
    timestamp: number;
}

class KarmaNotificationService {
    private container: HTMLDivElement | null = null;
    private notifications: KarmaNotification[] = [];
    private maxVisible = 3;
    private displayDuration = 4000; // 4 seconds

    constructor() {
        this.init();
    }

    private init() {
        // Create fixed container at bottom of screen
        this.container = document.createElement('div');
        this.container.className = 'karma-notifications-container';
        this.container.style.cssText = `
            position: fixed;
            bottom: 20px;
            right: 20px;
            display: flex;
            flex-direction: column;
            gap: 8px;
            pointer-events: none;
            z-index: 99999;
        `;
        document.body.appendChild(this.container);
    }

    public showFirstTaskOfDay() {
        this.show({
            id: `first-task-${Date.now()}`,
            type: 'firstTask',
            title: 'First Task Today! 🎯',
            message: 'Great start to your day!',
            icon: '🎯',
            timestamp: Date.now()
        });
    }

    public showAchievement(achievementTitle: string, icon: string) {
        this.show({
            id: `achievement-${Date.now()}`,
            type: 'achievement',
            title: 'Achievement Unlocked! 🏆',
            message: achievementTitle,
            icon: icon,
            timestamp: Date.now()
        });
    }

    public showLevelUp(newLevel: number) {
        this.show({
            id: `levelup-${Date.now()}`,
            type: 'levelUp',
            title: `Level Up! ⬆️`,
            message: `Welcome to Level ${newLevel}!`,
            icon: '⭐',
            timestamp: Date.now()
        });
    }

    public showStreakComplete(streak: number) {
        this.show({
            id: `streak-${Date.now()}`,
            type: 'streakComplete',
            title: 'Streak Complete! 🔥',
            message: `${streak} day streak maintained!`,
            icon: '🔥',
            timestamp: Date.now()
        });
    }

    private show(notification: KarmaNotification) {
        if (!this.container) return;

        // Check if similar notification already shown recently (prevent spam)
        const similarExists = this.notifications.some(n => 
            n.type === notification.type && 
            Date.now() - n.timestamp < 10000 // 10 second cooldown
        );
        
        if (similarExists) return;

        this.notifications.push(notification);

        // Create notification element
        const el = document.createElement('div');
        el.className = 'karma-notification';
        el.style.cssText = `
            display: flex;
            align-items: center;
            gap: 12px;
            padding: 12px 16px;
            background: var(--color-bg-base, #ffffff);
            border: 1px solid var(--color-border, #e0e0e0);
            border-radius: 8px;
            box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
            pointer-events: auto;
            min-width: 280px;
            max-width: 350px;
            animation: slideInRight 0.3s ease-out forwards;
            cursor: pointer;
            transition: opacity 0.3s, transform 0.3s;
        `;
        el.innerHTML = `
            <span style="font-size: 24px; flex-shrink: 0;">${notification.icon}</span>
            <div style="flex: 1; min-width: 0;">
                <div style="font-size: 13px; font-weight: 600; color: var(--color-primary, #db4c3f); margin-bottom: 2px;">
                    ${notification.title}
                </div>
                <div style="font-size: 12px; color: var(--color-text-secondary, #666); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">
                    ${notification.message}
                </div>
            </div>
        `;

        // Click to dismiss
        el.addEventListener('click', () => {
            this.dismiss(notification.id);
        });

        this.container.appendChild(el);

        // Auto-dismiss after duration
        setTimeout(() => {
            this.dismiss(notification.id);
        }, this.displayDuration);

        // Limit visible notifications
        if (this.notifications.length > this.maxVisible) {
            const oldest = this.notifications[0];
            this.dismiss(oldest.id);
        }
    }

    public dismiss(id: string) {
        const index = this.notifications.findIndex(n => n.id === id);
        if (index === -1) return;

        const notification = this.notifications[index];
        const el = this.container?.children[index] as HTMLElement;
        
        if (el) {
            el.style.opacity = '0';
            el.style.transform = 'translateX(20px)';
            setTimeout(() => {
                el.remove();
                this.notifications = this.notifications.filter(n => n.id !== id);
            }, 300);
        } else {
            this.notifications = this.notifications.filter(n => n.id !== id);
        }
    }

    public clearAll() {
        this.notifications.forEach(n => this.dismiss(n.id));
    }

    public getNotifications(): KarmaNotification[] {
        return [...this.notifications];
    }
}

// Add CSS animation
if (typeof document !== 'undefined' && !document.getElementById('karma-notification-styles')) {
    const style = document.createElement('style');
    style.id = 'karma-notification-styles';
    style.textContent = `
        @keyframes slideInRight {
            from {
                transform: translateX(100%);
                opacity: 0;
            }
            to {
                transform: translateX(0);
                opacity: 1;
            }
        }
        
        .karma-notification:hover {
            background: var(--color-bg-hover, #f5f5f5) !important;
        }
        
        @media (max-width: 768px) {
            .karma-notifications-container {
                right: 10px !important;
                left: 10px !important;
                bottom: 70px !important;
            }
            
            .karma-notification {
                min-width: auto !important;
                max-width: none !important;
            }
        }
    `;
    document.head.appendChild(style);
}

// Singleton export
export const karmaNotificationService = new KarmaNotificationService();
