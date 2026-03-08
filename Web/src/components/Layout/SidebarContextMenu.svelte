<script lang="ts">
  import { onMount } from 'svelte';

  let { 
      x, 
      y, 
      type,
      id,
      name,
      onaction,
      onclose
  } = $props<{ 
      x: number, 
      y: number, 
      type: 'project' | 'group',
      id: string,
      name: string,
      onaction?: (detail: { action: 'rename' | 'delete', type: 'project' | 'group', id: string, name: string }) => void,
      onclose?: () => void
  }>();
  
  let menuEl: HTMLDivElement;
  
  function handleClickOutside(e: MouseEvent) {
      if (menuEl && !menuEl.contains(e.target as Node)) {
          onclose?.();
      }
  }
  
  onMount(() => {
      // Adjust position if out of bounds
      const rect = menuEl.getBoundingClientRect();
      let safeX = x;
      let safeY = y;
      
      if (x + rect.width > window.innerWidth - 8) safeX = window.innerWidth - rect.width - 8;
      if (y + rect.height > window.innerHeight - 8) safeY = window.innerHeight - rect.height - 8;
      
      menuEl.style.left = `${safeX}px`;
      menuEl.style.top = `${safeY}px`;
      
      document.addEventListener('click', handleClickOutside);
      // Also close on right click elsewhere
      document.addEventListener('contextmenu', handleClickOutside);
      
      return () => {
          document.removeEventListener('click', handleClickOutside);
          document.removeEventListener('contextmenu', handleClickOutside);
      };
  });
  
  function action(act: 'rename' | 'delete') {
      onaction?.({ action: act, type, id, name });
      onclose?.();
  }
</script>

<div class="context-menu" bind:this={menuEl}>
    <div class="menu-item header">
        {name.substring(0, 30)}{name.length > 30 ? '...' : ''}
    </div>
    <div class="divider"></div>
    
    <button class="menu-item" onclick={() => action('rename')}>
        <span class="icon">✏️</span> Rename {type === 'project' ? 'Project' : 'Group'}
    </button>
    
    <button class="menu-item delete" onclick={() => action('delete')}>
        <span class="icon">🗑️</span> Delete {type === 'project' ? 'Project' : 'Group'}
    </button>
</div>

<style>
    .context-menu {
        position: fixed;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
        border-radius: 6px;
        z-index: 1100; /* Higher than task context menu if needed */
        min-width: 180px;
        padding: 4px;
        color: var(--color-text-primary);
        font-size: var(--font-size-base);
        margin: 0;
    }
    
    .menu-item {
        display: flex;
        align-items: center;
        width: 100%;
        padding: 3px 12px;
        background: none;
        border: none;
        border-radius: 4px;
        text-align: left;
        cursor: pointer;
        color: var(--color-text-primary);
        font-size: var(--font-size-base);
        gap: 12px;
        transition: background-color 0.15s;
    }

    .icon {
        width: 16px;
        display: inline-flex;
        justify-content: center;
    }

    .menu-item:hover {
        background-color: var(--color-bg-hover);
    }
    
    .menu-item.header {
        font-weight: 500;
        color: var(--color-text-secondary);
        cursor: default;
        background: none;
        font-size: var(--font-size-xs);
        text-transform: uppercase;
        letter-spacing: 0.5px;
        padding-top: 6px;
        padding-bottom: 6px;
    }
    
    .divider {
        height: 1px;
        background: var(--color-divider);
        margin: 4px -4px;
    }
    
    .menu-item.delete {
        color: var(--color-priority-1);
    }
    .menu-item.delete:hover {
        background-color: rgb(from var(--color-priority-1) r g b / 0.1);
    }

    :root[data-theme="retro98"] .context-menu {
        border: var(--border-outset);
        background: #c0c0c0;
        color: black;
        box-shadow: none;
    }
    :root[data-theme="retro98"] .menu-item:hover {
        background-color: #000080;
        color: white;
    }
    :root[data-theme="retro98"] .divider {
        border-top: 1px solid #808080;
        border-bottom: 1px solid #ffffff;
        background: none;
    }
</style>
