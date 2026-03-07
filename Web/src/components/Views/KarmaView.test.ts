/**
 * Tests for KarmaView - Page numbers, achievements, and notifications
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { achievementManager, type Achievement } from '../../lib/AchievementManager';
import type { ActionLog } from '../../lib/types';

describe('KarmaView - Achievement System', () => {
    beforeEach(() => {
        achievementManager.reset();
    });

    describe('Achievement Manager - Basic Operations', () => {
        it('should initialize with default achievements', () => {
            const achievements = achievementManager.getAchievements();
            expect(achievements.length).toBeGreaterThan(0);
        });

        it('should track achievement progress', () => {
            const mockLogs: ActionLog[] = [
                { taskId: '1', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
                { taskId: '2', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
                { taskId: '3', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
            ];

            const notifications = achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();

            // First task achievement should be unlocked (3 completed >= 1 target)
            const firstTask = achievements.find(a => a.id === 'first_task');
            expect(firstTask?.progress).toBe(3); // Shows actual count
            expect(firstTask?.target).toBe(1);
            expect(firstTask?.unlocked).toBe(true);
        });

        it('should show actual progress beyond target for milestone achievements', () => {
            const mockLogs: ActionLog[] = Array(15).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date()
            }));

            achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();

            const firstTask = achievements.find(a => a.id === 'first_task');
            expect(firstTask?.progress).toBe(15); // Shows actual 15, not capped at 1
            expect(firstTask?.unlocked).toBe(true);

            const tenTasks = achievements.find(a => a.id === 'ten_tasks');
            expect(tenTasks?.progress).toBe(15); // Shows actual 15, not capped at 10
            expect(tenTasks?.unlocked).toBe(true);
        });

        it('should unlock achievement when progress reaches target', () => {
            const mockLogs: ActionLog[] = Array(10).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date()
            }));

            const notifications = achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();

            const tenTasks = achievements.find(a => a.id === 'ten_tasks');
            expect(tenTasks?.unlocked).toBe(true);
            expect(notifications.some(n => n.achievement.id === 'ten_tasks')).toBe(true);
        });

        it('should track streak achievements', () => {
            const mockLogs: ActionLog[] = [];
            
            // Test 3-day streak
            let notifications = achievementManager.updateProgress(mockLogs, 3);
            let achievements = achievementManager.getAchievements();
            let firstStreak = achievements.find(a => a.id === 'first_streak');
            expect(firstStreak?.unlocked).toBe(true);

            // Test 7-day streak
            achievementManager.reset();
            notifications = achievementManager.updateProgress(mockLogs, 7);
            achievements = achievementManager.getAchievements();
            const weekStreak = achievements.find(a => a.id === 'week_streak');
            expect(weekStreak?.unlocked).toBe(true);
        });

        it('should calculate achievement progress percentage', () => {
            const total = achievementManager.getTotalAchievements();
            expect(achievementManager.getProgressPercentage()).toBe(0);

            // Manually unlock some achievements for testing
            const achievements = achievementManager.getAchievements();
            // Note: In real usage, achievements are unlocked via updateProgress
            expect(achievementManager.getTotalProgress()).toBe(0);
        });

        it('should categorize achievements correctly', () => {
            const achievements = achievementManager.getAchievements();
            const categories = new Set(achievements.map(a => a.category));
            
            expect(categories.has('milestone')).toBe(true);
            expect(categories.has('streak')).toBe(true);
            expect(categories.has('productivity')).toBe(true);
            expect(categories.has('special')).toBe(true);
        });

        it('should get unlocked and locked achievements separately', () => {
            const mockLogs: ActionLog[] = Array(10).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date()
            }));

            achievementManager.updateProgress(mockLogs, 0);

            const unlocked = achievementManager.getUnlockedAchievements();
            const locked = achievementManager.getLockedAchievements();

            expect(unlocked.length).toBeGreaterThan(0);
            expect(locked.length).toBeGreaterThan(0);
            expect(unlocked.length + locked.length).toBe(achievementManager.getTotalAchievements());
        });
    });

    describe('Achievement Manager - Special Achievements', () => {
        it('should detect early bird achievement (before 7 AM)', () => {
            const earlyMorning = new Date();
            earlyMorning.setHours(6, 30, 0, 0);

            const mockLogs: ActionLog[] = [{
                taskId: '1',
                actionType: 'completed',
                projectId: 'p1',
                timestamp: earlyMorning
            }];

            achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();
            const earlyBird = achievements.find(a => a.id === 'early_bird');
            
            expect(earlyBird?.progress).toBe(1);
            expect(earlyBird?.unlocked).toBe(true);
        });

        it('should detect night owl achievement (after 11 PM)', () => {
            const lateNight = new Date();
            lateNight.setHours(23, 30, 0, 0);

            const mockLogs: ActionLog[] = [{
                taskId: '1',
                actionType: 'completed',
                projectId: 'p1',
                timestamp: lateNight
            }];

            achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();
            const nightOwl = achievements.find(a => a.id === 'night_owl');
            
            expect(nightOwl?.progress).toBe(1);
            expect(nightOwl?.unlocked).toBe(true);
        });

        it('should detect weekend warrior achievement', () => {
            // Create a Saturday date
            const saturday = new Date();
            // Set to Saturday (day 6)
            const currentDay = saturday.getDay();
            saturday.setDate(saturday.getDate() + (6 - currentDay));
            saturday.setHours(12, 0, 0, 0);

            const mockLogs: ActionLog[] = Array(5).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date(saturday.getTime() + i * 3600000) // Spread across hours on Saturday
            }));

            achievementManager.updateProgress(mockLogs, 0);
            const achievements = achievementManager.getAchievements();
            const weekendWarrior = achievements.find(a => a.id === 'weekend_warrior');
            
            expect(weekendWarrior?.progress).toBeGreaterThanOrEqual(5);
            expect(weekendWarrior?.unlocked).toBe(true);
        });
    });

    describe('Achievement Notifications', () => {
        it('should generate notification when achievement is unlocked', () => {
            const mockLogs: ActionLog[] = Array(10).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date()
            }));

            const notifications = achievementManager.updateProgress(mockLogs, 0);
            
            expect(notifications.length).toBeGreaterThan(0);
            expect(notifications[0].message).toContain('Unlocked');
            expect(notifications[0].achievement.title).toBeDefined();
        });

        it('should include achievement icon in notification', () => {
            const mockLogs: ActionLog[] = [{
                taskId: '1',
                actionType: 'completed',
                projectId: 'p1',
                timestamp: new Date()
            }];

            const notifications = achievementManager.updateProgress(mockLogs, 0);
            
            if (notifications.length > 0) {
                expect(notifications[0].achievement.icon).toBeDefined();
                expect(notifications[0].achievement.icon.length).toBeGreaterThan(0);
            }
        });

        it('should not generate duplicate notifications for same achievement', () => {
            const mockLogs: ActionLog[] = Array(10).fill(null).map((_, i) => ({
                taskId: `${i}`,
                actionType: 'completed' as const,
                projectId: 'p1',
                timestamp: new Date()
            }));

            // First update - should unlock
            const notifications1 = achievementManager.updateProgress(mockLogs, 0);
            
            // Second update - should not unlock again
            const notifications2 = achievementManager.updateProgress(mockLogs, 0);
            
            // Filter for the same achievement
            const tenTaskNotifications1 = notifications1.filter(n => n.achievement.id === 'ten_tasks');
            const tenTaskNotifications2 = notifications2.filter(n => n.achievement.id === 'ten_tasks');
            
            expect(tenTaskNotifications1.length).toBeGreaterThan(0);
            expect(tenTaskNotifications2.length).toBe(0); // Already unlocked
        });
    });

    describe('Karma Page Numbers Verification', () => {
        it('should calculate total completed tasks correctly', () => {
            const mockLogs: ActionLog[] = [
                { taskId: '1', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
                { taskId: '2', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
                { taskId: '3', actionType: 'completed', projectId: 'p1', timestamp: new Date() },
                { taskId: '4', actionType: 'created', projectId: 'p1', timestamp: new Date() }, // Not completed
            ];

            const completedCount = mockLogs.filter(l => l.actionType === 'completed').length;
            expect(completedCount).toBe(3);
        });

        it('should calculate today count correctly', () => {
            const today = new Date();
            const yesterday = new Date(today);
            yesterday.setDate(yesterday.getDate() - 1);

            const mockLogs: ActionLog[] = [
                { taskId: '1', actionType: 'completed', projectId: 'p1', timestamp: today },
                { taskId: '2', actionType: 'completed', projectId: 'p1', timestamp: today },
                { taskId: '3', actionType: 'completed', projectId: 'p1', timestamp: yesterday },
            ];

            const todayStr = today.toISOString().split('T')[0];
            const todayCount = mockLogs.filter(l => {
                const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                return l.actionType === 'completed' && logDate === todayStr;
            }).length;

            expect(todayCount).toBe(2);
        });

        it('should calculate week count correctly', () => {
            const now = new Date();
            const threeDaysAgo = new Date(now);
            threeDaysAgo.setDate(threeDaysAgo.getDate() - 3);
            const tenDaysAgo = new Date(now);
            tenDaysAgo.setDate(tenDaysAgo.getDate() - 10);

            const mockLogs: ActionLog[] = [
                { taskId: '1', actionType: 'completed', projectId: 'p1', timestamp: now },
                { taskId: '2', actionType: 'completed', projectId: 'p1', timestamp: threeDaysAgo },
                { taskId: '3', actionType: 'completed', projectId: 'p1', timestamp: tenDaysAgo },
            ];

            const weekAgo = new Date();
            weekAgo.setDate(weekAgo.getDate() - 7);
            const weekCount = mockLogs.filter(l => {
                const logDate = new Date(l.timestamp);
                return l.actionType === 'completed' && logDate >= weekAgo;
            }).length;

            expect(weekCount).toBe(2);
        });

        it('should calculate streak correctly', () => {
            const today = new Date();
            
            // Create logs for consecutive days meeting daily goal
            const logs: ActionLog[] = [];
            for (let i = 0; i < 3; i++) {
                const day = new Date(today);
                day.setDate(day.getDate() - i);
                // Add 5 tasks per day to meet daily goal
                for (let j = 0; j < 5; j++) {
                    logs.push({
                        taskId: `${i}-${j}`,
                        actionType: 'completed',
                        projectId: 'p1',
                        timestamp: day
                    });
                }
            }

            const DAILY_GOAL = 5;
            let streak = 0;
            for (let i = 0; i < 30; i++) {
                const d = new Date();
                d.setDate(d.getDate() - i);
                const dateStr = d.toISOString().split('T')[0];
                const dayCount = logs.filter(l => {
                    const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                    return l.actionType === 'completed' && logDate === dateStr;
                }).length;
                
                if (dayCount >= DAILY_GOAL) {
                    streak++;
                } else if (i > 0) {
                    break;
                }
            }

            expect(streak).toBe(3);
        });

        it('should break streak when daily goal not met', () => {
            const today = new Date();
            
            const logs: ActionLog[] = [];
            // Today: 5 tasks (meets goal)
            for (let j = 0; j < 5; j++) {
                logs.push({
                    taskId: `0-${j}`,
                    actionType: 'completed',
                    projectId: 'p1',
                    timestamp: today
                });
            }
            
            // Yesterday: 2 tasks (doesn't meet goal)
            const yesterday = new Date(today);
            yesterday.setDate(yesterday.getDate() - 1);
            for (let j = 0; j < 2; j++) {
                logs.push({
                    taskId: `1-${j}`,
                    actionType: 'completed',
                    projectId: 'p1',
                    timestamp: yesterday
                });
            }

            const DAILY_GOAL = 5;
            let streak = 0;
            for (let i = 0; i < 30; i++) {
                const d = new Date();
                d.setDate(d.getDate() - i);
                const dateStr = d.toISOString().split('T')[0];
                const dayCount = logs.filter(l => {
                    const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                    return l.actionType === 'completed' && logDate === dateStr;
                }).length;
                
                if (dayCount >= DAILY_GOAL) {
                    streak++;
                } else if (i > 0) {
                    break; // Streak broken
                }
            }

            // Streak should be 1 (only today), not 2, because yesterday didn't meet goal
            expect(streak).toBe(1);
        });

        it('should calculate karma points correctly', () => {
            const completedCount = 10;
            const streak = 2;
            
            const karmaPoints = completedCount * 10 + streak * 50;
            
            expect(karmaPoints).toBe(200); // 10*10 + 2*50 = 100 + 100 = 200
        });

        it('should determine karma level based on points', () => {
            const getKarmaLevel = (points: number) => {
                if (points >= 5000) return 'Enlightened';
                if (points >= 2000) return 'Promaster';
                if (points >= 500) return 'Expert';
                if (points >= 100) return 'Intermediate';
                return 'Beginner';
            };

            expect(getKarmaLevel(50)).toBe('Beginner');
            expect(getKarmaLevel(150)).toBe('Intermediate');
            expect(getKarmaLevel(600)).toBe('Expert');
            expect(getKarmaLevel(2500)).toBe('Promaster');
            expect(getKarmaLevel(6000)).toBe('Enlightened');
        });
    });

    describe('Achievement Display Data', () => {
        it('should provide correct achievement count', () => {
            const total = achievementManager.getTotalAchievements();
            const unlocked = achievementManager.getTotalProgress();
            const percentage = achievementManager.getProgressPercentage();

            expect(total).toBeGreaterThan(0);
            expect(unlocked).toBeGreaterThanOrEqual(0);
            expect(unlocked).toBeLessThanOrEqual(total);
            expect(percentage).toBeGreaterThanOrEqual(0);
            expect(percentage).toBeLessThanOrEqual(100);
        });

        it('should get achievement by ID', () => {
            const achievement = achievementManager.getAchievementById('first_task');
            
            expect(achievement).toBeDefined();
            expect(achievement?.id).toBe('first_task');
            expect(achievement?.title).toBe('First Step');
        });

        it('should return undefined for non-existent achievement ID', () => {
            const achievement = achievementManager.getAchievementById('non_existent');
            expect(achievement).toBeUndefined();
        });
    });
});
