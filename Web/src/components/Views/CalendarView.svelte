<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    
    export let tasks: TodoItem[] = [];

    const dispatch = createEventDispatcher();

    // Calendar Logic
    let currentDate = new Date();
    
    $: monthStart = new Date(currentDate.getFullYear(), currentDate.getMonth(), 1);
    $: monthEnd = new Date(currentDate.getFullYear(), currentDate.getMonth() + 1, 0);
    $: daysInMonth = monthEnd.getDate();
    $: startDayOfWeek = monthStart.getDay(); // 0 = Sunday

    $: calendarGrid = buildCalendarGrid(daysInMonth, startDayOfWeek);
    $: tasksByDate = groupTasksByDate(tasks);

    function buildCalendarGrid(days: number, startDay: number) {
        const grid: (number | null)[] = [];
        // Pad empty days
        for (let i = 0; i < startDay; i++) {
            grid.push(null);
        }
        // Fill days
        for (let i = 1; i <= days; i++) {
            grid.push(i);
        }
        return grid;
    }

    function groupTasksByDate(items: TodoItem[]) {
        const map = new Map<string, TodoItem[]>();
        items.forEach(task => {
            if (task.dueDate) {
                const dateKey = new Date(task.dueDate).toDateString();
                if (!map.has(dateKey)) map.set(dateKey, []);
                map.get(dateKey)!.push(task);
            }
        });
        return map;
    }

    function getKey(day: number) {
        return new Date(currentDate.getFullYear(), currentDate.getMonth(), day).toDateString();
    }

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
    
    function prevMonth() {
        currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() - 1, 1);
    }
    
    function nextMonth() {
        currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() + 1, 1);
    }
</script>

<div class="calendar-view">
    <div class="header">
        <button class="icon-btn" on:click={prevMonth}>&lt;</button>
        <h3>{currentDate.toLocaleDateString(undefined, { month: 'long', year: 'numeric' })}</h3>
        <button class="icon-btn" on:click={nextMonth}>&gt;</button>
    </div>
    
    <div class="grid-header">
        <div>Sun</div><div>Mon</div><div>Tue</div><div>Wed</div><div>Thu</div><div>Fri</div><div>Sat</div>
    </div>
    
    <div class="grid">
        {#each calendarGrid as day, i}
             <div class="cell" class:empty={day === null}>
                 {#if day !== null}
                    <div class="day-number">{day}</div>
                    <div class="day-tasks">
                        {#each tasksByDate.get(getKey(day)) || [] as task (task.id)}
                             <div 
                                class="mini-task" 
                                class:completed={task.isChecked}
                                on:click={() => dispatch('edit', task)}
                                on:contextmenu|preventDefault={(e) => dispatch('contextmenu', { task, x: e.clientX, y: e.clientY })}
                             >
                                 <span class="dot" style="background-color: var(--color-priority-{task.priority})"></span>
                                 <span class="title">{task.title}</span>
                             </div>
                        {/each}
                    </div>
                 {/if}
             </div>
        {/each}
    </div>
</div>

<style>
    .calendar-view {
        display: flex;
        flex-direction: column;
        height: 100%;
        overflow: hidden;
    }

    .header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: var(--spacing-sm) var(--spacing-md);
        border-bottom: 1px solid var(--color-divider);
    }

    .header h3 {
        margin: 0;
        font-size: var(--font-size-lg);
    }

    .grid-header {
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        text-align: center;
        padding: var(--spacing-sm) 0;
        font-weight: 600;
        border-bottom: 1px solid var(--color-divider);
        background: var(--color-bg-sidebar);
    }

    .grid {
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        flex: 1;
        overflow-y: auto;
    }

    .cell {
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
        min-height: 100px;
        padding: 4px;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }
    
    .cell.empty {
        background: var(--color-bg-sidebar);
    }

    .day-number {
        font-size: 12px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-align: right;
        margin-bottom: 4px;
    }

    .mini-task {
        font-size: 10px;
        background: var(--color-bg-hover);
        padding: 2px 4px;
        border-radius: 4px;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        display: flex;
        align-items: center;
        gap: 4px;
        cursor: pointer;
    }
    
    .mini-task.completed {
        opacity: 0.5;
        text-decoration: line-through;
    }
    
    .dot {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        flex-shrink: 0;
    }
    
    .icon-btn {
        background: none;
        border: none;
        font-size: 18px;
        cursor: pointer;
        padding: 4px 8px;
    }
</style>
