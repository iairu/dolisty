<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import { fade, fly } from 'svelte/transition';
    import type { TodoItem } from '../../lib/types';
    import AttachmentList from './AttachmentList.svelte';

    export let task: TodoItem;
    
    // Clone task to avoid immediate mutation
    let editedTask = { ...task };
    
    const dispatch = createEventDispatcher();

    function save() {
        dispatch('save', editedTask);
        dispatch('close');
    }
    
    function close() {
        dispatch('close');
    }
    
    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Escape') close();
    }
    
    function addAttachment(event: CustomEvent<string>) {
        editedTask.attachments = [...(editedTask.attachments || []), event.detail];
    }
    
    function removeAttachment(event: CustomEvent<number>) {
        const index = event.detail;
        const newAtt = [...(editedTask.attachments || [])];
        newAtt.splice(index, 1);
        editedTask.attachments = newAtt;
    }
</script>

<div class="modal-backdrop" on:click={close} transition:fade={{duration: 150}}>
    <div 
        class="modal" 
        on:click|stopPropagation 
        on:keydown={handleKeydown}
        transition:fly={{y: 20, duration: 200}}
        role="dialog"
    >
        <div class="modal-header">
            <input 
                type="text" 
                class="title-input" 
                bind:value={editedTask.title} 
                on:keydown={(e) => e.key === 'Enter' && save()}
            />
            <button class="close-btn" on:click={close}>×</button>
        </div>
        
        <div class="modal-body">
            <textarea 
                class="notes-input" 
                placeholder="Description" 
                bind:value={editedTask.notes}
            ></textarea>
            
            <div class="controls">
                <div class="control-group">
                    <label>Priority</label>
                    <select bind:value={editedTask.priority}>
                        <option value={4}>P4 (Grey)</option>
                        <option value={3}>P3 (Blue)</option>
                        <option value={2}>P2 (Orange)</option>
                        <option value={1}>P1 (Red)</option>
                    </select>
                </div>
                
                <div class="control-group">
                    <label>Due Date</label>
                    <input 
                        type="date" 
                        value={editedTask.dueDate ? new Date(editedTask.dueDate).toISOString().split('T')[0] : ''} 
                        on:change={(e) => editedTask.dueDate = e.currentTarget.value ? new Date(e.currentTarget.value) : undefined}
                    />
                </div>
            </div>
            
            <AttachmentList 
                attachments={editedTask.attachments || []} 
                on:add={addAttachment}
                on:remove={removeAttachment}
            />
        </div>
        
        <div class="modal-footer">
            <button class="btn secondary" on:click={close}>Cancel</button>
            <button class="btn primary" on:click={save}>Save</button>
        </div>
    </div>
</div>

<style>
    .modal-backdrop {
        position: fixed;
        top: 0;
        left: 0;
        width: 100vw;
        height: 100vh;
        background: rgba(0,0,0,0.5);
        z-index: 100;
        display: flex;
        align-items: center;
        justify-content: center;
    }
    
    .modal {
        background: var(--color-bg-base);
        width: 100%;
        max-width: 600px;
        max-height: 90vh;
        border-radius: 8px;
        box-shadow: 0 4px 12px rgba(0,0,0,0.15);
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }
    
    .modal-header {
        padding: var(--spacing-md);
        display: flex;
        align-items: flex-start;
        gap: var(--spacing-md);
        border-bottom: 1px solid var(--color-border);
    }
    
    .title-input {
        flex: 1;
        font-size: 18px;
        font-weight: 600;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
    }
    
    .title-input:focus {
        outline: none;
    }
    
    .close-btn {
        background: none;
        border: none;
        font-size: 24px;
        line-height: 1;
        cursor: pointer;
        padding: 0;
        color: var(--color-text-secondary);
    }
    
    .modal-body {
        padding: var(--spacing-md);
        flex: 1;
        overflow-y: auto;
    }
    
    .notes-input {
        width: 100%;
        min-height: 100px;
        border: 1px solid transparent;
        border-radius: 4px;
        padding: var(--spacing-sm);
        resize: vertical;
        font-family: inherit;
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        margin-bottom: var(--spacing-md);
    }
    
    .notes-input:focus {
        border-color: var(--color-border);
        background: var(--color-bg-base);
        outline: none;
    }
    
    .controls {
        display: flex;
        gap: var(--spacing-lg);
        margin-bottom: var(--spacing-md);
    }
    
    .control-group {
        display: flex;
        flex-direction: column;
        gap: 4px;
    }
    
    label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
    }
    
    select, input[type="date"] {
        padding: 6px;
        border-radius: 4px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
    }
    
    .modal-footer {
        padding: var(--spacing-md);
        border-top: 1px solid var(--color-border);
        display: flex;
        justify-content: flex-end;
        gap: var(--spacing-sm);
    }
    
    .btn {
        padding: 8px 16px;
        border-radius: 4px;
        font-weight: 600;
        border: none;
    }
    
    .btn.secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }
    
    .btn.primary {
        background: var(--color-primary);
        color: white;
    }
    
    .btn.primary:hover {
        background: var(--color-primary-hover);
    }
    .tabs {
        display: flex;
        gap: 16px;
        margin-bottom: 12px;
        border-bottom: 1px solid var(--color-divider);
    }
    
    .tabs button {
        background: none;
        border: none;
        border-bottom: 2px solid transparent;
        padding: 8px 0;
        cursor: pointer;
        color: var(--color-text-secondary);
        font-weight: 500;
    }
    
    .tabs button.active {
        color: var(--color-priority-1); /* Use primary color */
        border-bottom-color: var(--color-priority-1);
    }
    
    .comments-section, .history-section {
        max-height: 200px;
        overflow-y: auto;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }
    
    .comment, .log-entry {
        background: var(--color-bg-sidebar);
        padding: 8px;
        border-radius: 4px;
        font-size: 13px;
    }
    
    .comment-header, .log-entry {
        display: flex;
        justify-content: space-between;
        color: var(--color-text-secondary);
        font-size: 11px;
        margin-bottom: 4px;
    }
    
    .comment-input input {
        width: 100%;
        padding: 8px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
    }
</style>
