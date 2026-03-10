<script lang="ts">
  import { createEventDispatcher, onMount, onDestroy } from 'svelte';
  import type { Project } from '../lib/types';

  const dispatch = createEventDispatcher();

  let {
      selectedCount,
      projects = [],
      showMoveDropdown = false
  } = $props<{
      selectedCount: number,
      projects?: Project[],
      showMoveDropdown?: boolean
  }>();

  let isDropdownOpen = $state(false);

  function emit(action: string, value?: any) {
      dispatch('action', { action, value });
  }

  function toggleDropdown(e: MouseEvent) {
      e.stopPropagation();
      isDropdownOpen = !isDropdownOpen;
  }

  function selectProject(projectId: string) {
      emit('move', projectId);
      isDropdownOpen = false;
  }

  function handleClickOutside(e: MouseEvent) {
      const target = e.target as HTMLElement;
      if (isDropdownOpen && !target.closest('.dropdown')) {
          isDropdownOpen = false;
      }
  }

  onMount(() => {
      document.addEventListener('click', handleClickOutside);
  });

  onDestroy(() => {
      document.removeEventListener('click', handleClickOutside);
  });
</script>

<div class="bulk-action-bar" role="toolbar" aria-label="Bulk actions">
    <div class="selection-info">
        <span class="count">{selectedCount} selected</span>
        <button class="clear-btn" onclick={() => emit('clear')} title="Clear selection">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18"></line>
                <line x1="6" y1="6" x2="18" y2="18"></line>
            </svg>
        </button>
    </div>

    <div class="actions">
        <button class="action-btn" onclick={() => emit('complete')} title="Complete selected">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M20 6L9 17l-5-5"></path>
            </svg>
            <span>Complete</span>
        </button>

        <button class="action-btn" onclick={() => emit('delete')} title="Delete selected">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="3,6 5,6 21,6"></polyline>
                <path d="M19,6v14a2,2,0,0,1-2,2H7a2,2,0,0,1-2-2V6m3,0V4a2,2,0,0,1,2-2h4a2,2,0,0,1,2,2v2"></path>
            </svg>
            <span>Delete</span>
        </button>

        {#if showMoveDropdown && projects.length > 1}
            <div class="dropdown">
                <button class="action-btn dropdown-toggle" onclick={toggleDropdown} aria-expanded={isDropdownOpen}>
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M5 12h14M12 5l7 7-7 7"></path>
                    </svg>
                    <span>Move to</span>
                </button>
                {#if isDropdownOpen}
                <div class="dropdown-menu">
                    {#each projects.filter(p => p.id !== 'inbox') as project}
                        <button class="dropdown-item" onclick={(e) => {
                            e.stopPropagation();
                            selectProject(project.id);
                        }}>
                            <span class="dot" style="background-color: {project.color}"></span>
                            {project.name}
                        </button>
                    {/each}
                    <button class="dropdown-item" onclick={(e) => {
                        e.stopPropagation();
                        selectProject('inbox');
                    }}>
                        <span class="dot" style="background-color: #808080"></span>
                        Inbox
                    </button>
                </div>
                {/if}
            </div>
        {/if}
    </div>
</div>

<style>
    .bulk-action-bar {
        position: fixed;
        bottom: 24px;
        left: 50%;
        transform: translateX(-50%);
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 12px;
        padding: 12px 16px;
        display: flex;
        align-items: center;
        gap: 16px;
        box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
        z-index: 1250;
        animation: slideUp 0.2s ease-out;
    }

    /* Mobile: lower z-index than sidebar (1100), hamburger (1200), and overlay (1050), but higher than task input (100) */
    @media (max-width: 768px) {
        .bulk-action-bar {
            z-index: 1025;
        }
    }

    @keyframes slideUp {
        from {
            opacity: 0;
            transform: translateX(-50%) translateY(20px);
        }
        to {
            opacity: 1;
            transform: translateX(-50%) translateY(0);
        }
    }

    .selection-info {
        display: flex;
        align-items: center;
        gap: 8px;
        padding-right: 16px;
        border-right: 1px solid var(--color-divider);
    }

    .count {
        font-size: var(--font-size-sm);
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .clear-btn {
        background: none;
        border: none;
        padding: 4px;
        cursor: pointer;
        color: var(--color-text-secondary);
        border-radius: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
    }

    .clear-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-priority-1);
    }

    .actions {
        display: flex;
        gap: 8px;
    }

    .action-btn {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 8px 12px;
        background: var(--button-bg);
        border: var(--button-border);
        border-radius: 8px;
        color: var(--button-text);
        font-size: var(--font-size-sm);
        font-weight: 500;
        cursor: pointer;
        transition: all 0.15s;
    }

    .action-btn:hover {
        background: var(--color-bg-hover);
        transform: translateY(-1px);
    }

    .action-btn:active {
        transform: translateY(0);
    }

    .dropdown {
        position: relative;
    }

    .dropdown-toggle {
        position: relative;
    }

    .dropdown-toggle[aria-expanded="true"] {
        background: var(--color-bg-hover);
    }

    .dropdown-menu {
        position: absolute;
        bottom: 100%;
        left: 0;
        margin-bottom: 8px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 8px;
        box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
        min-width: 180px;
        padding: 4px;
        display: flex;
        flex-direction: column;
        z-index: 1001;
    }

    .dropdown-item {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px 12px;
        background: none;
        border: none;
        border-radius: 6px;
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        cursor: pointer;
        text-align: left;
        transition: background-color 0.15s;
    }

    .dropdown-item:hover {
        background: var(--color-bg-hover);
    }

    .dot {
        width: 10px;
        height: 10px;
        border-radius: 50%;
        flex-shrink: 0;
    }

    :root[data-theme="retro98"] .bulk-action-bar {
        border: 2px solid #000000;
        border-radius: 0;
        box-shadow: none;
    }

    :root[data-theme="retro98"] .action-btn {
        border: 2px outset #ffffff;
        background: #c0c0c0;
        color: black;
        border-radius: 0;
    }

    :root[data-theme="retro98"] .action-btn:hover {
        border-style: inset;
    }

    :root[data-theme="retro98"] .dropdown-menu {
        border: 2px solid #000000;
        border-radius: 0;
    }

    /* Mobile responsive: wrap actions on small screens */
    @media (max-width: 480px) {
        .bulk-action-bar {
            bottom: 0;
            left: 0;
            right: 0;
            transform: none;
            border-radius: 12px 12px 0 0;
            padding: 12px;
            flex-direction: column;
            gap: 12px;
            max-width: calc(100% - 24px);
            margin: 0 12px;
        }

        .selection-info {
            padding-right: 0;
            border-right: none;
            border-bottom: 1px solid var(--color-divider);
            padding-bottom: 8px;
            width: 100%;
            justify-content: space-between;
        }

        .actions {
            width: 100%;
            flex-wrap: wrap;
            justify-content: center;
            gap: 6px;
        }

        .action-btn {
            padding: 6px 10px;
            font-size: var(--font-size-xs);
        }

        .dropdown-menu {
            left: 50%;
            transform: translateX(-50%);
            min-width: 200px;
        }
    }
</style>
