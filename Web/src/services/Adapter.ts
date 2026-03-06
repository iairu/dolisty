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

    saveAttachment(file: File): Promise<string>; // Returns path/ID
    getAttachment(id: string): Promise<string | null>; // Returns Base64 or URL

    addComment(taskId: string, comment: string): Promise<Comment>;

    getActionLogs(): Promise<ActionLog[]>;
    logAction(log: Omit<ActionLog, 'id' | 'timestamp'>): Promise<ActionLog>;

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

    async getCloudValue(key: string): Promise<string | null> {
        return localStorage.getItem(`cloud_${key}`);
    }

    async setCloudValue(key: string, value: string): Promise<void> {
        localStorage.setItem(`cloud_${key}`, value);
    }
}

class NativeIOSAdapter implements DataAdapter {
    private async postMessage(name: string, body: any, retries = 3): Promise<any> {
        for (let i = 0; i < retries; i++) {
            try {
                return await new Promise((resolve, reject) => {
                    const callbackId = crypto.randomUUID();
                    const timeoutId = setTimeout(() => {
                        delete (window as any)['callback_' + callbackId];
                        reject(new Error("Bridge timeout"));
                    }, 5000); // 5s timeout

                    (window as any)['callback_' + callbackId] = (response: any) => {
                        clearTimeout(timeoutId);
                        resolve(response);
                        delete (window as any)['callback_' + callbackId];
                    };
                    if ((window as any).webkit && (window as any).webkit.messageHandlers && (window as any).webkit.messageHandlers.nativeApp) {
                        (window as any).webkit.messageHandlers.nativeApp.postMessage({
                            name: name,
                            body: body,
                            callbackId: callbackId
                        });
                    } else {
                        clearTimeout(timeoutId);
                        reject(new Error(`Native bridge not found. Webkit: ${typeof (window as any).webkit}`));
                    }
                });
            } catch (e) {
                console.warn(`Bridge call ${name} failed (attempt ${i + 1}/${retries}):`, e);
                if (i === retries - 1) throw e;
                await new Promise(r => setTimeout(r, 500 * Math.pow(2, i))); // Exponential backoff
            }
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
                // Native expects just the base64 string usually? Or data URL?
                // Aligning with WebAdapter: sends full Data URL
                try {
                    const result = await this.postMessage('saveAttachment', {
                        name: file.name,
                        type: file.type,
                        data: base64
                    });
                    resolve(result); // Should return ID/Path
                } catch (e) {
                    reject(e);
                }
            };
            reader.onerror = reject;
            reader.readAsDataURL(file);
        });
    }

    async getAttachment(id: string): Promise<string | null> {
        return this.postMessage('getAttachment', { id });
    }

    async addComment(taskId: string, text: string): Promise<Comment> {
        return this.postMessage('addComment', { taskId, text });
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
}

// Detect environment
const isNative = typeof (window as any).webkit !== 'undefined';

export const activeAdapter = isNative ? new NativeIOSAdapter() : new WebAdapter();
