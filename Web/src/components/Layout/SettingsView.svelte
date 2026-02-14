<script lang="ts">
    import { onMount } from 'svelte';
    import { createEventDispatcher } from 'svelte';
    import { fly, fade } from 'svelte/transition';
    import ThemeSwitcher from './ThemeSwitcher.svelte';
    import { DataService } from '../../services/DataService';

    const dispatch = createEventDispatcher();
    let isCompact = false;

    onMount(() => {
        isCompact = localStorage.getItem('compactMode') === 'true';
        applyCompact(isCompact);
    });

    function toggleCompact() {
        localStorage.setItem('compactMode', String(isCompact));
        applyCompact(isCompact);
    }

    function applyCompact(compact: boolean) {
        if (compact) document.documentElement.setAttribute('data-compact', 'true');
        else document.documentElement.removeAttribute('data-compact');
    }

    function close() {
        dispatch('close');
    }

    async function handleExportJSON() {
        await DataService.exportJSON();
    }

    async function handleExportCSV() {
        await DataService.exportCSV();
    }
    
    async function handleImport(e: Event) {
        const input = e.target as HTMLInputElement;
        if (input.files && input.files.length > 0) {
            const success = await DataService.importJSON(input.files[0]);
            if (success) {
                alert("Data imported successfully! Reloading...");
                window.location.reload();
            } else {
                alert("Failed to import data.");
            }
        }
    }

    function handleReset() {
        if (confirm("Are you sure you want to delete all data? This cannot be undone.")) {
            DataService.clearAllData();
        }
    }
</script>

<div class="modal-backdrop" on:click={close} transition:fade={{duration: 150}}>
    <div 
        class="modal" 
        on:click|stopPropagation 
        transition:fly={{y: 20, duration: 200}}
        role="dialog"
    >
        <div class="modal-header">
            <h2>Settings</h2>
            <button class="close-btn" on:click={close}>×</button>
        </div>
        
        <div class="modal-body">
            <section>
                <h3>Appearance</h3>
                <div class="setting-row">
                    <span>Theme</span>
                    <ThemeSwitcher />
                </div>
                <div class="setting-row" style="margin-top: 12px;">
                    <span>Compact Mode</span>
                    <label class="switch">
                        <input type="checkbox" bind:checked={isCompact} on:change={toggleCompact}>
                        <span class="slider round"></span>
                    </label>
                </div>
            </section>
            
            <div class="divider"></div>

            <section>
                <h3>Data Management</h3>
                <div class="actions">
                    <button class="btn" on:click={handleExportJSON}>Export JSON</button>
                    <button class="btn" on:click={handleExportCSV}>Export CSV (Excel)</button>
                    
                    <div class="file-input-wrapper">
                        <button class="btn">Import JSON</button>
                        <input type="file" accept=".json" on:change={handleImport} />
                    </div>
                </div>
                <div class="actions" style="margin-top: 8px;">
                     <button class="btn" on:click={() => window.print()}>Print / Save as PDF</button>
                </div>
            </section>
            
            <div class="divider"></div>
            
            <section>
                <h3 class="danger">Danger Zone</h3>
                <button class="btn danger" on:click={handleReset}>Reset All Data</button>
            </section>
        </div>
        
        <div class="modal-footer">
            <small>Todoist Clone v1.0</small>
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
        max-width: 500px;
        border-radius: 8px;
        box-shadow: 0 4px 12px rgba(0,0,0,0.15);
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }
    
    .modal-header {
        padding: var(--spacing-md);
        display: flex;
        justify-content: space-between;
        align-items: center;
        border-bottom: 1px solid var(--color-border);
    }
    
    h2 { margin: 0; font-size: 18px; }
    h3 { margin: 0 0 var(--spacing-sm) 0; font-size: 14px; color: var(--color-text-secondary); text-transform: uppercase; }
    h3.danger { color: var(--color-priority-1); }
    
    .close-btn {
        background: none;
        border: none;
        font-size: 24px;
        cursor: pointer;
        padding: 0;
        color: var(--color-text-secondary);
    }
    
    .modal-body {
        padding: var(--spacing-lg);
    }
    
    section { margin-bottom: var(--spacing-lg); }
    
    .setting-row {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }
    
    .divider {
        height: 1px;
        background: var(--color-divider);
        margin: var(--spacing-lg) 0;
    }
    
    .actions {
        display: flex;
        gap: var(--spacing-sm);
        flex-wrap: wrap;
    }
    
    .btn {
        padding: 8px 16px;
        border-radius: 4px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        cursor: pointer;
        font-size: 14px;
    }
    
    .btn:hover {
        background: var(--color-bg-hover);
    }
    
    .btn.danger {
        border-color: var(--color-priority-1);
        color: var(--color-priority-1);
        background: white;
    }
    
    .btn.danger:hover {
        background: #fff5f5;
    }
    
    .file-input-wrapper {
        position: relative;
        overflow: hidden;
        display: inline-block;
    }
    
    .file-input-wrapper input[type=file] {
        position: absolute;
        left: 0;
        top: 0;
        opacity: 0;
        min-width: 100%;
        min-height: 100%;
        cursor: pointer;
    }
    
    .modal-footer {
        padding: var(--spacing-md);
        background: var(--color-bg-sidebar);
        text-align: center;
        color: var(--color-text-secondary);
        font-size: 12px;
    }

    /* Toggle Switch */
    .switch {
        position: relative;
        display: inline-block;
        width: 40px;
        height: 24px;
    }
    .switch input { opacity: 0; width: 0; height: 0; }
    .slider {
        position: absolute;
        cursor: pointer;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background-color: #ccc;
        transition: .4s;
    }
    .slider:before {
        position: absolute;
        content: "";
        height: 16px;
        width: 16px;
        left: 4px;
        bottom: 4px;
        background-color: white;
        transition: .4s;
    }
    input:checked + .slider { background-color: var(--color-priority-1); }
    input:checked + .slider:before { transform: translateX(16px); }
    .slider.round { border-radius: 24px; }
    .slider.round:before { border-radius: 50%; }
</style>
