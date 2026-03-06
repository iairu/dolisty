<script lang="ts">
   import { onMount, onDestroy } from 'svelte';
   import { fade, fly } from 'svelte/transition';
   import TaskInput from '../Task/TaskInput.svelte';
   import type { ParsedInput } from '../../lib/SmartInput/InputParser';

   let { isOpen = false, onclose, onsubmit } = $props<{
       isOpen: boolean;
       onclose: () => void;
       onsubmit: (task: ParsedInput | { title: string }) => void;
   }>();

   let modalContainer = $state<HTMLDivElement | null>(null);

   function handleKeydown(e: KeyboardEvent) {
       if (e.key === 'Escape' && isOpen) {
           onclose();
       }
   }

   function handleBackdropClick(e: MouseEvent) {
       if (e.target === modalContainer) {
           onclose();
       }
   }

   function handleTaskSubmit(task: ParsedInput | { title: string }) {
       onsubmit(task);
       onclose();
   }
   
   onMount(() => {
       window.addEventListener('keydown', handleKeydown);
   });
   
   onDestroy(() => {
       if (typeof window !== 'undefined') {
           window.removeEventListener('keydown', handleKeydown);
       }
   });
</script>

{#if isOpen}
   <!-- svelte-ignore a11y_click_events_have_key_events -->
   <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
   <div 
       class="backdrop" 
       bind:this={modalContainer}
       onclick={handleBackdropClick}
       transition:fade={{ duration: 150 }}
       tabindex="-1"
       role="dialog"
       aria-modal="true"
   >
       <div 
           class="modal-content"
           transition:fly={{ y: -20, duration: 200 }}
       >
           <TaskInput 
               autofocus={true}
               placeholder="Add a task (e.g., 'Buy milk tmrw p1 #Personal')" 
               onsubmit={handleTaskSubmit} 
           />
       </div>
   </div>
{/if}

<style>
   .backdrop {
       position: fixed;
       top: 0;
       left: 0;
       width: 100vw;
       height: 100vh;
       background: rgba(0, 0, 0, 0.4);
       z-index: 9999; /* Highest priority */
       display: flex;
       justify-content: center;
       align-items: flex-start;
       padding-top: 15vh;
       backdrop-filter: blur(2px);
   }

    .modal-content {
        width: 100%;
        max-width: 600px;
        background: var(--color-bg-base);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: 8px 16px;
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .modal-content {
        border: var(--border-outset);
    }

    @media (max-width: 600px) {
        .backdrop {
            padding-top: 8vh;
            padding-left: 12px;
            padding-right: 12px;
        }
        .modal-content {
            border-radius: 6px;
        }
    }
</style>
