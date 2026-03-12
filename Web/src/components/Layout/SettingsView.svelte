<script lang="ts">
    import { onMount } from 'svelte';
    import { DataService } from '../../services/DataService';
    import { CloudStorage } from '../../services/CloudStorage';

    import ConfirmationModal from '../Modals/ConfirmationModal.svelte';

    let { onclose } = $props<{ onclose: () => void }>();

    // ── State ──────────────────────────────────────────────────────────────────
    let isCompact      = $state(false);
    let isSoundEnabled = $state(true);
    let showCompleted  = $state(false);
    let colorTheme     = $state<string>('system');
    let lastLightTheme = $state<string>('light');
    let lastDarkTheme  = $state<string>('dark');
    let defaultView    = $state<'list' | 'board' | 'calendar'>('list');
    let defaultSort    = $state<'kanban' | 'date' | 'priority' | 'name'>('kanban');
    let defaultGroupBy = $state<'none' | 'date' | 'priority' | 'project' | 'section'>('date');
    let firstDayOfWeek = $state<'sunday' | 'monday'>('monday');
    let sidebarAutoCollapse = $state(true);
    let animationsEnabled   = $state(true);
    let sparklesEnabled     = $state(true);
    let gameModeEnabled     = $state(false);
    let keyboardHintsEnabled = $state(true);
    let fontSize       = $state<'small' | 'medium' | 'large'>('medium');
    let confirmDelete  = $state(true);
    let notificationMode = $state<'disabled' | 'timeout' | 'manual'>('timeout');

    // Auto-export settings
    let autoExportEnabled = $state(false);
    let autoExportPeriodicEnabled = $state(false);
    let autoExportInterval = $state<number>(30);
    let autoExportPath = $state('');
    let includeAttachmentsInExport = $state(false);

    // Small screen detection (for compact mode and keyboard hints)
    let isSmallScreen = $state(false);

    onMount(async () => {
        // Detect small screen
        isSmallScreen = window.innerWidth <= 768;
        window.addEventListener('resize', () => {
            isSmallScreen = window.innerWidth <= 768;
        });

        // Default to true if not explicitly disabled
        isCompact           = localStorage.getItem('compactMode') !== 'false';
        isSoundEnabled      = localStorage.getItem('soundEnabled') !== 'false';
        showCompleted       = localStorage.getItem('showCompleted') === 'true';
        // Use CloudStorage for theme to stay in sync with App.svelte
        await CloudStorage.syncKey('theme');
        await CloudStorage.syncKey('lastLightTheme');
        await CloudStorage.syncKey('lastDarkTheme');
        colorTheme          = CloudStorage.getItem('theme') || 'system';
        lastLightTheme      = CloudStorage.getItem('lastLightTheme') || 'light';
        lastDarkTheme       = CloudStorage.getItem('lastDarkTheme') || 'dark';
        defaultView         = (localStorage.getItem('defaultView') as any) || 'list';
        defaultSort         = (localStorage.getItem('defaultSort') as any) || 'kanban';
        defaultGroupBy      = (localStorage.getItem('defaultGroupBy') as any) || 'date';
        firstDayOfWeek      = (localStorage.getItem('firstDayOfWeek') as any) || 'monday';
        sidebarAutoCollapse = localStorage.getItem('sidebarAutoCollapse') !== 'false';
        animationsEnabled   = localStorage.getItem('animationsEnabled') !== 'false';
        sparklesEnabled     = localStorage.getItem('sparklesEnabled') !== 'false';
        gameModeEnabled     = localStorage.getItem('gameModeEnabled') === 'true';
        keyboardHintsEnabled = localStorage.getItem('keyboardHintsEnabled') !== 'false';
        fontSize            = (localStorage.getItem('fontSize') as any) || 'medium';
        confirmDelete       = localStorage.getItem('confirmDelete') !== 'false';
        notificationMode    = (localStorage.getItem('notificationMode') as any) || 'timeout';

        // Load auto-export settings
        const autoExportSettings = localStorage.getItem('autoExportSettings');
        if (autoExportSettings) {
            const parsed = JSON.parse(autoExportSettings);
            autoExportEnabled = parsed.enabled ?? false;
            autoExportPeriodicEnabled = parsed.periodicEnabled ?? false;
            autoExportInterval = parsed.intervalMinutes ?? 30;
            autoExportPath = parsed.exportPath ?? '';
        }

        includeAttachmentsInExport = localStorage.getItem('includeAttachmentsInExport') === 'true';

        applyCompact(isCompact);
        applyTheme(colorTheme);
        applyFontSize(fontSize);
        applyAnimations(animationsEnabled);
        applyKeyboardHints(keyboardHintsEnabled);

        // Focus the dialog for keyboard nav
        document.getElementById('settings-dialog')?.focus();
    });

    // ── Apply helpers ────────────────────────────────────────────────────────
    async function applyTheme(theme: string) {
        const root = document.documentElement;
        if (theme === 'system') {
            root.removeAttribute('data-theme');
        } else {
            root.setAttribute('data-theme', theme);
        }
        // Use CloudStorage for consistency with App.svelte
        await CloudStorage.setItem('theme', theme);

        // Emit theme change event for notification window
        const { emit } = await import('@tauri-apps/api/event');
        await emit('theme://change', { theme });
    }

    function applyCompact(compact: boolean) {
        if (compact) document.documentElement.setAttribute('data-compact', 'true');
        else document.documentElement.removeAttribute('data-compact');
    }

    function applyFontSize(size: string) {
        document.documentElement.setAttribute('data-font-size', size);
        localStorage.setItem('fontSize', size);
    }

    function applyAnimations(enabled: boolean) {
        if (enabled) document.documentElement.removeAttribute('data-no-animations');
        else document.documentElement.setAttribute('data-no-animations', 'true');
        localStorage.setItem('animationsEnabled', String(enabled));
    }

    function applySparkles(enabled: boolean) {
        localStorage.setItem('sparklesEnabled', String(enabled));
    }

    function applyGameMode(enabled: boolean) {
        localStorage.setItem('gameModeEnabled', String(enabled));
    }

    function applyKeyboardHints(enabled: boolean) {
        if (enabled) document.documentElement.removeAttribute('data-no-hints');
        else document.documentElement.setAttribute('data-no-hints', 'true');
        localStorage.setItem('keyboardHintsEnabled', String(enabled));
    }

    function applyNotificationMode(mode: string) {
        localStorage.setItem('notificationMode', mode);
    }

    // ── Handlers ──────────────────────────────────────────────────────────────
    function handleNotificationModeChange(e: Event) {
        notificationMode = (e.target as HTMLSelectElement).value as 'disabled' | 'timeout' | 'manual';
        applyNotificationMode(notificationMode);
        window.dispatchEvent(new CustomEvent('settingChanged', { detail: { key: 'notificationMode', value: notificationMode } }));
    }
    function handleThemeChange(e: Event) {
        colorTheme = (e.target as HTMLSelectElement).value;
        applyTheme(colorTheme);
    }

    async function handleLightThemeChange(e: Event) {
        lastLightTheme = (e.target as HTMLSelectElement).value;
        await CloudStorage.setItem('lastLightTheme', lastLightTheme);
        // If currently on a light theme, apply the change immediately
        const currentTheme = CloudStorage.getItem('theme') || 'system';
        const lightThemes = ['system', 'light', 'classic2012', 'retroXP', 'retro98', 'solarized', 'sepia'];
        if (lightThemes.includes(currentTheme)) {
            applyTheme(lastLightTheme);
            colorTheme = lastLightTheme;
        }
    }

    async function handleDarkThemeChange(e: Event) {
        lastDarkTheme = (e.target as HTMLSelectElement).value;
        await CloudStorage.setItem('lastDarkTheme', lastDarkTheme);
        // If currently on a dark theme, apply the change immediately
        const currentTheme = CloudStorage.getItem('theme') || 'system';
        const darkThemes = ['dark', 'nord', 'dracula', 'ocean'];
        if (darkThemes.includes(currentTheme)) {
            applyTheme(lastDarkTheme);
            colorTheme = lastDarkTheme;
        }
    }

    function handleDefaultViewChange(e: Event) {
        defaultView = (e.target as HTMLSelectElement).value as any;
        localStorage.setItem('defaultView', defaultView);
        window.dispatchEvent(new CustomEvent('settingChanged', { detail: { key: 'defaultView', value: defaultView } }));
    }

    function handleDefaultSortChange(e: Event) {
        defaultSort = (e.target as HTMLSelectElement).value as any;
        localStorage.setItem('defaultSort', defaultSort);
        window.dispatchEvent(new CustomEvent('settingChanged', { detail: { key: 'defaultSort', value: defaultSort } }));
    }

    function handleDefaultGroupByChange(e: Event) {
        defaultGroupBy = (e.target as HTMLSelectElement).value as any;
        localStorage.setItem('defaultGroupBy', defaultGroupBy);
        window.dispatchEvent(new CustomEvent('settingChanged', { detail: { key: 'defaultGroupBy', value: defaultGroupBy } }));
    }

    function handleFirstDayChange(e: Event) {
        firstDayOfWeek = (e.target as HTMLSelectElement).value as any;
        localStorage.setItem('firstDayOfWeek', firstDayOfWeek);
    }

    function handleFontSizeChange(e: Event) {
        fontSize = (e.target as HTMLSelectElement).value as any;
        applyFontSize(fontSize);
    }

    function toggle(key: string, current: boolean, setter: (v: boolean) => void, cb?: (v: boolean) => void) {
        const next = !current;
        setter(next);
        localStorage.setItem(key, String(next));
        cb?.(next);
        if (key === 'showCompleted') {
            window.dispatchEvent(new CustomEvent('settingChanged', { detail: { key: 'showCompleted', value: next } }));
        }
        // Dispatch custom event for game mode changes to trigger karma view refresh
        if (key === 'gameModeEnabled') {
            window.dispatchEvent(new CustomEvent('gameModeChanged', { detail: { enabled: next } }));
        }
    }

    function close() { onclose(); }

    async function handleExportJSON() {
        console.log('[SettingsView] handleExportJSON called');
        try {
            await DataService.exportJSON();
            console.log('[SettingsView] exportJSON succeeded');
        } catch (e) {
            console.error('[SettingsView] exportJSON failed:', e);
            alert('Export failed: ' + (e instanceof Error ? e.message : String(e)));
        }
    }

    async function handleExportCSV() {
        console.log('[SettingsView] handleExportCSV called');
        try {
            await DataService.exportCSV();
            console.log('[SettingsView] exportCSV succeeded');
        } catch (e) {
            console.error('[SettingsView] exportCSV failed:', e);
            alert('Export failed: ' + (e instanceof Error ? e.message : String(e)));
        }
    }

    let confirmData = $state<{ title: string, message: string, onConfirm: () => void, type?: 'danger' | 'info', confirmLabel?: string, cancelLabel?: string } | null>(null);

    async function handleImport(e: Event) {
        const input = e.target as HTMLInputElement;
        if (input.files && input.files.length > 0) {
            try {
                const success = await DataService.importJSON(input.files[0]);
                if (success) {
                    confirmData = {
                        title: 'Success',
                        message: 'Data imported successfully! Reloading...',
                        type: 'info',
                        confirmLabel: 'OK',
                        onConfirm: () => window.location.reload()
                    };
                } else {
                    confirmData = {
                        title: 'Error',
                        message: 'Failed to import data. Make sure it is a valid JSON export.',
                        type: 'danger',
                        confirmLabel: 'OK',
                        onConfirm: () => confirmData = null
                    };
                }
            } catch (err) {
                confirmData = {
                    title: 'Error',
                    message: 'Import error: ' + (err instanceof Error ? err.message : String(err)),
                    type: 'danger',
                    confirmLabel: 'OK',
                    onConfirm: () => confirmData = null
                };
            }
            input.value = ''; // Reset file input
        }
    }

    function handleReset() {
        confirmData = {
            title: 'Delete All Data',
            message: 'Are you sure you want to delete ALL data? This cannot be undone.',
            type: 'danger',
            confirmLabel: 'Delete All Data',
            onConfirm: () => {
                DataService.clearAllData();
                confirmData = null;
            }
        };
    }

    // ── Auto Export handlers ────────────────────────────────────────────────────
    async function toggleAutoExport() {
        autoExportEnabled = !autoExportEnabled;
        await saveAutoExportSettings();

        // Notify app to update auto-export service
        window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
    }

    async function toggleAutoExportPeriodic() {
        autoExportPeriodicEnabled = !autoExportPeriodicEnabled;
        await saveAutoExportSettings();

        window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
    }

    async function handleExportIntervalChange(e: Event) {
        autoExportInterval = parseInt((e.target as HTMLSelectElement).value);
        await saveAutoExportSettings();

        window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
    }

    async function selectExportPath() {
        try {
            // Try Tauri dialog API first
            const { invoke } = await import('@tauri-apps/api/core');
            const { open } = await import('@tauri-apps/plugin-dialog');

            try {
                // Open directory picker using Tauri plugin-dialog
                const selected = await open({
                    title: 'Select Export Folder',
                    directory: true,
                    multiple: false
                });

                if (selected) {
                    // Handle array or single result
                    autoExportPath = Array.isArray(selected) ? selected[0].path : selected.path;
                    await saveAutoExportSettings();
                    window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
                }
            } catch (e) {
                console.error('Tauri dialog failed:', e);
                // Fallback to prompt
                const path = prompt('Enter export folder path:', autoExportPath);
                if (path) {
                    autoExportPath = path;
                    await saveAutoExportSettings();
                    window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
                }
            }
        } catch (e) {
            // Tauri not available, use prompt
            console.log('Tauri not available, using prompt fallback');
            const path = prompt('Enter export folder path:', autoExportPath);
            if (path) {
                autoExportPath = path;
                await saveAutoExportSettings();
                window.dispatchEvent(new CustomEvent('autoExportSettingsChanged'));
            }
        }
    }

    async function testAutoExport() {
        if (!autoExportPath) {
            alert('Please select an export location first.');
            return;
        }

        try {
            const { AutoExportService } = await import('../../services/AutoExportService');
            const success = await AutoExportService.triggerExport();
            if (success) {
                alert('Test export completed successfully!');
            } else {
                alert('Test export failed. Check console for details.');
            }
        } catch (e) {
            console.error('Test export failed:', e);
            alert('Test export failed: ' + (e instanceof Error ? e.message : String(e)));
        }
    }

    async function saveAutoExportSettings() {
        const settings = {
            enabled: autoExportEnabled,
            periodicEnabled: autoExportPeriodicEnabled,
            intervalMinutes: autoExportInterval,
            exportPath: autoExportPath
        };
        localStorage.setItem('autoExportSettings', JSON.stringify(settings));
    }

    // ── Keyboard handler ────────────────────────────────────────────────────
    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Escape') close();
    }

    // ── Click handler for backdrop ─────────────────────────────────────────
    function handleBackdropClick(e: MouseEvent) {
        // Only close if clicking the backdrop itself, not the modal content
        if (e.target === e.currentTarget) {
            close();
        }
    }
</script>

{#if confirmData}
    <ConfirmationModal
        title={confirmData.title}
        message={confirmData.message}
        type={confirmData.type}
        confirmLabel={confirmData.confirmLabel}
        cancelLabel={confirmData.confirmLabel === 'OK' ? 'Close' : 'Cancel'}
        onconfirm={confirmData.onConfirm}
        oncancel={() => confirmData = null}
    />
{/if}

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="modal-backdrop settings-backdrop" onclick={handleBackdropClick} ontouchend={handleBackdropClick} onkeydown={handleKeydown}>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
        id="settings-dialog"
        class="modal settings-modal"
        onclick={(e) => e.stopPropagation()}
        ontouchend={(e) => e.stopPropagation()}
        role="dialog"
        aria-label="Settings"
        tabindex="0"
    >
        <div class="modal-header">
            <h2>⚙️ Settings</h2>
            <button class="close-btn" onclick={close} title="Close (Esc)" aria-label="Close settings">
                × <kbd class="hint">Esc</kbd>
            </button>
        </div>

        <div class="modal-body">

            <!-- ── APPEARANCE ─────────────────────────────────────────────── -->
            <section>
                <h3>Appearance</h3>

                <div class="setting-row">
                    <label for="theme-select">Current Theme</label>
                    <select id="theme-select" class="select" value={colorTheme} onchange={handleThemeChange}>
                        <option value="system">System</option>
                        <option value="light">Default Light</option>
                        <option value="dark">Default Dark</option>
                        <option value="nord">Nord</option>
                        <option value="dracula">Dracula</option>
                        <option value="solarized">Solarized</option>
                        <option value="ocean">Ocean</option>
                        <option value="sepia">Sepia</option>
                        <option value="pastel">Pastel Dreams</option>
                        <option value="matrix">Matrix</option>
                        <option value="cyberpunk">Cyberpunk 2077</option>
                        <option value="midnight">Midnight Purple</option>
                        <option value="forest">Forest Mist</option>
                        <option value="sunset">Sunset Glow</option>
                        <option value="arctic">Arctic Ice</option>
                        <option value="sakura">Cherry Blossom</option>
                        <option value="space">Deep Space</option>
                        <option value="classic2012">Classic 2012</option>
                        <option value="retroXP">Retro XP</option>
                        <option value="retro98">Retro 98</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="light-theme-select">Light Theme Toggle</label>
                    <select id="light-theme-select" class="select" value={lastLightTheme} onchange={handleLightThemeChange}>
                        <option value="light">Default Light</option>
                        <option value="classic2012">Classic 2012</option>
                        <option value="retroXP">Retro XP</option>
                        <option value="retro98">Retro 98</option>
                        <option value="solarized">Solarized</option>
                        <option value="sepia">Sepia</option>
                        <option value="pastel">Pastel Dreams</option>
                        <option value="forest">Forest Mist</option>
                        <option value="sunset">Sunset Glow</option>
                        <option value="arctic">Arctic Ice</option>
                        <option value="sakura">Cherry Blossom</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="dark-theme-select">Dark Theme Toggle</label>
                    <select id="dark-theme-select" class="select" value={lastDarkTheme} onchange={handleDarkThemeChange}>
                        <option value="dark">Default Dark</option>
                        <option value="nord">Nord</option>
                        <option value="dracula">Dracula</option>
                        <option value="ocean">Ocean</option>
                        <option value="matrix">Matrix</option>
                        <option value="cyberpunk">Cyberpunk 2077</option>
                        <option value="midnight">Midnight Purple</option>
                        <option value="space">Deep Space</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="font-size-select">Font Size</label>
                    <select id="font-size-select" class="select" value={fontSize} onchange={handleFontSizeChange}>
                        <option value="small">Small</option>
                        <option value="medium">Medium</option>
                        <option value="large">Large</option>
                    </select>
                </div>

                <div class="setting-row">
                    <span>Compact Mode</span>
                    {#if isSmallScreen}
                        <button
                            class="toggle-btn disabled"
                            aria-label="Compact mode is always enabled on small screens"
                            aria-pressed="true"
                            disabled
                        >
                            <div class="knob"></div>
                        </button>
                    {:else}
                        <button
                            class="toggle-btn"
                            class:active={isCompact}
                            onclick={() => toggle('compactMode', isCompact, v => isCompact = v, applyCompact)}
                            aria-label="Toggle compact mode"
                            aria-pressed={isCompact}
                        >
                            <div class="knob"></div>
                        </button>
                    {/if}
                </div>
                {#if isSmallScreen}
                    <p class="setting-description">Compact mode is always enabled on small screens</p>
                {/if}

                <div class="setting-row">
                    <span>Animations</span>
                    <button
                        class="toggle-btn"
                        class:active={animationsEnabled}
                        onclick={() => toggle('animationsEnabled', animationsEnabled, v => animationsEnabled = v, applyAnimations)}
                        aria-label="Toggle animations"
                        aria-pressed={animationsEnabled}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="setting-row">
                    <span>Completion Sparkles</span>
                    <button
                        class="toggle-btn"
                        class:active={sparklesEnabled}
                        onclick={() => toggle('sparklesEnabled', sparklesEnabled, v => sparklesEnabled = v, applySparkles)}
                        aria-label="Toggle completion sparkles"
                        aria-pressed={sparklesEnabled}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="setting-row">
                    <span>🎮 Game Mode</span>
                    <button
                        class="toggle-btn"
                        class:active={gameModeEnabled}
                        onclick={() => toggle('gameModeEnabled', gameModeEnabled, v => gameModeEnabled = v, applyGameMode)}
                        aria-label="Toggle game mode"
                        aria-pressed={gameModeEnabled}
                    >
                        <div class="knob"></div>
                    </button>
                </div>
                <p class="setting-description">Enables karma, achievements, EXP bar, and notifications</p>

                <div class="setting-row">
                    <span>🔔 Notifications</span>
                    <select
                        class="select"
                        value={notificationMode}
                        onchange={handleNotificationModeChange}
                        aria-label="Notification mode"
                    >
                        <option value="disabled">Disabled (may require app restart)</option>
                        <option value="timeout">Enabled (8s timeout) (may require app restart)</option>
                        <option value="manual">Enabled (manual close) (may require app restart)</option>
                    </select>
                </div>

                <div class="setting-row">
                    <span>🔔 Test Notification</span>
                    <button
                        class="btn btn-small"
                        onclick={() => {
                            const sendTest = async () => {
                                // Check if notifications are disabled
                                const currentMode = localStorage.getItem('notificationMode') || 'timeout';
                                if (currentMode === 'disabled') {
                                    alert('Notifications are disabled. Enable them in the Notifications setting above.');
                                    return;
                                }

                                try {
                                    const { invoke } = await import('@tauri-apps/api/core');
                                    const result = await invoke('send_notification', {
                                        payload: {
                                            title: 'Test Notification',
                                            body: 'This is a test notification from 2DoListy!',
                                            mode: currentMode
                                        }
                                    });
                                } catch (e) {
                                    alert('Failed to send notification: ' + e);
                                }
                            };
                            sendTest();
                        }}
                    >
                        Send Test
                    </button>
                </div>

                <div class="setting-row">
                    <span>Keyboard Hints</span>
                    {#if isSmallScreen}
                        <button
                            class="toggle-btn disabled"
                            aria-label="Keyboard shortcuts are not available on small screens"
                            aria-pressed="false"
                            disabled
                        >
                            <div class="knob"></div>
                        </button>
                    {:else}
                        <button
                            class="toggle-btn"
                            class:active={keyboardHintsEnabled}
                            onclick={() => toggle('keyboardHintsEnabled', keyboardHintsEnabled, v => keyboardHintsEnabled = v, applyKeyboardHints)}
                            aria-label="Toggle keyboard hints"
                            aria-pressed={keyboardHintsEnabled}
                        >
                            <div class="knob"></div>
                        </button>
                    {/if}
                </div>
                {#if isSmallScreen}
                    <p class="setting-description">Keyboard shortcuts are not available on small screens</p>
                {/if}
            </section>

            <div class="divider"></div>

            <!-- ── PREFERENCES ────────────────────────────────────────────── -->
            <section>
                <h3>Preferences</h3>

                <div class="setting-row">
                    <label for="default-view-select">Default View</label>
                    <select id="default-view-select" class="select" value={defaultView} onchange={handleDefaultViewChange}>
                        <option value="list">📄 List</option>
                        <option value="board">📊 Board</option>
                        <option value="calendar">📅 Calendar</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="default-sort-select">Default Sort</label>
                    <select id="default-sort-select" class="select" value={defaultSort} onchange={handleDefaultSortChange}>
                        <option value="kanban">Default Order</option>
                        <option value="date">By Date</option>
                        <option value="priority">By Priority</option>
                        <option value="name">By Name</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="default-group-select">Default Group By</label>
                    <select id="default-group-select" class="select" value={defaultGroupBy} onchange={handleDefaultGroupByChange}>
                        <option value="none">None</option>
                        <option value="date">By Date</option>
                        <option value="priority">By Priority</option>
                        <option value="project">By Project</option>
                        <option value="section">By Section</option>
                    </select>
                </div>

                <div class="setting-row">
                    <label for="first-day-select">First Day of Week</label>
                    <select id="first-day-select" class="select" value={firstDayOfWeek} onchange={handleFirstDayChange}>
                        <option value="monday">Monday</option>
                        <option value="sunday">Sunday</option>
                    </select>
                </div>

                <div class="setting-row">
                    <span>Task Completion Sound</span>
                    <button
                        class="toggle-btn"
                        class:active={isSoundEnabled}
                        onclick={() => toggle('soundEnabled', isSoundEnabled, v => isSoundEnabled = v)}
                        aria-label="Toggle task completion sound"
                        aria-pressed={isSoundEnabled}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="setting-row">
                    <span>Show Completed Tasks by Default</span>
                    <button
                        class="toggle-btn"
                        class:active={showCompleted}
                        onclick={() => toggle('showCompleted', showCompleted, v => showCompleted = v)}
                        aria-label="Toggle show completed tasks"
                        aria-pressed={showCompleted}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="setting-row">
                    <span>Sidebar Auto-Collapse on Mobile</span>
                    <button
                        class="toggle-btn"
                        class:active={sidebarAutoCollapse}
                        onclick={() => toggle('sidebarAutoCollapse', sidebarAutoCollapse, v => sidebarAutoCollapse = v)}
                        aria-label="Toggle sidebar auto-collapse"
                        aria-pressed={sidebarAutoCollapse}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="setting-row">
                    <span>Confirm Before Deleting Tasks</span>
                    <button
                        class="toggle-btn"
                        class:active={confirmDelete}
                        onclick={() => toggle('confirmDelete', confirmDelete, v => confirmDelete = v)}
                        aria-label="Toggle delete confirmation"
                        aria-pressed={confirmDelete}
                    >
                        <div class="knob"></div>
                    </button>
                </div>
            </section>

            <div class="divider"></div>

            <!-- ── AUTO EXPORT ────────────────────────────────────────── -->
            <section>
                <h3>Auto Export</h3>
                <p class="setting-description">Automatically backup your data to a local folder</p>

                <div class="setting-row">
                    <span>Enable Auto Export</span>
                    <button
                        class="toggle-btn"
                        class:active={autoExportEnabled}
                        onclick={toggleAutoExport}
                        aria-label="Toggle auto export"
                        aria-pressed={autoExportEnabled}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                {#if autoExportEnabled}
                    <div class="setting-row">
                        <span>Export Location</span>
                        <div class="export-path-row">
                            <input
                                type="text"
                                class="export-path-input"
                                value={autoExportPath}
                                placeholder="Select a folder..."
                                readonly
                            />
                            <button class="btn btn-small" onclick={selectExportPath}>
                                📁 Browse
                            </button>
                        </div>
                    </div>

                    <div class="setting-row">
                        <span>Periodic Export</span>
                        <button
                            class="toggle-btn"
                            class:active={autoExportPeriodicEnabled}
                            onclick={toggleAutoExportPeriodic}
                            aria-label="Toggle periodic export"
                            aria-pressed={autoExportPeriodicEnabled}
                        >
                            <div class="knob"></div>
                        </button>
                    </div>

                    {#if autoExportPeriodicEnabled}
                        <div class="setting-row">
                            <label for="export-interval">Export Interval (minutes)</label>
                            <select
                                id="export-interval"
                                class="select"
                                value={autoExportInterval}
                                onchange={handleExportIntervalChange}
                            >
                                <option value="5">5 minutes</option>
                                <option value="10">10 minutes</option>
                                <option value="15">15 minutes</option>
                                <option value="30">30 minutes</option>
                                <option value="60">1 hour</option>
                                <option value="120">2 hours</option>
                                <option value="240">4 hours</option>
                                <option value="1440">24 hours</option>
                            </select>
                        </div>
                    {/if}

                    <div class="setting-row">
                        <button class="btn btn-secondary" onclick={testAutoExport}>
                            🧪 Test Export Now
                        </button>
                    </div>
                {/if}
            </section>

            <div class="divider"></div>

            <!-- ── DATA MANAGEMENT ────────────────────────────────────────── -->
            <section>
                <h3>Data Management</h3>

                <div class="setting-row">
                    <span>Include Attachments in Export (JSON/Auto)</span>
                    <button
                        class="toggle-btn"
                        class:active={includeAttachmentsInExport}
                        onclick={() => toggle('includeAttachmentsInExport', includeAttachmentsInExport, v => includeAttachmentsInExport = v)}
                        aria-label="Toggle include attachments in export"
                        aria-pressed={includeAttachmentsInExport}
                    >
                        <div class="knob"></div>
                    </button>
                </div>

                <div class="actions" style="margin-top: 1rem;">
                    <button class="btn" onclick={handleExportJSON} title="Export all data as JSON">
                        📥 Export JSON
                    </button>
                    <button class="btn" onclick={handleExportCSV} title="Export tasks as CSV for Excel">
                        📊 Export CSV
                    </button>

                    <div class="file-input-wrapper">
                        <button class="btn" title="Import a JSON backup">📤 Import JSON</button>
                        <input type="file" accept=".json" onchange={handleImport} aria-label="Import JSON file" />
                    </div>
                </div>
                <p class="setting-description" style="margin-top: 0.5rem; color: var(--text-muted); font-size: 0.85rem;">
                    Note: Imported tasks with the same ID will be merged. Use 'Delete ALL Data' below if you want to start fresh.
                </p>
            </section>

            <div class="divider"></div>

            <!-- ── KEYBOARD SHORTCUTS ─────────────────────────────────────── -->
            {#if !isSmallScreen}
                <section>
                    <h3>Keyboard Shortcuts</h3>
                    <div class="shortcuts-grid">
                        <div class="shortcut-item"><kbd>⌘/Ctrl</kbd> <kbd>R</kbd><span>Reload App</span></div>
                        <div class="shortcut-item"><kbd>⌘</kbd> <kbd>Q</kbd><span>Quit App</span></div>
                        <div class="shortcut-item"><kbd>⌘/Ctrl</kbd> <kbd>Z</kbd><span>Undo</span></div>
                        <div class="shortcut-item"><kbd>⌘/Ctrl</kbd> <kbd>⇧ Shift</kbd> <kbd>Z</kbd><span>Undo (alternative)</span></div>
                        <div class="shortcut-item"><kbd>⌘/Ctrl</kbd> <kbd>Y</kbd><span>Redo</span></div>
                        <div class="shortcut-item"><kbd>⌘/Ctrl</kbd> <kbd>⇧ Shift</kbd> <kbd>Y</kbd><span>Redo (alternative)</span></div>
                        <div class="shortcut-item"><kbd>Tab</kbd><span>Focus Task Input</span></div>
                        <div class="shortcut-item"><kbd>Q</kbd><span>Quick Add Task</span></div>
                        <div class="shortcut-item"><kbd>?</kbd><span>Show Shortcut Cheatsheet</span></div>
                        <div class="shortcut-item"><kbd>,</kbd><span>Open Settings</span></div>
                        <div class="shortcut-item"><kbd>M</kbd><span>Toggle Sidebar</span></div>
                        <div class="shortcut-item"><kbd>/</kbd><span>Focus Search</span></div>
                        <div class="shortcut-item"><kbd>H</kbd><span>Toggle Completed</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>I</kbd><span>Go → Inbox</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>T</kbd><span>Go → Today</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>U</kbd><span>Go → Upcoming</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>K</kbd><span>Go → Karma</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>A</kbd><span>Go → Activity Log</span></div>
                        <div class="shortcut-item"><kbd>G</kbd> <kbd>L</kbd><span>Go → Labels</span></div>
                        <div class="shortcut-item"><kbd>V</kbd> <kbd>L</kbd><span>View: List</span></div>
                        <div class="shortcut-item"><kbd>V</kbd> <kbd>B</kbd><span>View: Board</span></div>
                        <div class="shortcut-item"><kbd>V</kbd> <kbd>C</kbd><span>View: Calendar</span></div>
                        <div class="shortcut-item"><kbd>C</kbd> <kbd>P</kbd><span>Create Project</span></div>
                        <div class="shortcut-item"><kbd>C</kbd> <kbd>G</kbd><span>Create Group</span></div>
                        <div class="shortcut-item"><kbd>Esc</kbd><span>Close Modal / Dialog</span></div>
                    </div>
                </section>
            {:else}
                <section>
                    <h3>Keyboard Shortcuts</h3>
                    <p class="setting-description">Keyboard shortcuts are not available on small screens</p>
                </section>
            {/if}

            <div class="divider"></div>

            <!-- ── DANGER ZONE ─────────────────────────────────────────────── -->
            <section>
                <h3 class="danger">Danger Zone</h3>
                <p class="danger-desc">This will permanently delete all your tasks, projects, and settings.</p>
                <button class="btn danger" onclick={handleReset}>🗑️ Reset All Data</button>
            </section>
        </div>

        <div class="modal-footer">
            <small>Todolist App · Press <kbd>Esc</kbd> to close</small>
        </div>
    </div>
</div>

<style>
    /* ── Layout ─────────────────────────────────────────────────────────────── */
    .modal-backdrop {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.5);
        z-index: 1300;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: 16px;
        /* Safari 15.6 fix: prevent flash of unstyled content */
        -webkit-backface-visibility: hidden;
        backface-visibility: hidden;
    }

    /* Settings-specific: start visible, no animation that could cause issues */
    .settings-backdrop {
        /* No animation - just show immediately for Safari 15.6 compatibility */
        /* Override global animation that might cause issues */
        animation: none !important;
        opacity: 1 !important;
    }

    .settings-modal {
        /* No animation - just show immediately for Safari 15.6 compatibility */
        animation: none !important;
        opacity: 1 !important;
        transform: none !important;
    }

    #settings-dialog.modal {
        max-height: 90vh;
    }

    .modal {
        background: var(--color-bg-base);
        width: 100%;
        max-width: 540px;
        max-height: 90vh;
        border-radius: var(--border-radius-base);
        border: var(--button-border);
        box-shadow: var(--card-shadow);
        display: flex;
        flex-direction: column;
        overflow: hidden;
        outline: none;
        /* Safari 15.6 fix: prevent layout thrashing */
        -webkit-backface-visibility: hidden;
        backface-visibility: hidden;
    }

    :root[data-theme="retro98"] .modal {
        border: var(--border-outset);
    }

    /* ── Header ─────────────────────────────────────────────────────────────── */
    .modal-header {
        padding: var(--spacing-md) var(--spacing-lg);
        display: flex;
        justify-content: space-between;
        align-items: center;
        border-bottom: 1px solid var(--color-border);
        flex-shrink: 0;
    }

    h2 {
        margin: 0;
        font-size: 18px;
    }

    h3 {
        margin: 0 0 var(--spacing-sm) 0;
        font-size: 11px;
        font-weight: 600;
        letter-spacing: 0.08em;
        color: var(--color-text-secondary);
        text-transform: uppercase;
    }

    h3.danger { color: var(--color-priority-1); }

    .close-btn {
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
    .close-btn:hover { background: var(--color-bg-hover); color: var(--color-text-primary); }

    :root[data-theme="retro98"] .close-btn {
        border: var(--border-outset);
        border-radius: 0;
        background: #c0c0c0;
        color: black;
        width: 20px;
        height: 20px;
        font-size: 14px;
        justify-content: center;
        padding: 0;
        font-weight: bold;
    }
    :root[data-theme="retro98"] .close-btn .hint { display: none; }
    :root[data-theme="retro98"] .close-btn:active {
        border: var(--border-inset);
    }

    /* ── Body (scrollable) ──────────────────────────────────────────────────── */
    .modal-body {
        padding: var(--spacing-lg);
        overflow-y: auto;
        flex: 1;
    }

    section { margin-bottom: var(--spacing-lg); }

    .setting-row {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 6px 0;
        gap: 12px;
    }

    .setting-row span,
    .setting-row label {
        font-size: 14px;
        color: var(--color-text-primary);
        flex: 1;
        min-width: 0;
    }

    .setting-description {
        font-size: 12px;
        color: var(--color-text-secondary);
        margin: 0 0 var(--spacing-sm) 0;
        padding-left: 4px;
    }

    .export-path-row {
        display: flex;
        gap: 8px;
        align-items: center;
        flex: 1;
    }

    .export-path-input {
        flex: 1;
        padding: 6px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-secondary);
        font-size: 13px;
        cursor: not-allowed;
    }

    .btn-small {
        padding: 4px 12px;
        font-size: 12px;
        border-radius: 6px;
        white-space: nowrap;
    }

    .btn-secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        border: 1px solid var(--color-border);
    }

    .btn-secondary:hover {
        background: var(--color-border);
    }

    .divider {
        height: 1px;
        background: var(--color-border);
        margin: var(--spacing-md) 0;
    }

    /* ── Controls ───────────────────────────────────────────────────────────── */
    .select {
        padding: 3px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        flex-shrink: 0;
        max-width: 160px;
        transition: border-color 0.15s, background-color 0.15s;
    }
    .select:hover { border-color: var(--color-primary); }
    .select:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }

    /* Toggle switch */
    .toggle-btn {
        width: 44px;
        height: 24px;
        border-radius: 6px;
        background: var(--color-border);
        border: none;
        cursor: pointer;
        position: relative;
        transition: background 0.2s;
        flex-shrink: 0;
        padding: 0;
    }
    .toggle-btn.active { background: var(--color-primary); }
    .toggle-btn:focus { outline: 2px solid var(--color-primary); outline-offset: 2px; }
    .toggle-btn.disabled {
        opacity: 0.5;
        cursor: not-allowed;
        background: var(--color-border);
    }
    .toggle-btn.disabled .knob {
        cursor: not-allowed;
    }

    .knob {
        position: absolute;
        top: 2px;
        left: 2px;
        width: 20px;
        height: 20px;
        border-radius: var(--button-radius);
        background: white;
        transition: left 0.2s;
        box-shadow: 0 1px 4px rgba(0, 0, 0, 0.2);
        border: var(--button-border);
    }

    :root[data-theme="retro98"] .knob {
        border: var(--border-outset);
        border-radius: 0;
        background: #c0c0c0;
    }
    .toggle-btn.active .knob { left: 22px; }

    /* Action buttons */
    .actions {
        display: flex;
        gap: var(--spacing-sm);
        flex-wrap: wrap;
    }

    .btn {
        padding: 7px 14px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        cursor: pointer;
        font-size: 13px;
        display: inline-flex;
        align-items: center;
        gap: 4px;
        transition: background 0.15s, border-color 0.15s;
        white-space: nowrap;
    }
    .btn:hover { background: var(--color-bg-hover); border-color: var(--color-primary); }
    .btn:focus { outline: 2px solid var(--color-primary); outline-offset: 2px; }

    .btn.danger {
        border-color: var(--color-priority-1);
        color: var(--color-priority-1);
        background: transparent;
    }
    .btn.danger:hover { background: rgba(255, 0, 0, 0.06); }

    .danger-desc {
        font-size: 12px;
        color: var(--color-text-secondary);
        margin: 0 0 var(--spacing-sm) 0;
    }

    /* File input overlay */
    .file-input-wrapper {
        position: relative;
        overflow: hidden;
        display: inline-block;
    }
    .file-input-wrapper input[type=file] {
        position: absolute;
        inset: 0;
        opacity: 0;
        cursor: pointer;
        font-size: 999px; /* prevent browser native UI showing */
    }

    /* ── Shortcuts grid ─────────────────────────────────────────────────────── */
    .shortcuts-grid {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 6px 16px;
    }

    .shortcut-item {
        display: flex;
        align-items: center;
        gap: 6px;
        font-size: 12px;
        color: var(--color-text-secondary);
    }

    .shortcut-item span {
        color: var(--color-text-secondary);
        font-size: 12px;
    }

    /* ── kbd hints ──────────────────────────────────────────────────────────── */
    kbd {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        padding: 1px 5px;
        font-family: inherit;
        font-size: 11px;
        font-weight: 600;
        background: var(--color-bg-hover);
        border: 1px solid var(--color-border);
        border-bottom-width: 2px;
        border-radius: 4px;
        color: var(--color-text-secondary);
        line-height: 1.4;
        white-space: nowrap;
        flex-shrink: 0;
    }

    kbd.hint {
        font-size: 10px;
        padding: 0 4px;
    }

    /* ── Footer ─────────────────────────────────────────────────────────────── */
    .modal-footer {
        padding: var(--spacing-sm) var(--spacing-md);
        background: var(--color-bg-sidebar);
        border-top: 1px solid var(--color-border);
        text-align: center;
        color: var(--color-text-secondary);
        font-size: 12px;
        flex-shrink: 0;
    }

    .modal-footer kbd {
        font-size: 10px;
    }

    /* ── Mobile ─────────────────────────────────────────────────────────────── */
    @media (max-width: 600px) {
        .modal {
            max-height: 95vh;
            border-radius: 12px 12px 0 0;
            align-self: flex-end;
            margin: 0;
        }

        .modal-backdrop {
            align-items: flex-end;
            padding: 0;
        }

        .shortcuts-grid {
            grid-template-columns: 1fr;
        }

        .setting-row {
            flex-wrap: wrap;
        }

        .select {
            max-width: 100%;
            width: 100%;
        }

        /* Make settings content take full height on small screens */
        .modal-body {
            max-height: calc(95vh - 120px); /* Account for header and footer */
        }
    }
</style>
