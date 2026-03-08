<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import { activeAdapter } from '../../services/Adapter';
  import DatePicker from './DatePicker.svelte';
  import CommentThread from './CommentThread.svelte';
  import ShortcutHint from '../UI/ShortcutHint.svelte';

  let isDatePickerOpen = $state(false);

  let { 
      task, 
      subtasks = [], 
      projects = [],
      onsave,
      oncreateSubtask,
      ontoggleSubtask,
      onclose
  } = $props<{ 
      task: TodoItem, 
      subtasks: TodoItem[],
      projects: Project[],
      onsave: (updatedTask: TodoItem) => void,
      oncreateSubtask: (detail: { parentId: string, title: string }) => void,
      ontoggleSubtask: (sub: TodoItem) => void,
      onclose: () => void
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
  // svelte-ignore state_referenced_locally
  let tags = $state<string[]>(task.tags || []);
  let newTagInput = $state('');
  
  let newSubtaskTitle = $state('');

  // Sync state when task prop changes
  $effect(() => {
      title = task.title;
      notes = task.notes || '';
      priority = task.priority;
      dueDateStr = task.dueDate ? new Date(task.dueDate).toISOString().split('T')[0] : '';
      projectId = task.projectId || 'inbox';
      attachments = task.attachments || [];
      tags = task.tags || [];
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
          tags,
          updatedAt: new Date()
      };
      onsave(updatedTask);
      onclose(); // Close after saving
  }

  function addTag() {
      const t = newTagInput.trim().toLowerCase().replace(/[^a-z0-9_-]/g, '');
      if (t && !tags.includes(t)) tags = [...tags, t];
      newTagInput = '';
  }

  function removeTag(tag: string) {
      tags = tags.filter(t => t !== tag);
  }

  function addSubtask() {
      if (!newSubtaskTitle.trim()) return;
      oncreateSubtask({ parentId: task.id, title: newSubtaskTitle });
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

<svelte:window onkeydown={(e) => {
    if (e.key === 'Escape' && !isDatePickerOpen) {
        onclose();
    }
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        save();
    }
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    
    if (e.key.toLowerCase() === 'd') {
        isDatePickerOpen = true;
    }
    if (e.key.toLowerCase() === 'p') {
        document.getElementById('priority')?.focus();
    }
    if (e.key.toLowerCase() === 's') {
        document.getElementById('new-subtask-input')?.focus();
    }
    if (e.key.toLowerCase() === 't') {
        document.getElementById('tag-input')?.focus();
    }
    if (e.key.toLowerCase() === 'a') {
        document.querySelector<HTMLInputElement>('input[type="file"]')?.click();
    }
}} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div 
    class="modal-backdrop"
    role="button"
    tabindex="0"
    onclick={onclose}
    aria-label="Close modal"
>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div 
        class="modal-container"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
    >
        <div class="modal-header">
             <input type="text" class="title-input" bind:value={title} placeholder="Task Name" />
             <button class="close-btn" onclick={onclose}>&times;</button>
        </div>
        
        <div class="modal-body">
            <!-- Left Column: Meat -->
            <div class="modal-main">
                 <textarea class="notes-input" bind:value={notes} placeholder="Description"></textarea>
                 
                 <!-- Subtasks Section -->
                 <div class="section">
                     <div class="section-header">Sub-tasks</div>
                     <ul class="subtask-list">
                         {#each subtasks as sub (sub.id)}
                             <li class="subtask-item" onclick={() => ontoggleSubtask(sub)} style="cursor:pointer">
                                 <div class="circle" class:checked={sub.isChecked}>
                                     {#if sub.isChecked}<span class="checkmark">✓</span>{/if}
                                 </div>
                                 <span class:checked={sub.isChecked}>{sub.title}</span>
                             </li>
                         {/each}
                     </ul>
                     <div class="add-subtask-row">
                         <input 
                            type="text" 
                            bind:value={newSubtaskTitle} 
                            placeholder="Add sub-task" id="new-subtask-input" 
                            onkeydown={(e) => e.key === 'Enter' && addSubtask()}
                         />
                         <button onclick={addSubtask} class="add-btn">Add <ShortcutHint key="S" /></button>
                     </div>
                 </div>

                  <!-- Comments Section -->
                  <div class="section">
                       <CommentThread
                           comments={task.comments ?? []}
                           taskId={task.id}
                           onaddComment={async (detail: { taskId: string, text: string }) => {
                               const c = await activeAdapter.addComment(detail.taskId, detail.text);
                               task = { ...task, comments: [...(task.comments ?? []), c] };
                               window.dispatchEvent(new Event('taskToggled')); // Refresh views if needed
                           }}
                       />
                  </div>
            </div>

            <!-- Right Column: Metadata Sidebar -->
            <div class="modal-sidebar">
                 <div class="form-group">
                     <label for="project">Project</label>
                     <select id="project" bind:value={projectId}>
                         <option value="inbox">Inbox</option>
                         {#each projects.filter(p => p.id !== 'inbox' && p.name.toLowerCase() !== 'inbox') as p}
                             <option value={p.id}>{p.name}</option>
                         {/each}
                     </select>
                 </div>
                 
                 <div class="form-group date-group">
                     <label for="due-date-btn">Due Date <ShortcutHint key="D" /></label>
                     <button id="due-date-btn" class="date-trigger" onclick={() => isDatePickerOpen = true}>
                         {dueDateStr ? new Date(dueDateStr).toLocaleDateString() : 'Add Due Date'}
                     </button>
                     <DatePicker 
                         value={dueDateStr} 
                         isOpen={isDatePickerOpen}
                         onselect={(e) => { dueDateStr = e.detail.date; isDatePickerOpen = false; }}
                         onclose={() => isDatePickerOpen = false}
                     />
                 </div>
                 
                 <div class="form-group">
                     <label for="priority">Priority <ShortcutHint key="P" /></label>
                     <select id="priority" bind:value={priority}>
                         <option value={1}>Priority 1</option>
                         <option value={2}>Priority 2</option>
                         <option value={3}>Priority 3</option>
                         <option value={4}>Priority 4</option>
                     </select>
                 </div>

                 <!-- Tags Section -->
                 <div class="form-group">
                     <label for="tag-input">Tags <ShortcutHint key="T" /></label>
                     <div class="tags-editor">
                         {#each tags as tag}
                             <span class="tag-pill">
                                 @{tag}
                                 <button class="plain-btn tag-remove" onclick={() => removeTag(tag)} aria-label="Remove tag">
                                     ×
                                 </button>
                             </span>
                         {/each}
                         <input
                             id="tag-input"
                             type="text"
                             class="tag-input"
                             bind:value={newTagInput}
                             placeholder="Add tag…"
                             onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addTag(); } }}
                         />
                     </div>
                 </div>

                 <!-- Attachments Section -->
                 <div class="section attachments-section">
                     <span class="form-label">Attachments</span>
                     <ul class="attachment-list">
                         {#each attachments as attId}
                             <li class="attachment-item">
                                 📎 {attId.substring(0,8)}
                             </li>
                         {/each}
                     </ul>
                     <div class="file-upload">
                         <label class="btn secondary small">
                             <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48"></path></svg>
                             Add File <ShortcutHint key="A" />
                             <input type="file" onchange={handleFileUpload} style="display: none;" />
                         </label>
                     </div>
                 </div>
            </div>
        </div>
        
        <div class="modal-footer">
            <button class="btn secondary" onclick={onclose}>Cancel <ShortcutHint key="Esc" /></button>
            <button class="btn primary" onclick={save}>Save <ShortcutHint key="⌘ Enter" /></button>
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
        padding-top: 5vh;
        z-index: 2000;
        backdrop-filter: blur(2px);
    }
    
    .modal-container {
        width: 100%;
        max-width: 800px;
        max-height: 90vh;
        background: var(--color-bg-base);
        border-radius: var(--border-radius-base);
        box-shadow: var(--shadow-modal);
        display: flex;
        flex-direction: column;
        overflow: hidden;
        animation: scaleIn 0.2s ease-out;
    }

    :root[data-theme="retro98"] .modal-container {
        border: var(--border-outset);
    }
    
    .modal-header {
        padding: 16px 24px;
        display: flex;
        gap: 16px;
        border-bottom: 1px solid var(--color-divider);
        align-items: center;
        background: var(--color-bg-base);
        z-index: 2;
    }
    
    .title-input {
        flex: 1;
        font-size: 20px;
        border: 1px solid transparent;
        border-radius: 4px;
        padding: 4px 8px;
        background: transparent;
        color: var(--color-text-primary);
        font-weight: 700;
        transition: border-color 0.2s, background-color 0.2s;
    }
    .title-input:focus { 
        outline: none;
        border-color: var(--color-border);
        background-color: var(--color-bg-hover);
    }
    
    .close-btn {
        background: var(--color-bg-hover);
        background: transparent;
        border: var(--button-border);
        font-size: 20px;
        cursor: pointer;
        padding: 4px 10px;
        color: var(--color-text-secondary);
        border-radius: var(--button-radius);
        display: flex;
        align-items: center;
        gap: 4px;
        transition: all 0.15s;
    }
    .close-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }
    
    :root[data-theme="retro98"] .close-btn {
        border: var(--border-outset);
        border-radius: 0;
        background: #c0c0c0;
        color: black;
        width: 18px;
        height: 18px;
        font-size: 14px;
        justify-content: center;
        padding: 0;
        font-weight: bold;
    }
    :root[data-theme="retro98"] .close-btn:active {
        border: var(--border-inset);
    }
    
    .modal-body {
        padding: 24px;
        display: grid;
        grid-template-columns: 2fr 1fr;
        gap: 32px;
        overflow-y: auto;
    }

    @media (max-width: 768px) {
        .modal-body {
            grid-template-columns: 1fr;
            padding: 16px;
        }
    }
    
    .modal-main {
        display: flex;
        flex-direction: column;
        gap: 24px;
    }

    .modal-sidebar {
        display: flex;
        flex-direction: column;
        gap: 20px;
        background: var(--color-bg-sidebar);
        padding: 16px;
        border-radius: var(--button-radius);
        border: var(--button-border);
    }
    
    :root[data-theme="retro98"] .modal-sidebar {
        border: var(--border-inset);
    }
    
    .notes-input {
        width: 100%;
        min-height: 120px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        padding: 12px;
        font-family: inherit;
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        resize: vertical;
        font-size: 14px;
        line-height: 1.5;
        transition: border-color 0.2s, background-color 0.2s;
        box-shadow: none;
    }
    .notes-input:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }
    
    .form-group {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }
    
    .form-group label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }
    
    .form-group.date-group {
        position: relative;
    }

    .date-trigger {
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
        text-align: left;
        width: 100%;
        transition: border-color 0.2s;
    }
    
    :root[data-theme="retro98"] .date-trigger {
        border: var(--border-inset);
        background: white;
    }

    .date-trigger:hover {
        border-color: var(--color-text-secondary);
    }
    
    select {
        padding: 3px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
    }
    select:hover {
        border-color: var(--color-text-secondary);
    }
    
    .modal-footer {
        padding: 16px 24px;
        border-top: 1px solid var(--color-divider);
        display: flex;
        justify-content: flex-end;
        gap: 12px;
        background: var(--color-bg-base);
    }
    
    .btn {
        padding: 8px 16px;
        border-radius: var(--button-radius);
        cursor: pointer;
        font-weight: 600;
        font-size: 13px;
        border: var(--button-border);
        background: var(--button-bg);
        color: var(--button-text);
        transition: all 0.2s;
        display: inline-flex;
        align-items: center;
        gap: 6px;
    }
    
    .btn.secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        border-color: var(--color-border);
    }
    .btn.secondary:hover {
        opacity: 0.8;
    }
    
    .btn.primary {
        background: var(--color-priority-1);
        color: white;
    }
    .btn.primary:hover {
        filter: brightness(0.9);
    }

    .section {
        display: flex;
        flex-direction: column;
        gap: 12px;
    }
    .section-header {
        font-size: 16px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .subtask-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .subtask-item {
        display: flex;
        align-items: center;
        gap: 12px;
        font-size: 14px;
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-base);
    }
    :root[data-theme="retro98"] .subtask-item {
        border: var(--border-inset);
    }
    .circle {
        width: 16px; height: 16px;
        border: 1px solid var(--color-text-secondary);
        border-radius: 50%;
        cursor: pointer;
        transition: all 0.2s;
    }
    .circle.checked { 
        background: var(--color-text-secondary); 
    }
    .subtask-item span.checked { 
        text-decoration: line-through; 
        color: var(--color-text-secondary); 
    }

    .add-subtask-row {
        display: flex;
        gap: 8px;
    }
    .add-subtask-row input {
        flex: 1;
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        font-size: 14px;
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] .add-subtask-row input {
        border: var(--border-inset);
    }
    .add-subtask-row input:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }
    .add-btn {
        padding: 0 16px;
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-weight: 600;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        cursor: pointer;
    }

    .attachments-section label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .attachment-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .attachment-item {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 13px;
        color: var(--color-text-primary);
        padding: 6px 10px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 4px;
    }
    
    .btn.small {
        font-size: 12px;
        padding: 6px 12px;
        width: 100%;
        justify-content: center;
    }

    /* ── Tags editor ──────────────────────────────────────────────────────── */
    .tags-editor {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
        align-items: center;
        min-height: 36px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        padding: 3px 8px;
        background: var(--color-bg-base);
    }

    .tag-pill {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        padding: 2px 8px 2px 8px;
        border-radius: 20px;
        background: color-mix(in srgb, var(--color-priority-2) 12%, transparent);
        border: 1px solid color-mix(in srgb, var(--color-priority-2) 30%, transparent);
        font-size: 12px;
        color: var(--color-priority-2);
        font-family: var(--font-family-mono);
    }

    .tag-remove {
        font-size: 14px;
        line-height: 1;
        cursor: pointer;
        color: var(--color-text-secondary);
        padding: 0;
        width: 16px;
        height: 16px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 50%;
    }
    .tag-remove:hover { color: var(--color-priority-1); background: none !important; }

    .tag-input {
        flex: 1;
        min-width: 80px;
        border: none;
        background: transparent;
        font-size: 13px;
        color: var(--color-text-primary);
        padding: 4px 0;
    }
    .tag-input:focus { outline: none; }
</style>
