/**
 * AutoExportService - Handles automatic data export for Tauri app
 * - Periodic export while app is running
 * - Export on app exit
 * - Configurable export location and interval
 */

import { DataService } from './DataService';

export interface AutoExportSettings {
    enabled: boolean;
    periodicEnabled: boolean;
    intervalMinutes: number;
    exportPath: string;
}

const DEFAULT_SETTINGS: AutoExportSettings = {
    enabled: false,
    periodicEnabled: false,
    intervalMinutes: 30,
    exportPath: ''
};

class AutoExportServiceClass {
    private settings: AutoExportSettings = { ...DEFAULT_SETTINGS };
    private periodicTimer: ReturnType<typeof setInterval> | null = null;
    private isExporting = false;

    /**
     * Initialize the service - load settings and start periodic export if enabled
     */
    async init(): Promise<void> {
        await this.loadSettings();

        // Stop existing timer before starting new one
        this.stopPeriodicExport();

        if (this.settings.enabled && this.settings.periodicEnabled) {
            this.startPeriodicExport();
        }

        // Register for app exit (only once)
        if (!this.exitHandlerRegistered) {
            this.registerExitHandler();
            this.exitHandlerRegistered = true;
        }
    }

    private exitHandlerRegistered = false;

    /**
     * Load settings from localStorage
     */
    async loadSettings(): Promise<void> {
        try {
            const stored = localStorage.getItem('autoExportSettings');
            if (stored) {
                this.settings = { ...DEFAULT_SETTINGS, ...JSON.parse(stored) };
            }
        } catch (e) {
            console.error('Failed to load auto-export settings:', e);
            this.settings = { ...DEFAULT_SETTINGS };
        }
    }

    /**
     * Save settings to localStorage
     */
    async saveSettings(): Promise<void> {
        try {
            localStorage.setItem('autoExportSettings', JSON.stringify(this.settings));
        } catch (e) {
            console.error('Failed to save auto-export settings:', e);
        }
    }

    /**
     * Get current settings
     */
    getSettings(): AutoExportSettings {
        return { ...this.settings };
    }

    /**
     * Update settings and restart periodic export if needed
     */
    async updateSettings(newSettings: Partial<AutoExportSettings>): Promise<void> {
        this.settings = { ...this.settings, ...newSettings };
        await this.saveSettings();

        // Restart periodic export with new settings
        this.stopPeriodicExport();
        if (this.settings.enabled && this.settings.periodicEnabled) {
            this.startPeriodicExport();
        }
    }

    /**
     * Start periodic export timer
     */
    private startPeriodicExport(): void {
        if (this.periodicTimer) {
            clearInterval(this.periodicTimer);
        }

        const intervalMs = this.settings.intervalMinutes * 60 * 1000;

        console.log(`[AutoExport] Starting periodic export every ${this.settings.intervalMinutes} minutes`);

        this.periodicTimer = setInterval(() => {
            this.performExport('periodic');
        }, intervalMs);
    }

    /**
     * Stop periodic export timer
     */
    private stopPeriodicExport(): void {
        if (this.periodicTimer) {
            clearInterval(this.periodicTimer);
            this.periodicTimer = null;
            console.log('[AutoExport] Stopped periodic export');
        }
    }

    /**
     * Register handler for app exit
     */
    private registerExitHandler(): void {
        // Handle page unload (web fallback)
        window.addEventListener('beforeunload', () => {
            if (this.settings.enabled) {
                this.performExport('exit');
            }
        });

        // Handle Tauri window close
        const isTauri = typeof window !== 'undefined' && !!((window as any).__TAURI__ || (window as any).__TAURI_INTERNALS__);
        if (isTauri) {
            import('@tauri-apps/api/window').then(({ getCurrentWindow }) => {
                const appWindow = getCurrentWindow();

                // Listen for close requested event
                appWindow.listen('tauri://close-requested', async () => {
                    if (this.settings.enabled) {
                        await this.performExport('exit');
                    }
                    // Allow the window to close
                    appWindow.close();
                });
            }).catch(e => console.error("[AutoExport] Failed to register Tauri close handler:", e));
        }
    }

    /**
     * Perform the actual export
     */
    private async performExport(reason: 'periodic' | 'exit' | 'manual'): Promise<void> {
        if (this.isExporting) {
            console.log('[AutoExport] Export already in progress, skipping');
            return;
        }

        if (!this.settings.exportPath) {
            console.warn('[AutoExport] No export path configured, skipping');
            return;
        }

        this.isExporting = true;
        console.log(`[AutoExport] Starting ${reason} export to ${this.settings.exportPath}`);

        try {
            // Get all data
            const { activeAdapter } = await import('./Adapter');
            const [tasks, projects, projectGroups, sections] = await Promise.all([
                activeAdapter.getTasks(),
                activeAdapter.getProjects(),
                activeAdapter.getProjectGroups(),
                activeAdapter.getSections()
            ]);

            const includeAttachments = localStorage.getItem('includeAttachmentsInExport') === 'true';
            const attachmentsData: Record<string, string> = {};

            if (includeAttachments && tasks) {
                for (const t of tasks) {
                    if (t.attachments && t.attachments.length > 0) {
                        for (const attId of t.attachments) {
                            if (!attachmentsData[attId]) {
                                const base64 = await activeAdapter.getAttachment(attId);
                                if (base64) {
                                    attachmentsData[attId] = base64;
                                }
                            }
                        }
                    }
                }
            }

            const data = {
                version: 1,
                timestamp: new Date().toISOString(),
                exportReason: reason,
                tasks,
                projects,
                projectGroups,
                sections,
                ...(includeAttachments ? { attachments: attachmentsData } : {})
            };

            const jsonContent = JSON.stringify(data, null, 2);

            // Use Tauri FS API to write file
            try {
                const { writeTextFile } = await import('@tauri-apps/plugin-fs');
                const { join } = await import('@tauri-apps/api/path');

                // Generate filename with timestamp
                const timestamp = new Date().toISOString().replace(/[:.]/g, '-').slice(0, -5);
                const filename = `todolist_backup_${timestamp}.json`;

                let fullPath = this.settings.exportPath;
                if (!fullPath.endsWith(filename)) {
                    fullPath = await join(this.settings.exportPath, filename);
                }

                await writeTextFile(fullPath, jsonContent);
                console.log(`[AutoExport] Successfully exported to ${fullPath}`);

                // Show notification
                this.showNotification(`Auto-exported to ${fullPath}`);
            } catch (fsError) {
                // Fallback: use DataService download (web mode)
                console.warn('[AutoExport] Tauri FS not available, using download fallback:', fsError);
                const blob = new Blob([jsonContent], { type: 'application/json' });
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = `todolist_backup_${new Date().toISOString().slice(0, 10)}.json`;
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
            }
        } catch (e) {
            console.error('[AutoExport] Export failed:', e);
            this.showNotification('Auto-export failed', 'error');
        } finally {
            this.isExporting = false;
        }
    }

    /**
     * Show notification to user
     */
    private showNotification(message: string, type: 'info' | 'error' = 'info'): void {
        // Dispatch custom event for notification
        window.dispatchEvent(new CustomEvent('autoExportNotification', {
            detail: { message, type }
        }));
    }

    /**
     * Manually trigger export (for testing or user-initiated)
     */
    async triggerExport(): Promise<boolean> {
        if (!this.settings.exportPath) {
            console.warn('[AutoExport] No export path configured');
            return false;
        }

        await this.performExport('manual');
        return true;
    }

    /**
     * Clean up - stop timers and remove listeners
     */
    destroy(): void {
        this.stopPeriodicExport();
        this.isExporting = false;
    }
}

export const AutoExportService = new AutoExportServiceClass();
