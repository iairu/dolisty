import { activeAdapter } from './Adapter';
import type { TodoItem, Project, Section } from '../lib/types';

/** All localStorage keys used by the app */
export const STORAGE_KEYS = {
    tasks: 'todolist_tasks_v1',
    projects: 'todolist_projects_v1',
    projectGroups: 'todolist_project_groups_v1',
    sections: 'todolist_sections_v1',
    actionLogs: 'todolist_action_logs_v1',
    showCompletedMap: 'showCompletedMap',
    compactMode: 'compactMode',
    soundEnabled: 'soundEnabled',
    colorTheme: 'colorTheme',
};

export class DataService {
    static async exportJSON(): Promise<void> {
        console.log('[DataService] exportJSON called');
        try {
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
                tasks,
                projects,
                projectGroups,
                sections,
                ...(includeAttachments ? { attachments: attachmentsData } : {})
            };

            const content = JSON.stringify(data, null, 2);
            const filename = `todolist_backup_${new Date().toISOString().slice(0, 10)}.json`;
            await DataService.saveFile(content, filename, 'application/json');
            console.log('[DataService] exportJSON completed');
        } catch (error) {
            console.error('[DataService] exportJSON failed:', error);
            throw error;
        }
    }

    static async exportCSV(): Promise<void> {
        console.log('[DataService] exportCSV called');
        try {
            const tasks = await activeAdapter.getTasks();
            const headers = ["ID", "Title", "IsChecked", "Priority", "DueDate", "ProjectID", "SectionID"];

            const rows = tasks.map(t => [
                t.id,
                `"${t.title.replace(/"/g, '""')}"`, // Escape quotes
                t.isChecked,
                t.priority,
                t.dueDate ? new Date(t.dueDate).toISOString() : "",
                t.projectId || "",
                t.sectionId || ""
            ]);

            const csvContent = [
                headers.join(","),
                ...rows.map(r => r.join(","))
            ].join("\n");

            const filename = `todolist_export_${new Date().toISOString().slice(0, 10)}.csv`;
            await DataService.saveFile(csvContent, filename, 'text/csv');
            console.log('[DataService] exportCSV completed');
        } catch (error) {
            console.error('[DataService] exportCSV failed:', error);
            throw error;
        }
    }

    private static async saveFile(content: string, filename: string, mimeType: string): Promise<void> {
        console.log('[DataService] saveFile called:', filename, mimeType);
        const isTauri = typeof window !== 'undefined' && !!((window as any).__TAURI__ || (window as any).__TAURI_INTERNALS__);
        console.log('[DataService] Tauri environment:', isTauri);

        // Check if we're in Tauri environment
        if (isTauri) {
            console.log('[DataService] Using Tauri save dialog');
            try {
                const { save } = await import('@tauri-apps/plugin-dialog');
                const { writeTextFile } = await import('@tauri-apps/plugin-fs');

                console.log('[DataService] Tauri plugins loaded, showing save dialog...');

                const filePath = await save({
                    defaultPath: filename,
                    filters: [{
                        name: filename.split('.').pop() || 'file',
                        extensions: [filename.split('.').pop() || '']
                    }]
                });

                console.log('[DataService] Save dialog result:', filePath);

                if (filePath) {
                    await writeTextFile(filePath, content);
                    console.log('[DataService] File saved successfully:', filePath);
                } else {
                    console.log('[DataService] User cancelled save dialog');
                }
            } catch (error) {
                console.error('[DataService] Tauri save dialog failed:', error);
                // Fallback to browser download
                console.log('[DataService] Falling back to browser download');
                DataService.downloadBrowser(content, filename, mimeType);
            }
        } else {
            console.log('[DataService] Using browser download');
            // Browser environment - use traditional download
            DataService.downloadBrowser(content, filename, mimeType);
        }
    }

    private static downloadBrowser(content: string, filename: string, mimeType: string): void {
        const blob = new Blob([content], { type: mimeType });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
    }

    static async importJSON(file: File): Promise<boolean> {
        return new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = async (e) => {
                try {
                    const json = JSON.parse(e.target?.result as string);

                    // Handle attachments
                    const attachmentIdMap = new Map<string, string>(); // old ID -> new ID
                    if (json.attachments) {
                        for (const [oldId, base64] of Object.entries(json.attachments as Record<string, string>)) {
                            try {
                                // Extract mime type and base64 data
                                const match = base64.match(/^data:([^;]+);base64,(.+)$/);
                                if (!match) continue;
                                const mimeType = match[1];
                                const b64Data = match[2];

                                // Convert base64 to File
                                const byteCharacters = atob(b64Data);
                                const byteArrays = [];
                                for (let offset = 0; offset < byteCharacters.length; offset += 512) {
                                    const slice = byteCharacters.slice(offset, offset + 512);
                                    const byteNumbers = new Array(slice.length);
                                    for (let i = 0; i < slice.length; i++) {
                                        byteNumbers[i] = slice.charCodeAt(i);
                                    }
                                    const byteArray = new Uint8Array(byteNumbers);
                                    byteArrays.push(byteArray);
                                }
                                const blob = new Blob(byteArrays, { type: mimeType });
                                const fileObj = new File([blob], `imported_${oldId}`, { type: mimeType });

                                // Save attachment using adapter to get a new ID compatible with the current environment
                                const newId = await activeAdapter.saveAttachment(fileObj);
                                attachmentIdMap.set(oldId, newId);
                            } catch (err) {
                                console.error(`Failed to import attachment ${oldId}:`, err);
                            }
                        }
                    }

                    const existingTasks = await activeAdapter.getTasks();
                    const existingTaskMap = new Map(existingTasks.map(t => [t.id, t]));

                    if (json.tasks && Array.isArray(json.tasks)) {
                        for (let t of json.tasks) {
                            // Map old attachment IDs to new ones
                            if (t.attachments && Array.isArray(t.attachments)) {
                                t.attachments = t.attachments.map((att: string) => {
                                    if (attachmentIdMap.has(att)) {
                                        return attachmentIdMap.get(att)!;
                                    }
                                    return att;
                                });
                            }

                            // Merge logic
                            if (existingTaskMap.has(t.id)) {
                                const existing = existingTaskMap.get(t.id)!;
                                // Merge properties: arrays get concatenated and deduplicated
                                t = {
                                    ...existing,
                                    ...t,
                                    tags: [...new Set([...(existing.tags || []), ...(t.tags || [])])],
                                    attachments: [...new Set([...(existing.attachments || []), ...(t.attachments || [])])],
                                    comments: mergeArraysById(existing.comments || [], t.comments || []),
                                    // Ensure newer timestamps persist
                                    updatedAt: t.updatedAt && new Date(t.updatedAt) > new Date(existing.updatedAt || 0)
                                        ? t.updatedAt
                                        : existing.updatedAt || new Date()
                                };
                            }
                            await activeAdapter.saveTask(t);
                        }
                    }
                    if (json.projects && Array.isArray(json.projects)) {
                        for (const p of json.projects) await activeAdapter.saveProject(p);
                    }
                    if (json.projectGroups && Array.isArray(json.projectGroups)) {
                        for (const g of json.projectGroups) await activeAdapter.saveProjectGroup(g);
                    }
                    if (json.sections && Array.isArray(json.sections)) {
                        for (const s of json.sections) await activeAdapter.saveSection(s);
                    }
                    resolve(true);
                } catch (err) {
                    console.error("Import failed", err);
                    resolve(false);
                }
            };
            reader.onerror = () => resolve(false);
            reader.readAsText(file);
        });

        function mergeArraysById(arr1: any[], arr2: any[]): any[] {
            const map = new Map<string, any>();
            [...arr1, ...arr2].forEach(item => {
                if (item && item.id) map.set(item.id, item);
            });
            return Array.from(map.values());
        }
    }

    static async clearAllData(): Promise<void> {
        // Clear all v1 keys used by the app
        Object.values(STORAGE_KEYS).forEach(key => {
            try {
                localStorage.removeItem(key);
            } catch (e) {
                console.warn('Failed to remove localStorage key:', key, e);
            }
        });
        window.location.reload();
    }

    /** Safe JSON parse with fallback */
    static safeParseJSON<T>(raw: string | null, fallback: T): T {
        if (raw === null) return fallback;
        try {
            return JSON.parse(raw) as T;
        } catch {
            return fallback;
        }
    }
}
