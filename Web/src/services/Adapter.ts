import type { TodoItem, Project, Section, Comment, ActionLog, ProjectGroup } from '../lib/types';
import { HLC } from '../lib/HLC';

export interface DataAdapter {
    getTasks(): Promise<TodoItem[]>;
    saveTask(task: TodoItem): Promise<void>;
    deleteTask(id: string): Promise<void>;

    getProjects(): Promise<Project[]>;
    saveProject(project: Project): Promise<void>;
    deleteProject(id: string): Promise<void>;

    getProjectGroups(): Promise<ProjectGroup[]>;
    saveProjectGroup(group: ProjectGroup): Promise<void>;
    deleteProjectGroup(id: string): Promise<void>;

    getSections(): Promise<Section[]>;
    saveSection(section: Section): Promise<void>;
    deleteSection(id: string): Promise<void>;

    saveAttachment(file: File): Promise<string>; // Returns attachment ID
    getAttachment(id: string): Promise<string | null>; // Returns Base64 data URL
    deleteAttachment(id: string): Promise<void>;
    getAttachmentPreview(id: string): Promise<{ id: string; name: string; mimeType: string; size: number; path: string; createdAt: number } | null>;
    renameAttachment(id: string, newName: string): Promise<void>;

    addComment(taskId: string, comment: string): Promise<Comment>;
    deleteComment(taskId: string, commentId: string): Promise<void>;

    getActionLogs(): Promise<ActionLog[]>;
    logAction(log: Omit<ActionLog, 'id' | 'timestamp'>): Promise<ActionLog>;
    deleteActionLog(logId: string): Promise<void>;

    getCloudValue(key: string): Promise<string | null>;
    setCloudValue(key: string, value: string): Promise<void>;
}

class WebAdapter implements DataAdapter {
    private readonly LOGS_KEY = 'todolist_action_logs_v1';
    private readonly TASKS_KEY = 'todolist_tasks_v1';
    private readonly PROJECTS_KEY = 'todolist_projects_v1';
    private readonly PROJECT_GROUPS_KEY = 'todolist_project_groups_v1';
    private readonly SECTIONS_KEY = 'todolist_sections_v1';
    private debugDelay = 0; // Simulate network latency

    async getTasks(): Promise<TodoItem[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.TASKS_KEY);
        // Default tasks if empty? Nah, just empty array
        return json ? JSON.parse(json) : [];
    }

    async saveTask(task: TodoItem): Promise<void> {
        // HLC & Timestamping
        task.updatedAt = new Date();
        task.hlc_timestamp = HLC.getInstance().now();

        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = await this.getTasks();
        const index = tasks.findIndex(t => t.id === task.id);

        if (index >= 0) {
            tasks[index] = task;
        } else {
            tasks.push(task);
        }
        localStorage.setItem(this.TASKS_KEY, JSON.stringify(tasks));
    }

    async deleteTask(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        let tasks = await this.getTasks();
        tasks = tasks.filter(t => t.id !== id);
        localStorage.setItem(this.TASKS_KEY, JSON.stringify(tasks));
    }

    async getProjects(): Promise<Project[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.PROJECTS_KEY);
        // Return default InMemory project if none
        if (!json) {
            return [{
                id: "inbox",
                name: "Inbox",
                color: "#808080",
                viewStyle: 'list',
                isFavorite: false,
                updatedAt: new Date(),
                hlc_timestamp: HLC.getInstance().now()
            }];
        }
        return JSON.parse(json);
    }

    async saveProject(project: Project): Promise<void> {
        project.updatedAt = new Date();
        project.hlc_timestamp = HLC.getInstance().now();

        await new Promise(r => setTimeout(r, this.debugDelay));
        const projects = await this.getProjects();
        const index = projects.findIndex(p => p.id === project.id);

        if (index >= 0) {
            projects[index] = project;
        } else {
            projects.push(project);
        }
        localStorage.setItem(this.PROJECTS_KEY, JSON.stringify(projects));
    }

    async getProjectGroups(): Promise<ProjectGroup[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.PROJECT_GROUPS_KEY);
        return json ? JSON.parse(json) : [];
    }

    async deleteProject(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const projects = await this.getProjects();
        localStorage.setItem(this.PROJECTS_KEY, JSON.stringify(projects.filter(p => p.id !== id)));
    }

    async saveProjectGroup(group: ProjectGroup): Promise<void> {
        group.updatedAt = new Date();
        group.hlc_timestamp = HLC.getInstance().now();

        await new Promise(r => setTimeout(r, this.debugDelay));
        const groups = await this.getProjectGroups();
        const index = groups.findIndex(g => g.id === group.id);

        if (index >= 0) {
            groups[index] = group;
        } else {
            groups.push(group);
        }
        localStorage.setItem(this.PROJECT_GROUPS_KEY, JSON.stringify(groups));
    }

    async deleteProjectGroup(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const groups = await this.getProjectGroups();
        localStorage.setItem(this.PROJECT_GROUPS_KEY, JSON.stringify(groups.filter(g => g.id !== id)));
    }

    async getSections(): Promise<Section[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.SECTIONS_KEY);
        return json ? JSON.parse(json) : [];
    }

    async saveSection(section: Section): Promise<void> {
        section.updatedAt = new Date();
        section.hlc_timestamp = HLC.getInstance().now();

        await new Promise(r => setTimeout(r, this.debugDelay));
        const sections = await this.getSections();
        const index = sections.findIndex(s => s.id === section.id);

        if (index >= 0) {
            sections[index] = section;
        } else {
            sections.push(section);
        }
        localStorage.setItem(this.SECTIONS_KEY, JSON.stringify(sections));
    }

    async deleteSection(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const sections = await this.getSections();
        localStorage.setItem(this.SECTIONS_KEY, JSON.stringify(sections.filter(s => s.id !== id)));
    }

    async saveAttachment(file: File): Promise<string> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        return new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = () => {
                const base64 = reader.result as string;
                const id = crypto.randomUUID();
                localStorage.setItem(`file_${id}`, base64);
                // Save metadata
                const meta = {
                    name: file.name,
                    mimeType: file.type || 'application/octet-stream',
                    size: file.size,
                    createdAt: Date.now()
                };
                localStorage.setItem(`file_meta_${id}`, JSON.stringify(meta));
                resolve(id);
            };
            reader.onerror = reject;
            reader.readAsDataURL(file);
        });
    }

    async getAttachment(id: string): Promise<string | null> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        return localStorage.getItem(`file_${id}`);
    }

    async deleteAttachment(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        localStorage.removeItem(`file_${id}`);
        localStorage.removeItem(`file_meta_${id}`);
    }

    async getAttachmentPreview(id: string): Promise<{ id: string; name: string; mimeType: string; size: number; path: string; createdAt: number } | null> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const dataUrl = localStorage.getItem(`file_${id}`);
        if (!dataUrl) return null;

        let meta;
        try {
            const metaStr = localStorage.getItem(`file_meta_${id}`);
            if (metaStr) {
                meta = JSON.parse(metaStr);
            }
        } catch (e) {
            console.error('Failed to parse attachment metadata', e);
        }

        if (meta) {
            return {
                id,
                name: meta.name || `attachment_${id}`,
                mimeType: meta.mimeType || 'application/octet-stream',
                size: meta.size || dataUrl.length,
                path: `localStorage://file_${id}`,
                createdAt: meta.createdAt || Date.now()
            };
        }

        // Fallback for older attachments without metadata
        const match = dataUrl.match(/^data:([^;]+);base64,/);
        const mimeType = match ? match[1] : 'application/octet-stream';

        return {
            id,
            name: `attachment_${id}`,
            mimeType,
            size: dataUrl.length,
            path: `localStorage://file_${id}`,
            createdAt: Date.now()
        };
    }

    async renameAttachment(id: string, newName: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        try {
            let meta;
            const metaStr = localStorage.getItem(`file_meta_${id}`);
            if (metaStr) {
                meta = JSON.parse(metaStr);
                meta.name = newName;
                localStorage.setItem(`file_meta_${id}`, JSON.stringify(meta));
            } else {
                // If no metadata existed historically, create it
                const dataUrl = localStorage.getItem(`file_${id}`);
                if (dataUrl) {
                    const match = dataUrl.match(/^data:([^;]+);base64,/);
                    const mimeType = match ? match[1] : 'application/octet-stream';
                    meta = {
                        name: newName,
                        mimeType,
                        size: dataUrl.length,
                        createdAt: Date.now()
                    };
                    localStorage.setItem(`file_meta_${id}`, JSON.stringify(meta));
                }
            }
        } catch (e) {
            console.error('Failed to rename attachment', e);
            throw e;
        }
    }

    async addComment(taskId: string, text: string): Promise<Comment> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = await this.getTasks();
        const task = tasks.find(t => t.id === taskId);
        if (!task) throw new Error("Task not found");

        const newComment: Comment = {
            id: crypto.randomUUID(),
            text,
            createdAt: new Date(),
            author: "User"
        };

        if (!task.comments) task.comments = [];
        task.comments.push(newComment);

        // HLC update handled in saveTask
        await this.saveTask(task);
        return newComment;
    }

    async deleteComment(taskId: string, commentId: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = await this.getTasks();
        const task = tasks.find(t => t.id === taskId);
        if (!task) throw new Error("Task not found");

        if (task.comments) {
            task.comments = task.comments.filter(c => c.id !== commentId);
        }

        await this.saveTask(task);
    }

    async getActionLogs(): Promise<ActionLog[]> {
        const json = localStorage.getItem(this.LOGS_KEY);
        return json ? JSON.parse(json) : [];
    }

    async logAction(log: Omit<ActionLog, 'id' | 'timestamp'>): Promise<ActionLog> {
        const entry: ActionLog = {
            ...log,
            id: crypto.randomUUID(),
            timestamp: new Date()
        };
        const logs = await this.getActionLogs();
        logs.push(entry);
        // Keep only last 500 events to avoid storage bloat
        const trimmed = logs.slice(-500);
        localStorage.setItem(this.LOGS_KEY, JSON.stringify(trimmed));
        return entry;
    }

    async deleteActionLog(logId: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const logs = await this.getActionLogs();
        const filtered = logs.filter(l => l.id !== logId);
        localStorage.setItem(this.LOGS_KEY, JSON.stringify(filtered));
    }

    async getCloudValue(key: string): Promise<string | null> {
        return localStorage.getItem(`cloud_${key}`);
    }

    async setCloudValue(key: string, value: string): Promise<void> {
        localStorage.setItem(`cloud_${key}`, value);
    }
}

class NativeIOSAdapter implements DataAdapter {
    // Fallback to localStorage if bridge fails
    private bridgeAvailable = false;
    private readonly TASKS_KEY = 'todolist_tasks_v1';
    private readonly PROJECTS_KEY = 'todolist_projects_v1';
    private readonly PROJECT_GROUPS_KEY = 'todolist_project_groups_v1';
    private readonly SECTIONS_KEY = 'todolist_sections_v1';
    private readonly LOGS_KEY = 'todolist_action_logs_v1';

    constructor() {
        // Test bridge availability on initialization
        this.checkBridgeAvailability();
    }

    private async checkBridgeAvailability(): Promise<void> {
        const w = window as any;
        this.bridgeAvailable = !!(w.webkit && w.webkit.messageHandlers && w.webkit.messageHandlers.nativeApp);
        console.log('[NativeIOSAdapter] Bridge available:', this.bridgeAvailable);
    }

    private async postMessage(name: string, body: any, retries = 2): Promise<any> {
        // If bridge is not available, fallback to localStorage
        if (!this.bridgeAvailable) {
            console.warn(`[NativeIOSAdapter] Bridge not available, falling back to localStorage for ${name}`);
            return this.fallbackToLocalStorage(name, body);
        }

        for (let i = 0; i < retries; i++) {
            try {
                return await new Promise((resolve, reject) => {
                    const callbackId = crypto.randomUUID();
                    const timeoutId = setTimeout(() => {
                        delete (window as any)['callback_' + callbackId];
                        console.error(`[NativeIOSAdapter] ${name} timeout (attempt ${i + 1}/${retries})`);
                        reject(new Error("Bridge timeout"));
                    }, 800); // 800ms timeout - fail fast

                    (window as any)['callback_' + callbackId] = (response: any) => {
                        clearTimeout(timeoutId);
                        resolve(response);
                        delete (window as any)['callback_' + callbackId];
                    };
                    if ((window as any).webkit && (window as any).webkit.messageHandlers && (window as any).webkit.messageHandlers.nativeApp) {
                        try {
                            (window as any).webkit.messageHandlers.nativeApp.postMessage({
                                name: name,
                                body: body,
                                callbackId: callbackId
                            });
                        } catch (e) {
                            clearTimeout(timeoutId);
                            delete (window as any)['callback_' + callbackId];
                            console.error(`[NativeIOSAdapter] postMessage failed:`, e);
                            reject(new Error(`Bridge call failed: ${e}`));
                        }
                    } else {
                        clearTimeout(timeoutId);
                        delete (window as any)['callback_' + callbackId];
                        reject(new Error(`Native bridge not found. Webkit: ${typeof (window as any).webkit}`));
                    }
                });
            } catch (e) {
                console.warn(`[NativeIOSAdapter] Bridge call ${name} failed (attempt ${i + 1}/${retries}):`, e);
                if (i === retries - 1) {
                    // Final retry failed, fallback to localStorage
                    console.error(`[NativeIOSAdapter] All retries failed for ${name}, falling back to localStorage`);
                    return this.fallbackToLocalStorage(name, body);
                }
                await new Promise(r => setTimeout(r, 100)); // Short delay between retries
            }
        }
    }

    // Fallback implementation using localStorage
    private async fallbackToLocalStorage(name: string, body: any): Promise<any> {
        console.log('[NativeIOSAdapter] Fallback to localStorage for:', name);

        switch (name) {
            case 'getTasks':
                const tasks = localStorage.getItem(this.TASKS_KEY);
                return tasks ? JSON.parse(tasks) : [];
            case 'saveTask':
                const allTasks = JSON.parse(localStorage.getItem(this.TASKS_KEY) || '[]');
                const taskIndex = allTasks.findIndex((t: any) => t.id === body.id);
                if (taskIndex >= 0) {
                    allTasks[taskIndex] = body;
                } else {
                    allTasks.push(body);
                }
                localStorage.setItem(this.TASKS_KEY, JSON.stringify(allTasks));
                return { success: true };
            case 'deleteTask':
                const filteredTasks = JSON.parse(localStorage.getItem(this.TASKS_KEY) || '[]')
                    .filter((t: any) => t.id !== body.id);
                localStorage.setItem(this.TASKS_KEY, JSON.stringify(filteredTasks));
                return { success: true };
            case 'getProjects':
                const projects = localStorage.getItem(this.PROJECTS_KEY);
                if (!projects) {
                    return [{
                        id: "inbox",
                        name: "Inbox",
                        color: "#808080",
                        viewStyle: 'list',
                        isFavorite: false,
                        updatedAt: new Date().toISOString(),
                        hlc_timestamp: '0'
                    }];
                }
                return JSON.parse(projects);
            case 'saveProject':
                const allProjects = JSON.parse(localStorage.getItem(this.PROJECTS_KEY) || '[]');
                const projIndex = allProjects.findIndex((p: any) => p.id === body.id);
                if (projIndex >= 0) {
                    allProjects[projIndex] = body;
                } else {
                    allProjects.push(body);
                }
                localStorage.setItem(this.PROJECTS_KEY, JSON.stringify(allProjects));
                return { success: true };
            case 'deleteProject':
                const filteredProjects = JSON.parse(localStorage.getItem(this.PROJECTS_KEY) || '[]')
                    .filter((p: any) => p.id !== body.id);
                localStorage.setItem(this.PROJECTS_KEY, JSON.stringify(filteredProjects));
                return { success: true };
            case 'getProjectGroups':
                const groups = localStorage.getItem(this.PROJECT_GROUPS_KEY);
                return groups ? JSON.parse(groups) : [];
            case 'saveProjectGroup':
                const allGroups = JSON.parse(localStorage.getItem(this.PROJECT_GROUPS_KEY) || '[]');
                const groupIndex = allGroups.findIndex((g: any) => g.id === body.id);
                if (groupIndex >= 0) {
                    allGroups[groupIndex] = body;
                } else {
                    allGroups.push(body);
                }
                localStorage.setItem(this.PROJECT_GROUPS_KEY, JSON.stringify(allGroups));
                return { success: true };
            case 'deleteProjectGroup':
                const filteredGroups = JSON.parse(localStorage.getItem(this.PROJECT_GROUPS_KEY) || '[]')
                    .filter((g: any) => g.id !== body.id);
                localStorage.setItem(this.PROJECT_GROUPS_KEY, JSON.stringify(filteredGroups));
                return { success: true };
            case 'getSections':
                const sections = localStorage.getItem(this.SECTIONS_KEY);
                return sections ? JSON.parse(sections) : [];
            case 'saveSection':
                const allSections = JSON.parse(localStorage.getItem(this.SECTIONS_KEY) || '[]');
                const sectionIndex = allSections.findIndex((s: any) => s.id === body.id);
                if (sectionIndex >= 0) {
                    allSections[sectionIndex] = body;
                } else {
                    allSections.push(body);
                }
                localStorage.setItem(this.SECTIONS_KEY, JSON.stringify(allSections));
                return { success: true };
            case 'deleteSection':
                const filteredSections = JSON.parse(localStorage.getItem(this.SECTIONS_KEY) || '[]')
                    .filter((s: any) => s.id !== body.id);
                localStorage.setItem(this.SECTIONS_KEY, JSON.stringify(filteredSections));
                return { success: true };
            case 'getActionLogs':
                const logs = localStorage.getItem(this.LOGS_KEY);
                return logs ? JSON.parse(logs) : [];
            case 'logAction':
                const allLogs = JSON.parse(localStorage.getItem(this.LOGS_KEY) || '[]');
                const entry = { ...body, id: crypto.randomUUID(), timestamp: new Date().toISOString() };
                allLogs.push(entry);
                localStorage.setItem(this.LOGS_KEY, JSON.stringify(allLogs.slice(-500)));
                return entry;
            case 'renameAttachment':
                try {
                    let metaStr = localStorage.getItem(`file_meta_${body.id}`);
                    if (metaStr) {
                        const meta = JSON.parse(metaStr);
                        meta.name = body.newName;
                        localStorage.setItem(`file_meta_${body.id}`, JSON.stringify(meta));
                    }
                } catch (e) {
                    console.error('Fallback renameAttachment error', e);
                }
                return { success: true };
            case 'getCloudValue':
                return { value: localStorage.getItem(`cloud_${body.key}`) || '' };
            case 'setCloudValue':
                localStorage.setItem(`cloud_${body.key}`, body.value);
                return { success: true };
            default:
                console.warn('[NativeIOSAdapter] Unknown method for fallback:', name);
                return { error: 'Unknown method' };
        }
    }

    async getTasks(): Promise<TodoItem[]> {
        return this.postMessage('getTasks', {});
    }

    async saveTask(task: TodoItem): Promise<void> {
        // HLC & Timestamping
        task.updatedAt = new Date();
        task.hlc_timestamp = HLC.getInstance().now();
        return this.postMessage('saveTask', task);
    }

    async deleteTask(id: string): Promise<void> {
        return this.postMessage('deleteTask', { id });
    }

    async getProjects(): Promise<Project[]> {
        return this.postMessage('getProjects', {});
    }

    async saveProject(project: Project): Promise<void> {
        project.updatedAt = new Date();
        project.hlc_timestamp = HLC.getInstance().now();
        return this.postMessage('saveProject', project);
    }

    async deleteProject(id: string): Promise<void> {
        return this.postMessage('deleteProject', { id });
    }

    async getProjectGroups(): Promise<ProjectGroup[]> {
        return this.postMessage('getProjectGroups', {});
    }

    async saveProjectGroup(group: ProjectGroup): Promise<void> {
        group.updatedAt = new Date();
        group.hlc_timestamp = HLC.getInstance().now();
        return this.postMessage('saveProjectGroup', group);
    }

    async deleteProjectGroup(id: string): Promise<void> {
        return this.postMessage('deleteProjectGroup', { id });
    }

    async getSections(): Promise<Section[]> {
        return this.postMessage('getSections', {});
    }

    async saveSection(section: Section): Promise<void> {
        section.updatedAt = new Date();
        section.hlc_timestamp = HLC.getInstance().now();
        return this.postMessage('saveSection', section);
    }

    async deleteSection(id: string): Promise<void> {
        return this.postMessage('deleteSection', { id });
    }

    async saveAttachment(file: File): Promise<string> {
        return new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = async () => {
                const base64 = reader.result as string;
                try {
                    // Use Tauri invoke for attachment operations
                    const { invoke } = await import('@tauri-apps/api/core');
                    const result = await invoke('save_attachment', {
                        request: {
                            name: file.name,
                            type: file.type,
                            data: base64
                        }
                    });
                    // Result is AttachmentInfo, extract the ID
                    resolve((result as any).id);
                } catch (e) {
                    console.error('[Adapter] saveAttachment error:', e);
                    reject(e);
                }
            };
            reader.onerror = reject;
            reader.readAsDataURL(file);
        });
    }

    async getAttachment(id: string): Promise<string | null> {
        try {
            const { invoke } = await import('@tauri-apps/api/core');
            const result = await invoke('get_attachment', { id });
            return result as string;
        } catch (e) {
            console.error('[Adapter] getAttachment error:', e);
            return null;
        }
    }

    async deleteAttachment(id: string): Promise<void> {
        try {
            const { invoke } = await import('@tauri-apps/api/core');
            await invoke('delete_attachment', { id });
        } catch (e) {
            console.error('[Adapter] deleteAttachment error:', e);
            throw e;
        }
    }

    async getAttachmentPreview(id: string): Promise<{ id: string; name: string; mimeType: string; size: number; path: string; createdAt: number } | null> {
        try {
            const { invoke } = await import('@tauri-apps/api/core');
            const result = await invoke('get_attachment_preview', { id });
            return result as any;
        } catch (e) {
            console.error('[Adapter] getAttachmentPreview error:', e);
            return null;
        }
    }

    async renameAttachment(id: string, newName: string): Promise<void> {
        return this.postMessage('renameAttachment', { id, newName });
    }

    async addComment(taskId: string, text: string): Promise<Comment> {
        return this.postMessage('addComment', { taskId, text });
    }

    async deleteComment(taskId: string, commentId: string): Promise<void> {
        return this.postMessage('deleteComment', { taskId, commentId });
    }

    async getActionLogs(): Promise<ActionLog[]> {
        return this.postMessage('getActionLogs', {});
    }

    async logAction(log: Omit<ActionLog, 'id' | 'timestamp'>): Promise<ActionLog> {
        return this.postMessage('logAction', log);
    }

    async getCloudValue(key: string): Promise<string | null> {
        const result = await this.postMessage('getCloudValue', { key });
        return result.value || null;
    }

    async setCloudValue(key: string, value: string): Promise<void> {
        await this.postMessage('setCloudValue', { key, value });
    }

    async deleteActionLog(logId: string): Promise<void> {
        return this.postMessage('deleteActionLog', { logId });
    }
}

// Detect environment
// For macOS app: Use WebAdapter (pure localStorage) - no native bridge needed
// For iOS app: Use NativeIOSAdapter if bridge is available
function getAdapter(): DataAdapter {
    const w = window as any;
    const isWKWebView = !!(w.webkit && w.webkit.messageHandlers && w.webkit.messageHandlers.nativeApp);

    // Log adapter detection for debugging
    console.log('[Adapter] Environment detection:');
    console.log('[Adapter] window.webkit:', typeof w.webkit);
    console.log('[Adapter] window.webkit.messageHandlers:', w.webkit?.messageHandlers);
    console.log('[Adapter] window.webkit.messageHandlers.nativeApp:', w.webkit?.messageHandlers?.nativeApp);

    // macOS app uses pure localStorage (no native bridge)
    // iOS app would use the native bridge
    // For now, always use WebAdapter for simplicity and speed
    console.log('[Adapter] Using WebAdapter (localStorage only)');
    return new WebAdapter();
}

export const activeAdapter = getAdapter();
