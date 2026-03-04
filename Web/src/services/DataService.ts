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
        const [tasks, projects, projectGroups, sections] = await Promise.all([
            activeAdapter.getTasks(),
            activeAdapter.getProjects(),
            activeAdapter.getProjectGroups(),
            activeAdapter.getSections()
        ]);

        const data = {
            version: 1,
            timestamp: new Date().toISOString(),
            tasks,
            projects,
            projectGroups,
            sections
        };

        const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
        DataService.download(blob, `todolist_backup_${new Date().toISOString().slice(0, 10)}.json`);
    }

    static async exportCSV(): Promise<void> {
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

        const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
        DataService.download(blob, `todolist_export_${new Date().toISOString().slice(0, 10)}.csv`);
    }

    private static download(blob: Blob, filename: string) {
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
                    if (json.tasks && Array.isArray(json.tasks)) {
                        for (const t of json.tasks) await activeAdapter.saveTask(t);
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
