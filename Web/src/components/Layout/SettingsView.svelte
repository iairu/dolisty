<script lang="ts">
    import { onMount } from 'svelte';
    import { fly, fade } from 'svelte/transition';
    import ThemeSwitcher from './ThemeSwitcher.svelte';
    import { DataService } from '../../services/DataService';

    let { onclose } = $props<{ onclose: () => void }>();
    let isCompact = $state(false);
    let isSoundEnabled = $state(true);
    let showCompleted = $state(false);
    let colorTheme = $state('light');

    onMount(() => {
        isCompact = localStorage.getItem('compactMode') === 'true';
        isSoundEnabled = localStorage.getItem('soundEnabled') !== 'false';
        showCompleted = localStorage.getItem('showCompleted') === 'true';
        colorTheme = localStorage.getItem('colorTheme') || 'light';
        applyCompact(isCompact);
        applyTheme(colorTheme);
    });

    function applyTheme(theme: string) {
        document.documentElement.setAttribute('data-theme', theme);
        localStorage.setItem('colorTheme', theme);
    }

    function handleThemeChange(e: Event) {
        const val = (e.target as HTMLSelectElement).value;
        colorTheme = val;
        applyTheme(val);
    }

    function handleToggleCompact() {
        isCompact = !isCompact;
        localStorage.setItem('compactMode', String(isCompact));
        applyCompact(isCompact);
    }
    
    function handleToggleSound() {
        isSoundEnabled = !isSoundEnabled;
        localStorage.setItem('soundEnabled', String(isSoundEnabled));
    }
    
    function handleToggleCompleted() {
        showCompleted = !showCompleted;
        localStorage.setItem('showCompleted', String(showCompleted));
        window.dispatchEvent(new CustomEvent('settingChanged')); // App.svelte would listen to this if needed
    }

    function applyCompact(compact: boolean) {
        if (compact) document.documentElement.setAttribute('data-compact', 'true');
        else document.documentElement.removeAttribute('data-compact');
    }

    function close() {
        onclose();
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

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="modal-backdrop" onclick={close} transition:fade={{duration: 150}}>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div 
        class="modal" 
        onclick={(e) => e.stopPropagation()}
        transition:fly={{y: 20, duration: 200}}
        role="dialog"
        tabindex="-1"
    >
        <div class="modal-header">
            <h2>Settings</h2>
            <button class="close-btn" onclick={close}>×</button>
        </div>
        
        <div class="modal-body">
            <section>
                <h3>Appearance</h3>
                <div class="setting-row">
                    <span>Color Theme</span>
                    <select class="theme-select" value={colorTheme} onchange={handleThemeChange}>
                        <option value="light">Default Light</option>
                        <option value="dark">Dark</option>
                        <option value="nord">Nord</option>
                        <option value="dracula">Dracula</option>
                        <option value="solarized">Solarized</option>
                        <option value="ocean">Ocean</option>
                        <option value="sepia">Sepia</option>
                    </select>
                </div>
                <div class="setting-row">
                    <span>Compact Mode</span>
                    <button class="toggle-btn" class:active={isCompact} onclick={handleToggleCompact} aria-label="Toggle compact mode">
                        <div class="knob"></div>
                    </button>
                </div>
            </section>
            
            <div class="divider"></div>

            <section>
                <h3>Preferences</h3>
                <div class="setting-row">
                    <span>Task Completion Sound</span>
                    <button class="toggle-btn" class:active={isSoundEnabled} onclick={handleToggleSound} aria-label="Toggle task completion sound">
                        <div class="knob"></div>
                    </button>
                </div>
                <div class="setting-row">
                    <span>Show Completed Tasks</span>
                    <button class="toggle-btn" class:active={showCompleted} onclick={handleToggleCompleted} aria-label="Toggle show completed tasks">
                        <div class="knob"></div>
                    </button>
                </div>
            </section>
            
            <div class="divider"></div>

            <section>
                <h3>Data Management</h3>
                <div class="actions">
                    <button class="btn" onclick={handleExportJSON}>Export JSON</button>
                    <button class="btn" onclick={handleExportCSV}>Export CSV (Excel)</button>
                    
                    <div class="file-input-wrapper">
                        <button class="btn">Import JSON</button>
                        <input type="file" accept=".json" onchange={handleImport} />
                    </div>
                </div>
                <div class="actions" style="margin-top: 8px;">
                     <button class="btn" onclick={() => window.print()}>Print / Save as PDF</button>
                </div>
            </section>
            
            <div class="divider"></div>
            
            <section>
                <h3 class="danger">Danger Zone</h3>
                <button class="btn danger" onclick={handleReset}>Reset All Data</button>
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
    
    .theme-select {
        padding: 4px 8px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
    }
    .theme-select:hover { border-color: var(--color-primary); }
    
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

</style>
