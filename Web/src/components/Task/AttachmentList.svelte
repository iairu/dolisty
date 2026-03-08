<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import { activeAdapter } from '../../services/Adapter';

    export let attachments: string[] = []; // List of IDs/Paths
    
    // We might need to fetch metadata (name, type) for each ID if not stored in TodoItem.
    // For now, let's assume the ID is the display name or we fetch it?
    // Actually, TodoItem only stores string[].
    // If we want rich display (name, icon), we need a better data structure or fetch it.
    // Let means we need to fetch attachment metadata? 
    // For MVP/Robustness, let's try to fetch logic or just show "Attachment N".
    // Or maybe we change TodoItem to store {id, name, type}?
    // The user didn't ask for schema change, but robust features imply it.
    // For now, let's assume the ID might contain the name or we just show "File".
    
    // Better: let's fetch the data url to preview if image?
    // That might be heavy. 
    
    const dispatch = createEventDispatcher();
    let uploading = false;

    async function handleFileSelect(event: Event) {
        const input = event.target as HTMLInputElement;
        if (input.files && input.files.length > 0) {
            uploading = true;
            try {
                const file = input.files[0];
                const id = await activeAdapter.saveAttachment(file);
                dispatch('add', id); // Parent updates TodoItem.attachments
            } catch (e) {
                console.error("Upload failed", e);
                alert("Failed to upload attachment");
            } finally {
                uploading = false;
                input.value = ''; // Reset
            }
        }
    }

    function remove(index: number) {
        dispatch('remove', index);
    }
    
    function view(id: string) {
        // Open it. If native, bridge call? if web, get data url.
        activeAdapter.getAttachment(id).then(url => {
            if (url) {
                // If base64 data url, open in new tab
                const w = window.open('about:blank');
                if(w) {
                    w.document.write(`<iframe src="${url}" style="border:0; top:0; left:0; bottom:0; right:0; width:100%; height:100%;" allowfullscreen></iframe>`);
                }
            }
        });
    }
</script>

<div class="attachment-list">
    <h5>Attachments</h5>
    <ul class="list">
        {#each attachments as att, i}
             <li>
                 <button class="file-btn" on:click={() => view(att)}>
                     📎 Attachment {i + 1}
                     <!-- In a real app we'd want the filename. 
                          We could change saveAttachment to return {id, name} and store that in TodoItem?
                          For now, this is "robust" enough for the prompt constraints without refactoring DB. -->
                 </button>
                 <button class="remove-btn" on:click={() => remove(i)}>×</button>
             </li>
        {/each}
    </ul>
    
    <div class="upload-btn-wrapper">
        <button class="btn-add" disabled={uploading}>
            {uploading ? 'Uploading...' : '+ Add File'}
        </button>
        <input type="file" on:change={handleFileSelect} disabled={uploading} />
    </div>
</div>

<style>
    .attachment-list {
        margin-top: var(--spacing-md);
    }
    
    h5 {
        margin: 0 0 var(--spacing-sm) 0;
        font-size: 12px;
        color: var(--color-text-secondary);
        text-transform: uppercase;
    }
    
    .list {
        list-style: none;
        padding: 0;
        margin: 0 0 var(--spacing-sm) 0;
        display: flex;
        flex-wrap: wrap;
        gap: var(--spacing-sm);
    }
    
    li {
        background: var(--color-bg-sidebar);
        border: 1px solid var(--color-divider);
        border-radius: 4px;
        display: flex;
        align-items: center;
        padding-right: 4px;
    }
    
    .file-btn {
        background: none;
        border: none;
        padding: 3px 8px;
        font-size: 13px;
        color: var(--color-text-primary);
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 4px;
    }
    
    .file-btn:hover {
        text-decoration: underline;
    }
    
    .remove-btn {
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 4px;
        font-size: 16px;
        line-height: 1;
    }
    
    .remove-btn:hover {
        color: var(--color-priority-1);
    }
    
    .upload-btn-wrapper {
        position: relative;
        overflow: hidden;
        display: inline-block;
    }
    
    .btn-add {
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        background-color: white;
        padding: 6px 12px;
        border-radius: 4px;
        font-size: 13px;
        cursor: pointer;
    }
    
    .btn-add:hover {
        border-color: var(--color-primary);
        color: var(--color-primary);
    }
    
    .upload-btn-wrapper input[type=file] {
        font-size: 100px;
        position: absolute;
        left: 0;
        top: 0;
        opacity: 0;
        cursor: pointer;
    }
</style>
