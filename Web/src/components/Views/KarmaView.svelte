<script lang="ts">
    import { onMount } from 'svelte';
    import type { ActionLog } from '../../lib/types';
    import { activeAdapter } from '../../services/Adapter';
    import { achievementManager, type Achievement } from '../../lib/AchievementManager';
    import { karmaNotificationService } from '../../lib/KarmaNotificationService';

    let { gameModeEnabled = false } = $props<{ gameModeEnabled?: boolean }>();

    const DAILY_GOAL = 5;
    const WEEKLY_GOAL = 25;

    type DayData = { label: string; count: number; date: string };

    let logs = $state<ActionLog[]>([]);
    let loading = $state(true);
    let achievements = $state<Achievement[]>([]);
    let achievementNotifications = $state<{ achievement: Achievement, message: string }[]>([]);
    let showAchievements = $state(false);
    
    // Track previous game mode state to detect changes
    let prevGameMode = $state(false);

    onMount(async () => {
        // Set up achievement unlock callback
        achievementManager.setOnAchievementUnlocked((achievement) => {
            // Show browser notification
            achievementNotifications.push({
                achievement,
                message: `🏆 Unlocked: ${achievement.title}!`
            });

            // Show karma notification banner
            if (gameModeEnabled) {
                karmaNotificationService.showAchievement(achievement.title, achievement.icon);
            }

            // Auto-hide after 5 seconds
            setTimeout(() => {
                achievementNotifications = achievementNotifications.filter(
                    n => n.achievement.id !== achievement.id
                );
            }, 5000);
        });

        try {
            // Add a timeout fallback so we don't hang forever if the adapter/bridge stalls
            await Promise.race([
                refreshLogs(),
                new Promise((_, reject) => setTimeout(() => reject(new Error('Timeout loading karma')), 3000))
            ]);
        } catch (e) {
            console.error("Karma loading failed:", e);
            // Fallback to empty if it times out
            if (logs.length === 0) logs = [];
        } finally {
            loading = false;
        }

        // Listen for task toggle events to keep logs live
        const refreshHandler = async () => {
            try {
                // Small delay to ensure adapter has saved the task
                await new Promise(resolve => setTimeout(resolve, 50));
                const newLogs = await activeAdapter.getActionLogs();
                // Force reactivity by creating new array reference
                logs = [...newLogs];
                // Update achievements when logs change
                achievementNotifications = achievementManager.updateProgress(logs, streak);
                achievements = [...achievementManager.getAchievements()];
            } catch(e) {
                console.warn('Failed to refresh karma logs:', e);
            }
        };
        window.addEventListener('taskToggled', refreshHandler);

        // Initial achievement load
        achievements = [...achievementManager.getAchievements()];
        achievementNotifications = achievementManager.updateProgress(logs, streak);
        
        // Listen for explicit refresh requests (e.g., when game mode is enabled)
        const refreshHandlerFromEvent = async () => {
            try {
                await refreshLogs();
                achievements = [...achievementManager.getAchievements()];
                achievementNotifications = achievementManager.updateProgress(logs, streak);
            } catch(e) {
                console.warn('Failed to refresh karma from event:', e);
            }
        };
        window.addEventListener('refreshKarma', refreshHandlerFromEvent);

        return () => {
            window.removeEventListener('taskToggled', refreshHandler);
            window.removeEventListener('refreshKarma', refreshHandlerFromEvent);
        };
    });
    
    // React to game mode being enabled - refresh data when it changes
    $effect(() => {
        if (gameModeEnabled && !prevGameMode) {
            // Game mode just enabled, refresh logs and achievements
            refreshLogs();
            achievements = [...achievementManager.getAchievements()];
            achievementNotifications = achievementManager.updateProgress(logs, streak);
        }
        prevGameMode = gameModeEnabled;
    });

    async function refreshLogs() {
        logs = await activeAdapter.getActionLogs();
    }

    function toDateStr(d: Date | string): string {
        const date = new Date(d);
        return date.toISOString().split('T')[0];
    }

    let completedLogs = $derived(logs.filter(l => l.actionType === 'completed'));

    let last7Days = $derived.by((): DayData[] => {
        const days: DayData[] = [];
        const dayNames = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];
        for (let i = 6; i >= 0; i--) {
            const d = new Date();
            d.setDate(d.getDate() - i);
            const dateStr = toDateStr(d);
            const count = completedLogs.filter(l => toDateStr(l.timestamp) === dateStr).length;
            days.push({ label: dayNames[d.getDay()], count, date: dateStr });
        }
        return days;
    });

    let todayCount = $derived.by(() => {
        const today = toDateStr(new Date());
        return completedLogs.filter(l => toDateStr(l.timestamp) === today).length;
    });

    let weekCount = $derived(last7Days.reduce((sum, d) => sum + d.count, 0));
    let maxCount = $derived(Math.max(...last7Days.map(d => d.count), DAILY_GOAL));

    let streak = $derived.by(() => {
        let count = 0;
        const today = new Date();
        for (let i = 0; i < 30; i++) {
            const d = new Date();
            d.setDate(today.getDate() - i);
            const dateStr = toDateStr(d);
            const dayCount = completedLogs.filter(l => toDateStr(l.timestamp) === dateStr).length;
            if (dayCount >= DAILY_GOAL) {
                count++;
            } else if (i > 0) {
                break; // Streak broken
            }
        }
        return count;
    });

    let karmaPoints = $derived(completedLogs.length * 10 + streak * 50);

    // EXP system - each level requires more EXP
    // Level 1 starts at 0 EXP, Level 2 needs 100 EXP, Level 3 needs 250 EXP total, etc.
    const LEVEL_BASE = 100;
    const LEVEL_MULTIPLIER = 50;
    
    // Calculate level: find the highest level where we have enough EXP
    let currentLevel = $derived.by(() => {
        let level = 1;
        let expNeededForNext = LEVEL_BASE; // Level 1->2 needs 100 EXP
        while (karmaPoints >= expNeededForNext) {
            level++;
            expNeededForNext = LEVEL_BASE * level + (LEVEL_MULTIPLIER * level * (level - 1)) / 2;
        }
        return level;
    });
    
    // EXP at start of current level
    let expAtCurrentLevelStart = $derived.by(() => {
        if (currentLevel === 1) return 0;
        return LEVEL_BASE * (currentLevel - 1) + (LEVEL_MULTIPLIER * (currentLevel - 1) * (currentLevel - 2)) / 2;
    });
    
    // EXP needed for next level
    let expForNextLevel = $derived(LEVEL_BASE * currentLevel + (LEVEL_MULTIPLIER * currentLevel * (currentLevel - 1)) / 2);
    
    // Current EXP progress within this level
    let currentLevelExp = $derived(karmaPoints - expAtCurrentLevelStart);
    
    // Total EXP needed to reach next level from start of current level
    let expNeeded = $derived(expForNextLevel - expAtCurrentLevelStart);
    
    // Progress percentage
    let expProgress = $derived(expNeeded > 0 ? Math.min((currentLevelExp / expNeeded) * 100, 100) : 100);

    let karmaLevel = $derived.by(() => {
        if (karmaPoints >= 5000) return { title: 'Enlightened', color: '#8b5cf6' };
        if (karmaPoints >= 2000) return { title: 'Promaster', color: '#f59e0b' };
        if (karmaPoints >= 500) return { title: 'Expert', color: '#3b82f6' };
        if (karmaPoints >= 100) return { title: 'Intermediate', color: '#10b981' };
        return { title: 'Beginner', color: '#6b7280' };
    });

    let unlockedCount = $derived(achievements.filter(a => a.unlocked).length);
    let totalAchievements = $derived(achievements.length);
    let achievementProgress = $derived(totalAchievements > 0 ? Math.round((unlockedCount / totalAchievements) * 100) : 0);
</script>

<div class="karma-view">
    {#if loading}
        <div class="loading">Loading your productivity data…</div>
    {:else if !gameModeEnabled}
        <div class="empty-state">
            <p>🎮 Game Mode is disabled</p>
            <p class="empty-subtitle">Enable it in Settings to unlock karma, achievements, and EXP</p>
        </div>
    {:else}
        <!-- Streak Banner -->
        <div class="streak-banner" class:active={streak > 0}>
            <span class="streak-flame">{streak > 0 ? '🔥' : '❄️'}</span>
            <div class="streak-info">
                <span class="streak-count">{streak} day streak</span>
                <span class="streak-sub">
                    {#if streak === 0}Complete {DAILY_GOAL} tasks today to start your streak!
                    {:else}Keep completing {DAILY_GOAL}+ tasks daily to maintain it!{/if}
                </span>
            </div>
        </div>

        <!-- EXP Bar -->
        <div class="exp-card">
            <div class="exp-header">
                <span class="exp-level">Level {currentLevel}</span>
                <span class="exp-karma">{karmaPoints} karma</span>
            </div>
            <div class="exp-bar-track">
                <div class="exp-bar-fill" style="width: {expProgress}%"></div>
            </div>
            <div class="exp-fraction">
                <span class="exp-current">{currentLevelExp}</span> / {expNeeded} EXP to Level {currentLevel + 1}
            </div>
        </div>

        <!-- Goals Row -->
        <div class="goals-row">
            <div class="goal-card">
                <div class="goal-label">Today</div>
                <div class="goal-bar-track">
                    <div class="goal-bar-fill" style="width: {Math.min((todayCount / DAILY_GOAL) * 100, 100)}%; --bar-color: var(--color-primary)"></div>
                </div>
                <div class="goal-fraction">
                    <span class="goal-done">{todayCount}</span> / {DAILY_GOAL} tasks
                </div>
            </div>
            <div class="goal-card">
                <div class="goal-label">This Week</div>
                <div class="goal-bar-track">
                    <div class="goal-bar-fill" style="width: {Math.min((weekCount / WEEKLY_GOAL) * 100, 100)}%; --bar-color: var(--color-priority-3)"></div>
                </div>
                <div class="goal-fraction">
                    <span class="goal-done">{weekCount}</span> / {WEEKLY_GOAL} tasks
                </div>
            </div>
        </div>

        <!-- Daily SVG Bar Chart -->
        <div class="chart-card">
            <h3 class="chart-title">Completed Last 7 Days</h3>
            <div class="chart-area">
                <svg width="100%" height="120" viewBox="0 0 280 120" preserveAspectRatio="none">
                    {#each last7Days as day, i}
                        {@const barH = maxCount > 0 ? (day.count / maxCount) * 90 : 0}
                        {@const x = i * 40 + 8}
                        {@const barColor = day.date === new Date().toISOString().split('T')[0] ? 'var(--color-primary)' : 'var(--color-priority-3)'}
                        <rect 
                            x={x} 
                            y={110 - barH} 
                            width="24" 
                            height={barH} 
                            rx="4" 
                            fill={barColor} 
                            opacity="0.85"
                        />
                        <!-- DAILY_GOAL indicator line -->
                        {@const goalY = 110 - (DAILY_GOAL / maxCount) * 90}
                        <line x1={x} y1={goalY} x2={x + 24} y2={goalY} stroke="var(--color-primary)" stroke-dasharray="2,2" opacity="0.4" stroke-width="1" />
                    {/each}
                </svg>
                <div class="chart-labels">
                    {#each last7Days as day}
                        <span class="chart-label" class:today={day.date === new Date().toISOString().split('T')[0]}>
                            {day.label}
                            <span class="bar-count">{day.count}</span>
                        </span>
                    {/each}
                </div>
            </div>
        </div>

        <!-- Summary Stats -->
        <div class="stats-grid">
            <div class="stat-card">
                <span class="stat-number">{completedLogs.length}</span>
                <span class="stat-label">Total Completed</span>
            </div>
            <div class="stat-card">
                <span class="stat-number" style="color: var(--color-priority-3)">{streak}</span>
                <span class="stat-label">Current Streak</span>
            </div>
            <div class="stat-card">
                <span class="stat-number" style="color: {karmaLevel.color}">{karmaLevel.title}</span>
                <span class="stat-label">Karma Level</span>
            </div>
        </div>

        <!-- Achievement Progress Card -->
        <div class="achievement-card">
            <div class="achievement-header">
                <h3 class="achievement-title">🏆 Achievements</h3>
                <button class="toggle-achievements-btn" onclick={() => showAchievements = !showAchievements}>
                    {showAchievements ? 'Hide' : 'Show'} ({unlockedCount}/{totalAchievements})
                </button>
            </div>
            <div class="achievement-progress-bar">
                <div class="achievement-progress-fill" style="width: {achievementProgress}%"></div>
            </div>
            <div class="achievement-summary">
                {unlockedCount} of {totalAchievements} unlocked ({achievementProgress}%)
            </div>

            {#if showAchievements}
                <div class="achievement-gallery">
                    {#each achievements as achievement}
                        <div class="achievement-item" class:unlocked={achievement.unlocked} class:locked={!achievement.unlocked}>
                            <span class="achievement-icon">{achievement.unlocked ? achievement.icon : '🔒'}</span>
                            <div class="achievement-details">
                                <span class="achievement-name">{achievement.title}</span>
                                <span class="achievement-desc">{achievement.description}</span>
                                {#if !achievement.unlocked}
                                    <div class="achievement-progress-mini">
                                        <div class="achievement-progress-mini-fill" style="width: {(achievement.progress / achievement.target) * 100}%"></div>
                                    </div>
                                    <span class="achievement-progress-text">{achievement.progress} / {achievement.target}</span>
                                {/if}
                            </div>
                        </div>
                    {/each}
                </div>
            {/if}
        </div>
    {/if}

    <!-- Achievement Unlock Notifications -->
    {#each achievementNotifications as notification (notification.achievement.id)}
        <div class="achievement-notification">
            <span class="notification-icon">{notification.achievement.icon}</span>
            <div class="notification-content">
                <span class="notification-title">Achievement Unlocked!</span>
                <span class="notification-message">{notification.achievement.title}</span>
            </div>
        </div>
    {/each}
</div>

<style>
    .karma-view {
        flex: 1;
        overflow-y: auto;
        padding: var(--spacing-lg);
        padding-bottom: 80px;
        display: flex;
        flex-direction: column;
        gap: var(--spacing-lg);
    }

    .loading {
        color: var(--color-text-secondary);
        padding: 40px;
        text-align: center;
    }

    .streak-banner {
        display: flex;
        align-items: center;
        gap: var(--spacing-md);
        padding: var(--spacing-md);
        border-radius: var(--border-radius-base);
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .streak-banner {
        border: var(--border-outset);
    }

    .streak-banner.active {
        background: color-mix(in srgb, #f59e0b 8%, transparent);
        border-color: color-mix(in srgb, #f59e0b 25%, transparent);
    }

    .streak-flame {
        font-size: 32px;
    }

    .streak-count {
        font-weight: 700;
        font-size: 18px;
        display: block;
    }

    .streak-sub {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
    }

    /* EXP Card */
    .exp-card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .exp-card {
        border: var(--border-outset);
    }

    .exp-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    .exp-level {
        font-size: var(--font-size-base);
        font-weight: 700;
        color: var(--color-primary);
    }

    .exp-karma {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
    }

    .exp-bar-track {
        height: 12px;
        background: var(--color-divider);
        border-radius: var(--button-radius);
        overflow: hidden;
        border: var(--button-border);
    }

    :root[data-theme="retro98"] .exp-bar-track {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }

    .exp-bar-fill {
        height: 100%;
        background: linear-gradient(90deg, var(--color-primary), var(--color-priority-3));
        border-radius: var(--button-radius);
        transition: width 0.5s ease;
    }

    .exp-fraction {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
    }

    .exp-current {
        font-weight: 700;
        color: var(--color-text-primary);
    }

    .goals-row {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: var(--spacing-md);
    }

    .goal-card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .goal-card {
        border: var(--border-outset);
    }

    .goal-label {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .goal-bar-track {
        height: 8px;
        background: var(--color-divider);
        border-radius: var(--button-radius);
        overflow: hidden;
        border: var(--button-border);
    }

    :root[data-theme="retro98"] .goal-bar-track {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }

    .goal-bar-fill {
        height: 100%;
        background: var(--bar-color);
        border-radius: 4px;
        transition: width 0.5s ease;
    }

    .goal-fraction {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
    }

    .goal-done {
        font-weight: 700;
        color: var(--color-text-primary);
    }

    .chart-card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .chart-card {
        border: var(--border-outset);
    }

    .chart-title {
        margin: 0 0 var(--spacing-md) 0;
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .chart-area {
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .chart-labels {
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        text-align: center;
    }

    .chart-label {
        font-size: 11px;
        color: var(--color-text-secondary);
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 2px;
    }

    .chart-label.today {
        color: var(--color-primary);
        font-weight: 700;
    }

    .bar-count {
        font-size: 11px;
        font-weight: 600;
    }

    .stats-grid {
        display: grid;
        grid-template-columns: repeat(3, 1fr);
        gap: var(--spacing-md);
    }

    .stat-card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        text-align: center;
        display: flex;
        flex-direction: column;
        gap: var(--spacing-xs);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .stat-card {
        border: var(--border-outset);
    }

    .stat-number {
        font-size: 24px;
        font-weight: 800;
        color: var(--color-text-primary);
    }

    .stat-label {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    /* Achievement Card */
    .achievement-card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .achievement-card {
        border: var(--border-outset);
    }

    .achievement-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: var(--spacing-sm);
    }

    .achievement-title {
        margin: 0;
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .toggle-achievements-btn {
        background: var(--color-bg-hover);
        border: none;
        border-radius: var(--button-radius);
        padding: 4px 12px;
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
        cursor: pointer;
        transition: all 0.2s;
    }

    .toggle-achievements-btn:hover {
        background: var(--color-primary);
        color: var(--color-text-on-primary);
    }

    .achievement-progress-bar {
        height: 8px;
        background: var(--color-divider);
        border-radius: var(--button-radius);
        overflow: hidden;
        margin-bottom: var(--spacing-xs);
    }

    .achievement-progress-fill {
        height: 100%;
        background: linear-gradient(90deg, var(--color-primary), var(--color-priority-3));
        border-radius: var(--button-radius);
        transition: width 0.5s ease;
    }

    .achievement-summary {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        margin-bottom: var(--spacing-md);
    }

    .achievement-gallery {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
        margin-top: var(--spacing-md);
        max-height: 400px;
        overflow-y: auto;
    }

    .achievement-item {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
        padding: var(--spacing-sm);
        border-radius: var(--border-radius-base);
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        transition: all 0.2s;
    }

    .achievement-item.unlocked {
        border-color: var(--color-primary);
        background: color-mix(in srgb, var(--color-primary) 5%, transparent);
    }

    .achievement-item.locked {
        opacity: 0.7;
        filter: grayscale(0.5);
    }

    .achievement-icon {
        font-size: 24px;
        flex-shrink: 0;
    }

    .achievement-details {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .achievement-name {
        font-size: var(--font-size-sm);
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .achievement-desc {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
    }

    .achievement-progress-mini {
        height: 4px;
        background: var(--color-divider);
        border-radius: 2px;
        overflow: hidden;
        margin-top: 4px;
    }

    .achievement-progress-mini-fill {
        height: 100%;
        background: var(--color-primary);
        border-radius: 2px;
        transition: width 0.3s ease;
    }

    .achievement-progress-text {
        font-size: 10px;
        color: var(--color-text-secondary);
        margin-top: 2px;
    }

    /* Achievement Notifications */
    .achievement-notification {
        position: fixed;
        bottom: 100px;
        right: 20px;
        background: var(--color-bg-base);
        border: 2px solid var(--color-primary);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-md);
        display: flex;
        align-items: center;
        gap: var(--spacing-md);
        box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
        z-index: 10001;
        animation: slideInRight 0.4s ease-out forwards;
        min-width: 280px;
        max-width: 350px;
    }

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

    .notification-icon {
        font-size: 32px;
        flex-shrink: 0;
    }

    .notification-content {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .notification-title {
        font-size: var(--font-size-sm);
        font-weight: 700;
        color: var(--color-primary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .notification-message {
        font-size: var(--font-size-base);
        color: var(--color-text-primary);
        font-weight: 500;
    }

    @media (max-width: 768px) {
        .achievement-notification {
            bottom: 80px;
            right: 10px;
            left: 10px;
            min-width: auto;
            max-width: none;
        }

        .stats-grid {
            grid-template-columns: 1fr;
            gap: var(--spacing-sm);
        }

        .stat-card {
            flex-direction: row;
            align-items: center;
            justify-content: space-between;
            padding: var(--spacing-sm);
        }

        .stat-number {
            font-size: 20px;
        }

        .chart-labels {
            grid-template-columns: repeat(7, 1fr);
            gap: 2px;
        }

        .chart-label {
            font-size: 9px;
        }

        .bar-count {
            font-size: 9px;
        }

        .achievement-gallery {
            max-height: 300px;
        }
    }

    @media (max-width: 480px) {
        .stats-header {
            grid-template-columns: 1fr;
            gap: var(--spacing-sm);
        }

        .goal-container {
            padding: var(--spacing-sm);
        }

        .goal-label {
            font-size: 11px;
        }

        .goal-fraction {
            font-size: 11px;
        }

        .chart-card {
            padding: var(--spacing-sm);
        }

        .chart-title {
            font-size: 12px;
        }

        .stat-card {
            padding: var(--spacing-sm);
        }

        .stat-number {
            font-size: 18px;
        }

        .stat-label {
            font-size: 9px;
        }
    }
</style>
