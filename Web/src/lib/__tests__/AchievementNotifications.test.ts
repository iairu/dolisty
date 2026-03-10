import { describe, it, expect, beforeEach, afterEach } from 'vitest';
import { AchievementManager, type Achievement } from '../AchievementManager';

/**
 * Unit tests for achievement notification persistence
 * Ensures notifications only appear when achievements are newly unlocked,
 * not when refreshing the page with already-earned achievements
 */
describe('Achievement Notifications - Persistence', () => {
    const ACHIEVEMENT_STORAGE_KEY = 'achievements_unlocked_v1';
    
    beforeEach(() => {
        // Clear localStorage before each test
        localStorage.clear();
    });

    afterEach(() => {
        // Clean up after tests
        localStorage.removeItem(ACHIEVEMENT_STORAGE_KEY);
    });

    describe('Loading unlocked achievements', () => {
        it('should load unlocked state from localStorage on initialization', () => {
            // Pre-populate localStorage with unlocked achievements
            const unlockedData = {
                unlockedIds: ['first_task', 'ten_tasks']
            };
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify(unlockedData));

            const manager = new AchievementManager();
            const achievements = manager.getAchievements();

            // Check that achievements are marked as unlocked
            const firstTask = achievements.find(a => a.id === 'first_task');
            const tenTasks = achievements.find(a => a.id === 'ten_tasks');
            const fiftyTasks = achievements.find(a => a.id === 'fifty_tasks');

            expect(firstTask?.unlocked).toBe(true);
            expect(tenTasks?.unlocked).toBe(true);
            expect(fiftyTasks?.unlocked).toBe(false);
        });

        it('should handle empty localStorage gracefully', () => {
            const manager = new AchievementManager();
            const achievements = manager.getAchievements();

            // All achievements should be locked initially
            achievements.forEach(a => {
                expect(a.unlocked).toBe(false);
            });
        });

        it('should handle malformed localStorage data', () => {
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, 'invalid json');

            // Should not throw, should just use empty set
            const manager = new AchievementManager();
            const achievements = manager.getAchievements();

            achievements.forEach(a => {
                expect(a.unlocked).toBe(false);
            });
        });

        it('should handle partial data in localStorage', () => {
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify({}));

            const manager = new AchievementManager();
            const achievements = manager.getAchievements();

            // Should not crash, all should be locked
            achievements.forEach(a => {
                expect(a.unlocked).toBe(false);
            });
        });
    });

    describe('Notification triggering', () => {
        it('should NOT trigger notification for already unlocked achievement on page refresh', () => {
            // Simulate a user who has already unlocked first_task
            const unlockedData = {
                unlockedIds: ['first_task']
            };
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify(unlockedData));

            const manager = new AchievementManager();
            
            // Create mock logs with 5 completed tasks (enough to unlock first_task)
            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
                { id: '2', actionType: 'completed' as const, timestamp: new Date().toISOString() },
                { id: '3', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            // Call updateProgress (simulating page refresh)
            const notifications = manager.updateProgress(mockLogs, 0);

            // Should NOT have notification for first_task since it was already unlocked
            const firstTaskNotification = notifications.find(
                n => n.achievement.id === 'first_task'
            );
            expect(firstTaskNotification).toBeUndefined();
        });

        it('should trigger notification for newly unlocked achievement', () => {
            // Start with no unlocked achievements
            const manager = new AchievementManager();
            
            // Create mock logs with enough tasks to unlock first_task
            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            // Call updateProgress
            const notifications = manager.updateProgress(mockLogs, 0);

            // Should have notification for first_task
            const firstTaskNotification = notifications.find(
                n => n.achievement.id === 'first_task'
            );
            expect(firstTaskNotification).toBeDefined();
            expect(firstTaskNotification?.achievement.title).toBe('First Step');
        });

        it('should save unlocked state to localStorage when achievement is unlocked', () => {
            const manager = new AchievementManager();
            
            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            manager.updateProgress(mockLogs, 0);

            // Check localStorage was updated
            const stored = localStorage.getItem(ACHIEVEMENT_STORAGE_KEY);
            expect(stored).toBeDefined();
            
            const unlockedData = JSON.parse(stored!);
            expect(unlockedData.unlockedIds).toContain('first_task');
        });

        it('should persist multiple unlocked achievements', () => {
            const manager = new AchievementManager();
            
            // Complete 15 tasks (unlocks first_task and ten_tasks)
            const mockLogs = Array.from({ length: 15 }, (_, i) => ({
                id: `${i + 1}`,
                actionType: 'completed' as const,
                timestamp: new Date().toISOString()
            }));

            manager.updateProgress(mockLogs, 0);

            // Check localStorage
            const stored = localStorage.getItem(ACHIEVEMENT_STORAGE_KEY);
            const unlockedData = JSON.parse(stored!);
            
            expect(unlockedData.unlockedIds).toContain('first_task');
            expect(unlockedData.unlockedIds).toContain('ten_tasks');
        });

        it('should not show duplicate notifications for same achievement', () => {
            const manager = new AchievementManager();
            
            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            // First update - should unlock
            const notifications1 = manager.updateProgress(mockLogs, 0);
            expect(notifications1.filter(n => n.achievement.id === 'first_task').length).toBe(1);

            // Second update - should NOT unlock again
            const notifications2 = manager.updateProgress(mockLogs, 0);
            expect(notifications2.filter(n => n.achievement.id === 'first_task').length).toBe(0);
        });
    });

    describe('Callback behavior', () => {
        it('should call onAchievementUnlocked callback only for newly unlocked achievements', () => {
            // Pre-unlock first_task
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify({
                unlockedIds: ['first_task']
            }));

            const manager = new AchievementManager();
            let callbackCalled = false;
            let callbackAchievement: Achievement | null = null;
            manager.setOnAchievementUnlocked((achievement) => {
                callbackCalled = true;
                callbackAchievement = achievement;
            });

            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            manager.updateProgress(mockLogs, 0);

            // Callback should NOT be called for first_task (already unlocked)
            expect(callbackCalled).toBe(false);
            expect(callbackAchievement).toBeNull();
        });

        it('should call onAchievementUnlocked callback for new achievements', () => {
            const manager = new AchievementManager();
            let callbackCalled = false;
            let callbackAchievement: Achievement | null = null;
            manager.setOnAchievementUnlocked((achievement) => {
                callbackCalled = true;
                callbackAchievement = achievement;
            });

            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            manager.updateProgress(mockLogs, 0);

            // Callback should be called for first_task
            expect(callbackCalled).toBe(true);
            expect(callbackAchievement?.id).toBe('first_task');
            expect(callbackAchievement?.unlocked).toBe(true);
        });

        it('should maintain callback after page reload simulation', () => {
            // First session - unlock an achievement
            const manager1 = new AchievementManager();
            let callback1Called = false;
            manager1.setOnAchievementUnlocked(() => {
                callback1Called = true;
            });

            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];
            manager1.updateProgress(mockLogs, 0);

            expect(callback1Called).toBe(true);

            // Simulate page reload - new manager instance
            const manager2 = new AchievementManager();
            let callback2Called = false;
            manager2.setOnAchievementUnlocked(() => {
                callback2Called = true;
            });

            // Call updateProgress again (simulating refresh)
            manager2.updateProgress(mockLogs, 0);

            // Callback should NOT be called (achievement already unlocked)
            expect(callback2Called).toBe(false);
        });
    });

    describe('Edge cases', () => {
        it('should handle localStorage quota exceeded gracefully', () => {
            const manager = new AchievementManager();
            
            // Mock localStorage.setItem to throw
            const originalSetItem = localStorage.setItem;
            localStorage.setItem = () => {
                throw new Error('QuotaExceededError');
            };

            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            // Should not throw
            expect(() => manager.updateProgress(mockLogs, 0)).not.toThrow();

            // Restore
            localStorage.setItem = originalSetItem;
        });

        it('should handle achievement with no logs', () => {
            const manager = new AchievementManager();
            const notifications = manager.updateProgress([], 0);

            // No achievements should be unlocked with empty logs
            expect(notifications.length).toBe(0);
        });

        it('should correctly track unlocked count across sessions', () => {
            // Session 1: Unlock first_task (1 task)
            const manager1 = new AchievementManager();
            const mockLogs1 = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];
            manager1.updateProgress(mockLogs1, 0);

            const unlocked1 = manager1.getUnlockedAchievements();
            expect(unlocked1.length).toBeGreaterThanOrEqual(1);
            expect(unlocked1.map(a => a.id)).toContain('first_task');

            // Session 2: Simulate page reload
            const manager2 = new AchievementManager();
            
            // Should have at least first_task unlocked
            const unlocked2Initial = manager2.getUnlockedAchievements();
            expect(unlocked2Initial.map(a => a.id)).toContain('first_task');
            const initialCount = unlocked2Initial.length;

            // Unlock another achievement (complete 10 tasks total, unlocks ten_tasks)
            const mockLogs2 = Array.from({ length: 10 }, (_, i) => ({
                id: `${i + 1}`,
                actionType: 'completed' as const,
                timestamp: new Date().toISOString()
            }));
            manager2.updateProgress(mockLogs2, 0);

            // Should have at least first_task and ten_tasks unlocked
            const unlocked2Final = manager2.getUnlockedAchievements();
            const unlockedIds = unlocked2Final.map(a => a.id);
            expect(unlocked2Final.length).toBeGreaterThan(initialCount);
            expect(unlockedIds).toContain('first_task');
            expect(unlockedIds).toContain('ten_tasks');

            // Session 3: Verify persistence
            const manager3 = new AchievementManager();
            const unlocked3 = manager3.getUnlockedAchievements();
            expect(unlocked3.map(a => a.id)).toContain('first_task');
            expect(unlocked3.map(a => a.id)).toContain('ten_tasks');
        });

        it('should not unlock achievement if progress is exactly at target but already unlocked', () => {
            // Pre-unlock first_task
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify({
                unlockedIds: ['first_task']
            }));

            const manager = new AchievementManager();
            
            // Progress exactly at target
            const mockLogs = [
                { id: '1', actionType: 'completed' as const, timestamp: new Date().toISOString() },
            ];

            const notifications = manager.updateProgress(mockLogs, 0);
            
            // Should not trigger notification
            expect(notifications.find(n => n.achievement.id === 'first_task')).toBeUndefined();
        });
    });

    describe('Multiple achievements', () => {
        it('should unlock multiple achievements in single updateProgress call', () => {
            const manager = new AchievementManager();
            
            // Complete 55 tasks (unlocks first_task, ten_tasks, fifty_tasks)
            const mockLogs = Array.from({ length: 55 }, (_, i) => ({
                id: `${i + 1}`,
                actionType: 'completed' as const,
                timestamp: new Date().toISOString()
            }));

            const notifications = manager.updateProgress(mockLogs, 0);

            // Should have notifications for all newly unlocked
            const unlockedIds = notifications.map(n => n.achievement.id);
            expect(unlockedIds).toContain('first_task');
            expect(unlockedIds).toContain('ten_tasks');
            expect(unlockedIds).toContain('fifty_tasks');
        });

        it('should only notify for newly unlocked, not previously unlocked', () => {
            // Pre-unlock first_task and ten_tasks
            localStorage.setItem(ACHIEVEMENT_STORAGE_KEY, JSON.stringify({
                unlockedIds: ['first_task', 'ten_tasks']
            }));

            const manager = new AchievementManager();
            
            // Complete 55 tasks
            const mockLogs = Array.from({ length: 55 }, (_, i) => ({
                id: `${i + 1}`,
                actionType: 'completed' as const,
                timestamp: new Date().toISOString()
            }));

            const notifications = manager.updateProgress(mockLogs, 0);

            // Should only notify for fifty_tasks (newly unlocked)
            const unlockedIds = notifications.map(n => n.achievement.id);
            expect(unlockedIds).not.toContain('first_task');
            expect(unlockedIds).not.toContain('ten_tasks');
            expect(unlockedIds).toContain('fifty_tasks');
        });
    });
});
