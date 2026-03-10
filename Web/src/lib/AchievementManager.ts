/**
 * AchievementManager - Tracks and awards achievements based on user actions
 */

import type { ActionLog } from './types';

const ACHIEVEMENT_STORAGE_KEY = 'achievements_unlocked_v1';

export interface Achievement {
    id: string;
    title: string;
    description: string;
    icon: string;
    category: 'milestone' | 'streak' | 'productivity' | 'special';
    unlocked: boolean;
    unlockedAt?: Date;
    progress: number;
    target: number;
}

export interface AchievementNotification {
    achievement: Achievement;
    message: string;
}

export class AchievementManager {
    private achievements: Achievement[] = [];
    private unlockedIds: Set<string> = new Set();
    private onAchievementUnlocked: ((achievement: Achievement) => void) | null = null;

    constructor() {
        this.initializeAchievements();
        this.loadUnlockedAchievements();
    }

    /**
     * Load previously unlocked achievements from localStorage
     */
    private loadUnlockedAchievements() {
        try {
            const stored = localStorage.getItem(ACHIEVEMENT_STORAGE_KEY);
            if (stored) {
                const unlockedData = JSON.parse(stored);
                this.unlockedIds = new Set(unlockedData.unlockedIds || []);
                
                // Apply unlocked state to achievements
                for (const achievement of this.achievements) {
                    if (this.unlockedIds.has(achievement.id)) {
                        achievement.unlocked = true;
                        // Note: unlockedAt is not persisted, but that's okay for display purposes
                    }
                }
            }
        } catch (e) {
            console.warn('Failed to load unlocked achievements:', e);
        }
    }

    /**
     * Save unlocked achievements to localStorage
     */
    private saveUnlockedAchievements() {
        try {
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify({
                unlockedIds: Array.from(this.unlockedIds)
            }));
        } catch (e) {
            console.warn('Failed to save unlocked achievements:', e);
        }
    }

    private initializeAchievements() {
        this.achievements = [
            // Milestone achievements
            {
                id: 'first_task',
                title: 'First Step',
                description: 'Complete your first task',
                icon: '🎯',
                category: 'milestone',
                unlocked: false,
                progress: 0,
                target: 1
            },
            {
                id: 'ten_tasks',
                title: 'Getting Things Done',
                description: 'Complete 10 tasks',
                icon: '✨',
                category: 'milestone',
                unlocked: false,
                progress: 0,
                target: 10
            },
            {
                id: 'fifty_tasks',
                title: 'Productivity Pro',
                description: 'Complete 50 tasks',
                icon: '🏆',
                category: 'milestone',
                unlocked: false,
                progress: 0,
                target: 50
            },
            {
                id: 'hundred_tasks',
                title: 'Master Achiever',
                description: 'Complete 100 tasks',
                icon: '👑',
                category: 'milestone',
                unlocked: false,
                progress: 0,
                target: 100
            },
            
            // Streak achievements
            {
                id: 'first_streak',
                title: 'On Fire',
                description: 'Maintain a 3-day streak',
                icon: '🔥',
                category: 'streak',
                unlocked: false,
                progress: 0,
                target: 3
            },
            {
                id: 'week_streak',
                title: 'Week Warrior',
                description: 'Maintain a 7-day streak',
                icon: '⚡',
                category: 'streak',
                unlocked: false,
                progress: 0,
                target: 7
            },
            {
                id: 'month_streak',
                title: 'Unstoppable',
                description: 'Maintain a 30-day streak',
                icon: '💪',
                category: 'streak',
                unlocked: false,
                progress: 0,
                target: 30
            },
            
            // Productivity achievements
            {
                id: 'daily_goal',
                title: 'Daily Champion',
                description: 'Complete your daily goal (5 tasks)',
                icon: '📅',
                category: 'productivity',
                unlocked: false,
                progress: 0,
                target: 5
            },
            {
                id: 'weekly_goal',
                title: 'Weekly Winner',
                description: 'Complete your weekly goal (25 tasks)',
                icon: '📊',
                category: 'productivity',
                unlocked: false,
                progress: 0,
                target: 25
            },
            
            // Special achievements
            {
                id: 'early_bird',
                title: 'Early Bird',
                description: 'Complete a task before 7 AM',
                icon: '🌅',
                category: 'special',
                unlocked: false,
                progress: 0,
                target: 1
            },
            {
                id: 'night_owl',
                title: 'Night Owl',
                description: 'Complete a task after 11 PM',
                icon: '🌙',
                category: 'special',
                unlocked: false,
                progress: 0,
                target: 1
            },
            {
                id: 'weekend_warrior',
                title: 'Weekend Warrior',
                description: 'Complete 5 tasks on a weekend',
                icon: '🎉',
                category: 'special',
                unlocked: false,
                progress: 0,
                target: 5
            }
        ];
    }

    setOnAchievementUnlocked(callback: (achievement: Achievement) => void) {
        this.onAchievementUnlocked = callback;
    }

    updateProgress(logs: ActionLog[], streak: number): AchievementNotification[] {
        const notifications: AchievementNotification[] = [];
        const completedCount = logs.filter(l => l.actionType === 'completed').length;

        // Update milestone achievements with actual count
        this.updateAchievement('first_task', completedCount, false);
        this.updateAchievement('ten_tasks', completedCount, false);
        this.updateAchievement('fifty_tasks', completedCount, false);
        this.updateAchievement('hundred_tasks', completedCount, false);

        // Update streak achievements with actual streak
        this.updateAchievement('first_streak', streak, false);
        this.updateAchievement('week_streak', streak, false);
        this.updateAchievement('month_streak', streak, false);

        // Update productivity achievements
        this.updateAchievement('daily_goal', this.getTodayCount(logs), false);
        this.updateAchievement('weekly_goal', this.getWeekCount(logs), false);

        // Check special achievements
        this.checkSpecialAchievements(logs);

        // Check for newly unlocked achievements
        for (const achievement of this.achievements) {
            if (achievement.progress >= achievement.target && !achievement.unlocked) {
                achievement.unlocked = true;
                achievement.unlockedAt = new Date();
                this.unlockedIds.add(achievement.id);
                
                // Persist the unlocked state
                this.saveUnlockedAchievements();

                if (this.onAchievementUnlocked) {
                    this.onAchievementUnlocked(achievement);
                }

                notifications.push({
                    achievement,
                    message: `🏆 Unlocked: ${achievement.title}!`
                });
            }
        }

        return notifications;
    }

    private updateAchievement(id: string, progress: number, capAtTarget: boolean = false) {
        const achievement = this.achievements.find(a => a.id === id);
        if (achievement && !achievement.unlocked) {
            achievement.progress = capAtTarget ? Math.min(progress, achievement.target) : progress;
        }
    }

    private getTodayCount(logs: ActionLog[]): number {
        const today = new Date().toISOString().split('T')[0];
        return logs.filter(l => {
            const logDate = new Date(l.timestamp).toISOString().split('T')[0];
            return l.actionType === 'completed' && logDate === today;
        }).length;
    }

    private getWeekCount(logs: ActionLog[]): number {
        const weekAgo = new Date();
        weekAgo.setDate(weekAgo.getDate() - 7);
        return logs.filter(l => {
            const logDate = new Date(l.timestamp);
            return l.actionType === 'completed' && logDate >= weekAgo;
        }).length;
    }

    private checkSpecialAchievements(logs: ActionLog[]) {
        const completedLogs = logs.filter(l => l.actionType === 'completed');

        // Early Bird
        const earlyBird = completedLogs.find(l => {
            const hour = new Date(l.timestamp).getHours();
            return hour < 7;
        });
        if (earlyBird) {
            this.updateAchievement('early_bird', 1);
        }

        // Night Owl
        const nightOwl = completedLogs.find(l => {
            const hour = new Date(l.timestamp).getHours();
            return hour >= 23;
        });
        if (nightOwl) {
            this.updateAchievement('night_owl', 1);
        }

        // Weekend Warrior
        const weekendCount = completedLogs.filter(l => {
            const day = new Date(l.timestamp).getDay();
            return day === 0 || day === 6; // Sunday or Saturday
        }).length;
        this.updateAchievement('weekend_warrior', weekendCount);
    }

    getAchievements(): Achievement[] {
        return this.achievements;
    }

    getUnlockedAchievements(): Achievement[] {
        return this.achievements.filter(a => a.unlocked);
    }

    getLockedAchievements(): Achievement[] {
        return this.achievements.filter(a => !a.unlocked);
    }

    getAchievementById(id: string): Achievement | undefined {
        return this.achievements.find(a => a.id === id);
    }

    getTotalProgress(): number {
        return this.achievements.filter(a => a.unlocked).length;
    }

    getTotalAchievements(): number {
        return this.achievements.length;
    }

    getProgressPercentage(): number {
        return Math.round((this.getTotalProgress() / this.getTotalAchievements()) * 100);
    }

    reset() {
        this.unlockedIds.clear();
        this.initializeAchievements();
    }
}

// Singleton export
export const achievementManager = new AchievementManager();
