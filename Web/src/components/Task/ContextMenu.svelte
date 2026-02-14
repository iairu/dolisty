<script lang="ts">
    import { createEventDispatcher, onMount } from 'svelte';
    import { fly } from 'svelte/transition';

    export let x: number;
    export let y: number;
    // Context data (task info)
    export let task: any; 
    export let projects: any[] = []; // Pass projects for "Move to" 

    const dispatch = createEventDispatcher();
    let menuElement: HTMLElement;

    onMount(() => {
        // Adjust position if out of bounds
        if (menuElement) {
            const rect = menuElement.getBoundingClientRect();
            if (x + rect.width > window.innerWidth) x -= rect.width;
            if (y + rect.height > window.innerHeight) y -= rect.height;
        }
    });

    function handleAction(action: string, value?: any) {
        dispatch('action', { action, value, task });
        dispatch('close');
    }
</script>

<div 
    class="context-menu" 
    style="top: {y}px; left: {x}px;"
    bind:this={menuElement}
    transition:fly={{y: -5, duration: 100}}
    on:click|stopPropagation
>
    <!-- Priority -->
    <div class="menu-section">
        <button on:click={() => handleAction('setPriority', 1)} class="menu-item priority-1">
            🔴 Priority 1
        </button>
        <button on:click={() => handleAction('setPriority', 2)} class="menu-item priority-2">
            🟠 Priority 2
        </button>
        <button on:click={() => handleAction('setPriority', 3)} class="menu-item priority-3">
            🔵 Priority 3
        </button>
        <button on:click={() => handleAction('setPriority', 4)} class="menu-item priority-4">
            ⚪ Priority 4
        </button>
    </div>

    <div class="divider"></div>

    <!-- Move to Project -->
    <div class="menu-section">
        <div class="submenu-trigger">
            📂 Move to Project
            <div class="submenu">
                 <button on:click={() => handleAction('moveToProject', null)} class="menu-item">
                    📥 Inbox
                </button>
                {#each projects as proj}
                    <button on:click={() => handleAction('moveToProject', proj.id)} class="menu-item">
                        {proj.name}
                    </button>
                {/each}
            </div>
        </div>
    </div>

    <!-- Due Date Shortcuts -->
    <div class="menu-section">
        <button on:click={() => handleAction('setDueDate', 'today')} class="menu-item">
            📅 Today
        </button>
        <button on:click={() => handleAction('setDueDate', 'tomorrow')} class="menu-item">
            🌅 Tomorrow
        </button>
         <button on:click={() => handleAction('setDueDate', 'next_week')} class="menu-item">
            🗓️ Next Week
        </button>
        <button on:click={() => handleAction('setDueDate', null)} class="menu-item">
            🚫 No Date
        </button>
    </div>

    <div class="divider"></div>

    <!-- Actions -->
    <div class="menu-section">
        <button on:click={() => handleAction('delete')} class="menu-item delete">
            🗑️ Delete Task
        </button>
    </div>
</div>

<div class="backdrop" on:click={() => dispatch('close')}></div>

<style>
    .backdrop {
        position: fixed;
        top: 0; 
        left: 0; 
        width: 100%; 
        height: 100%; 
        z-index: 999;
        background: transparent;
    }

    .context-menu {
        position: fixed;
        z-index: 1000;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        box-shadow: 0 2px 10px rgba(0,0,0,0.2);
        border-radius: 4px;
        padding: 4px 0;
        min-width: 150px;
    }

    .menu-item {
        display: block;
        width: 100%;
        text-align: left;
        padding: 6px 12px;
        background: none;
        border: none;
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
    }

    .menu-item:hover {
        background-color: var(--color-bg-hover);
    }

    .divider {
        height: 1px;
        background: var(--color-divider);
        margin: 4px 0;
    }

    .submenu-trigger {
        position: relative;
        padding: 6px 12px;
        font-size: 13px;
        color: var(--color-text-primary);
        cursor: pointer;
        display: flex;
        justify-content: space-between;
        align-items: center;
    }
    .submenu-trigger:hover {
        background-color: var(--color-bg-hover);
    }
    .submenu-trigger::after {
        content: '›';
        font-size: 16px;
    }
    .submenu {
        display: none;
        position: absolute;
        left: 100%;
        top: 0;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        box-shadow: 0 2px 10px rgba(0,0,0,0.2);
        border-radius: 4px;
        padding: 4px 0;
        min-width: 150px;
        max-height: 300px;
        overflow-y: auto;
    }
    .submenu-trigger:hover .submenu, .submenu:hover {
        display: block;
    }
    
    .priority-1 { color: #d1453b; }
    .priority-2 { color: #eb8909; }
    .priority-3 { color: #246fe0; }
    .delete { color: #d1453b; }
</style>
