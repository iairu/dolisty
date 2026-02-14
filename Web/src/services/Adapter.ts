import type { TodoItem, Project, Section } from '../lib/types';

export interface DataAdapter {
    getTasks(): Promise<TodoItem[]>;
    saveTask(task: TodoItem): Promise<void>;
    deleteTask(id: string): Promise<void>;

    getProjects(): Promise<Project[]>;
    saveProject(project: Project): Promise<void>;

    getSections(): Promise<Section[]>;
    saveSection(section: Section): Promise<void>;
}

class WebAdapter implements DataAdapter {
    private debugDelay = 500; // Simulate network/disk latency

    async getTasks(): Promise<TodoItem[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = localStorage.getItem('tasks');
        return tasks ? JSON.parse(tasks) : [];
    }

    async saveTask(task: TodoItem): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = await this.getTasks();
        const index = tasks.findIndex(t => t.id === task.id);
        if (index >= 0) {
            tasks[index] = task;
        } else {
            tasks.push(task);
        }
        localStorage.setItem('tasks', JSON.stringify(tasks));
    }

    async deleteTask(id: string): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        let tasks = await this.getTasks();
        tasks = tasks.filter(t => t.id !== id);
        localStorage.setItem('tasks', JSON.stringify(tasks));
    }

    async getProjects(): Promise<Project[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const projects = localStorage.getItem('projects');
        // Return default InMemory project if none
        if (!projects) {
            return [{
                id: "inbox",
                name: "Inbox",
                color: "#D1453B",
                viewStyle: 'list',
                isFavorite: false
            }];
        }
        return JSON.parse(projects);
    }

    async saveProject(project: Project): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const projects = await this.getProjects();
        const index = projects.findIndex(p => p.id === project.id);
        if (index >= 0) projects[index] = project;
        else projects.push(project);
        localStorage.setItem('projects', JSON.stringify(projects));
    }

    async getSections(): Promise<Section[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const sections = localStorage.getItem('sections');
        return sections ? JSON.parse(sections) : [];
    }

    async saveSection(section: Section): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const sections = await this.getSections();
        const index = sections.findIndex(s => s.id === section.id);
        if (index >= 0) sections[index] = section;
        else sections.push(section);
        localStorage.setItem('sections', JSON.stringify(sections));
    }
}

class NativeIOSAdapter implements DataAdapter {
    private postMessage(name: string, body: any): Promise<any> {
        // ... (truncated helper) 
        // We reuse the existing postMessage implementation via `this` context or full class structure. 
        // Since I'm replacing the block, I must preserve previous code. 
        // But replace_file_content replaces a chunk.
        // I'll assume the postMessage helper is stable and I only need to add methods at the end of class or in the chunk.
        return new Promise((resolve, reject) => {
            const callbackId = crypto.randomUUID();
            (window as any)['callback_' + callbackId] = (response: any) => {
                resolve(response);
                delete (window as any)['callback_' + callbackId];
            };
            if ((window as any).webkit?.messageHandlers?.nativeApp) {
                (window as any).webkit.messageHandlers.nativeApp.postMessage({
                    name: name,
                    body: body,
                    callbackId: callbackId
                });
            } else {
                console.error("Native bridge not found");
                reject("Native bridge not found");
            }
        });
    }

    async getTasks(): Promise<TodoItem[]> {
        return this.postMessage('getTasks', {});
    }

    async saveTask(task: TodoItem): Promise<void> {
        return this.postMessage('saveTask', task);
    }

    async deleteTask(id: string): Promise<void> {
        return this.postMessage('deleteTask', { id });
    }

    async getProjects(): Promise<Project[]> {
        return this.postMessage('getProjects', {});
    }

    async saveProject(project: Project): Promise<void> {
        return this.postMessage('saveProject', project);
    }

    async getSections(): Promise<Section[]> {
        return this.postMessage('getSections', {});
    }

    async saveSection(section: Section): Promise<void> {
        return this.postMessage('saveSection', section);
    }
}

// Detect environment
const isNative = typeof (window as any).webkit !== 'undefined';

export const activeAdapter = isNative ? new NativeIOSAdapter() : new WebAdapter();
