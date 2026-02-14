<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    export let tasks: TodoItem[] = [];
    export let projects: any[] = []; // Pass projects

    const dispatch = createEventDispatcher();
    
    function getProjectName(id: string | null) {
        if (!id) return 'Inbox';
        return projects.find(p => p.id === id)?.name || 'Unknown';
    }

    // Group by Date ... (Logic unchanged)
    $: groups = groupTasksByDate(tasks);
    
    // ...

// (Template)
            {#each group.tasks as task (task.id)}
                <div animate:flip={{duration: 200}}>
                     <TaskItem 
                        {task} 
                        projectName={getProjectName(task.projectId)}
                        on:toggle 
                        on:edit 
                        on:contextmenu
                    />
                </div>
            {/each}

    interface DateGroup {
        date: string; // Header title
        tasks: TodoItem[];
        sortKey: number;
    }

    function groupTasksByDate(items: TodoItem[]): DateGroup[] {
        const map = new Map<string, TodoItem[]>();
        const today = new Date();
        today.setHours(0,0,0,0);

        const oneDay = 24 * 60 * 60 * 1000;

        items.forEach(task => {
            if (!task.dueDate) return; // Should be filtered out already but safety check
            
            const d = new Date(task.dueDate);
            d.setHours(0,0,0,0);
            
            // Generate Header
            let header = d.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' });
            
            // Relative headers
            const diffDays = Math.round((d.getTime() - today.getTime()) / oneDay);
            if (diffDays === 0) header = 'Today';
            else if (diffDays === 1) header = 'Tomorrow';
            else if (diffDays > 0 && diffDays < 7) {
                 header = d.toLocaleDateString(undefined, { weekday: 'long' });
            }

            const key = d.toISOString().split('T')[0]; // Sort key
            
            // Map key to header? No, map key to tasks.
            // We need a unique key for the map. 
            // Let's use the Header string if unique for days? 
            // Better use timestamp or ISO date as key.
            
            if (!map.has(key)) map.set(key, []);
            map.get(key)!.push(task);
        });

        // Convert to array and sort
        const result: DateGroup[] = [];
        map.forEach((groupTasks, key) => {
             const d = new Date(key);
             let header = d.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' });
             const diffDays = Math.round((d.getTime() - today.getTime()) / oneDay);
             if (diffDays === 0) header = 'Today';
             else if (diffDays === 1) header = 'Tomorrow';
             else if (diffDays > 0 && diffDays < 7) {
                 header = d.toLocaleDateString(undefined, { weekday: 'long' });
             }

            result.push({
                date: header,
                tasks: groupTasks, // Trust input order? (App sorts by kanban/priority etc)
                sortKey: d.getTime()
            });
        });

        return result.sort((a,b) => a.sortKey - b.sortKey); // Keep date groups sorted by date
    }
    }
</script>

<div class="upcoming-view">
    {#each groups as group (group.date)}
        <div class="day-group">
            <div class="group-header">{group.date} <span>{new Date(group.sortKey).toLocaleDateString()}</span></div>
             {#each group.tasks as task (task.id)}
                <div animate:flip={{duration: 200}}>
                     <TaskItem 
                        {task} 
                        projectName={projects.find(p => p.id === task.projectId)?.name || (task.projectId ? 'Unknown' : 'Inbox')}
                        on:toggle 
                        on:edit 
                        on:contextmenu
                    />
                </div>
            {/each}
        </div>
    {/each}
    {#if groups.length === 0}
        <div class="empty-upcoming">No upcoming tasks!</div>
    {/if}
</div>

<style>
    .upcoming-view {
        padding-bottom: 50px;
    }
    .day-group {
        margin-bottom: 24px;
    }
    .group-header {
        font-size: var(--font-size-lg);
        font-weight: 600;
        border-bottom: 1px solid var(--color-divider);
        padding-bottom: 8px;
        margin-bottom: 12px;
        color: var(--color-text-primary);
        display: flex;
        gap: 8px;
        align-items: baseline;
    }
    .group-header span {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 400;
    }
    .empty-upcoming {
        text-align: center;
        color: var(--color-text-secondary);
        margin-top: 40px;
    }
</style>
