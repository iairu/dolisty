<script lang="ts">
    import { onMount } from 'svelte';
    import type { ActionLog } from '../../lib/types';
    import { activeAdapter } from '../../services/Adapter';

    const DAILY_GOAL = 5;
    const WEEKLY_GOAL = 25;

    type DayData = { label: string; count: number; date: string };

    let logs = $state<ActionLog[]>([]);
    let loading = $state(true);

    onMount(async () => {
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
            try { logs = await activeAdapter.getActionLogs(); } catch(e) {}
        };
        window.addEventListener('taskToggled', refreshHandler);
        return () => window.removeEventListener('taskToggled', refreshHandler);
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

    let karmaLevel = $derived.by(() => {
        if (karmaPoints >= 5000) return { title: 'Enlightened', color: '#8b5cf6' };
        if (karmaPoints >= 2000) return { title: 'Promaster', color: '#f59e0b' };
        if (karmaPoints >= 500) return { title: 'Expert', color: '#3b82f6' };
        if (karmaPoints >= 100) return { title: 'Intermediate', color: '#10b981' };
        return { title: 'Beginner', color: '#6b7280' };
    });
</script>

<div class="karma-view">
    {#if loading}
        <div class="loading">Loading your productivity data…</div>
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
    {/if}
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
</style>
