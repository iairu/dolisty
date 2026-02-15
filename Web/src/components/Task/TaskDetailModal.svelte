<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import { activeAdapter } from '../../services/Adapter';

  const dispatch = createEventDispatcher();

  let { task, subtasks = [], projects = [] } = $props<{ 
      task: TodoItem, 
      subtasks: TodoItem[],
      projects: Project[] 
  }>();

  // Local state for editing
  // svelte-ignore state_referenced_locally
  let title = $state(task.title);
  // svelte-ignore state_referenced_locally
  let notes = $state(task.notes || '');
  // svelte-ignore state_referenced_locally
  let priority = $state(task.priority);
  // svelte-ignore state_referenced_locally
  let dueDateStr = $state(task.dueDate ? new Date(task.dueDate).toISOString().split('T')[0] : '');
  // svelte-ignore state_referenced_locally
  let projectId = $state(task.projectId || 'inbox');
  // svelte-ignore state_referenced_locally
  let attachments = $state(task.attachments || []);
  
  let newSubtaskTitle = $state('');

  // Sync state when task prop changes (even with keying, this is good practice)
  $effect(() => {
      title = task.title;
      notes = task.notes || '';
      priority = task.priority;
      dueDateStr = task.dueDate ? new Date(task.dueDate).toISOString().split('T')[0] : '';
      projectId = task.projectId || 'inbox';
      attachments = task.attachments || [];
  });
  
  function save() {
      const updatedTask: TodoItem = {
          ...task,
          title,
          notes,
          priority,
          projectId: projectId === 'inbox' ? undefined : projectId,
          dueDate: dueDateStr ? new Date(dueDateStr) : undefined,
          attachments,
          updatedAt: new Date()
      };
      
      dispatch('save', updatedTask);
  }
  
  function close() {
      dispatch('close');
  }

  function addSubtask() {
      if (!newSubtaskTitle.trim()) return;
      dispatch('createSubtask', { parentId: task.id, title: newSubtaskTitle });
      newSubtaskTitle = '';
  }

  async function handleFileUpload(e: Event) {
      const input = e.target as HTMLInputElement;
      if (!input.files || input.files.length === 0) return;
      
      const file = input.files[0];
      try {
          const id = await activeAdapter.saveAttachment(file);
          attachments = [...attachments, id];
      } catch (err) {
          console.error("Upload failed", err);
          alert("Upload failed");
      }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div 
    class="modal-backdrop"
    role="button"
    tabindex="0"
    onclick={close}
    aria-label="Close modal"
>
    <div 
        class="modal-content"
        role="dialog"
        aria-modal="true"
        onclick={(e) => e.stopPropagation()}
        tabindex="-1"
    >
        <div class="modal-header">
             <input type="text" class="title-input" bind:value={title} placeholder="Task Title" />
             <button class="close-btn" onclick={close}>&times;</button>
        </div>
        
        <div class="modal-body">
             <textarea class="notes-input" bind:value={notes} placeholder="Notes..."></textarea>
             
             <div class="form-group">
                 <label for="project">Project</label>
                 <select id="project" bind:value={projectId}>
                     <option value="inbox">Inbox</option>
                     {#each projects as p}
                         <option value={p.id}>{p.name}</option>
                     {/each}
                 </select>
             </div>
             
             <div class="row">
                 <div class="form-group">
                     <label for="priority">Priority</label>
                     <select id="priority" bind:value={priority}>
                         <option value={1}>P1 (Highest)</option>
                         <option value={2}>P2</option>
                         <option value={3}>P3</option>
                         <option value={4}>P4 (Lowest)</option>
                     </select>
                 </div>
                 
                 <div class="form-group">
                     <label for="dueDate">Due Date</label>
                     <input type="date" id="dueDate" bind:value={dueDateStr} />
                 </div>
             </div>

             <!-- Subtasks Section -->
             <div class="section">
                 <div class="section-header">Subtasks</div>
                 <ul class="subtask-list">
                     {#each subtasks as sub (sub.id)}
                         <li class="subtask-item">
                             <div class="circle" class:checked={sub.isChecked}></div>
                             <span class:checked={sub.isChecked}>{sub.title}</span>
                         </li>
                     {/each}
                 </ul>
                 <div class="add-subtask-row">
                     <input 
                        type="text" 
                        bind:value={newSubtaskTitle} 
                        placeholder="Add a subtask..." 
                        onkeydown={(e) => e.key === 'Enter' && addSubtask()}
                     />
                     <button onclick={addSubtask}>+</button>
                 </div>
             </div>

             <!-- Attachments Section -->
             <div class="section">
                 <div class="section-header">Attachments</div>
                 <ul class="attachment-list">
                     {#each attachments as attId}
                         <li class="attachment-item">
                             <span class="icon">📎</span>
                             <span class="name">Attachment {attId.substring(0,6)}...</span>
                             <!-- In real app, we'd fetch name metadata -->
                         </li>
                     {/each}
                 </ul>
                 <div class="file-upload">
                     <label class="btn secondary small">
                         Add File
                         <input type="file" onchange={handleFileUpload} style="display: none;" />
                     </label>
                 </div>
             </div>
        </div>
        
        <div class="modal-footer">
            <button class="btn secondary" onclick={close}>Cancel</button>
            <button class="btn primary" onclick={save}>Save</button>
        </div>
    </div>
</div>

<style>
    .modal-backdrop {
        position: fixed;
        top: 0; left: 0; right: 0; bottom: 0;
        background: rgba(0,0,0,0.5);
        display: flex;
        justify-content: center;
        align-items: flex-start;
        padding-top: 100px;
        z-index: 2000;
        backdrop-filter: blur(2px);
    }
    
    .modal-content {
        background: var(--color-bg-base);
        width: 90%;
        max-width: 600px;
        border-radius: 8px;
        box-shadow: 0 4px 20px rgba(0,0,0,0.2);
        display: flex;
        flex-direction: column;
        overflow: hidden;
        border: 1px solid var(--color-border);
    }
    
    .modal-header {
        padding: var(--spacing-md);
        display: flex;
        gap: var(--spacing-md);
        border-bottom: 1px solid var(--color-divider);
        align-items: center;
    }
    
    .title-input {
        flex: 1;
        font-size: 18px;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-weight: 600;
    }
    .title-input:focus { outline: none; }
    
    .close-btn {
        background: none;
        border: none;
        font-size: 20px;
        cursor: pointer;
        color: var(--color-text-secondary);
    }
    
    .modal-body {
        padding: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: var(--spacing-md);
    }
    
    .notes-input {
        width: 100%;
        min-height: 100px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        padding: 8px;
        font-family: inherit;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        resize: vertical;
    }
    
    .row {
        display: flex;
        gap: var(--spacing-md);
    }
    
    .form-group {
        display: flex;
        flex-direction: column;
        gap: 4px;
        flex: 1;
    }
    
    label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
    }
    
    select, input[type="date"] {
        padding: 6px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
    }
    
    .modal-footer {
        padding: var(--spacing-md);
        border-top: 1px solid var(--color-divider);
        display: flex;
        justify-content: flex-end;
        gap: var(--spacing-md);
        background: var(--color-bg-sidebar);
    }
    
    .btn {
        padding: 6px 16px;
        border-radius: 4px;
        cursor: pointer;
        font-weight: 600;
        border: 1px solid transparent;
    }
    
    .btn.secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        border-color: var(--color-border);
    }
    
    .btn.primary {
        background: var(--color-priority-1);
        color: white;
    }
    .btn.primary:hover {
        background-color: var(--color-primary-hover);
    }

    .section {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }
    .section-header {
        font-size: 13px;
        font-weight: 600;
        color: var(--color-text-primary);
        border-bottom: 1px solid var(--color-divider);
        padding-bottom: 4px;
        margin-bottom: 4px;
    }

    .subtask-list, .attachment-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .subtask-item {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 13px;
        padding: 4px;
    }
    .circle {
        width: 14px; height: 14px;
        border: 1px solid var(--color-text-secondary);
        border-radius: 50%;
    }
    .circle.checked { background: var(--color-text-secondary); }
    .subtask-item span.checked { text-decoration: line-through; color: var(--color-text-secondary); }

    .add-subtask-row {
        display: flex;
        gap: 8px;
    }
    .add-subtask-row input {
        flex: 1;
        padding: 6px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        font-size: 13px;
    }
    .add-subtask-row button {
        padding: 0 12px;
        background: var(--color-bg-sidebar);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        cursor: pointer;
    }

    .attachment-item {
        display: flex;
        align-items: center;
        gap: 6px;
        font-size: 13px;
        color: var(--color-primary);
        padding: 4px;
        background: var(--color-bg-hover);
        border-radius: 4px;
    }
    
    .btn.small {
        font-size: 12px;
        padding: 4px 8px;
    }
</style>
