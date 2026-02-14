import type { TodoItem, Project, Section, Comment } from '../lib/types';

export interface DataAdapter {
    getTasks(): Promise<TodoItem[]>;
    saveTask(task: TodoItem): Promise<void>;
    deleteTask(id: string): Promise<void>;

    getProjects(): Promise<Project[]>;
    saveProject(project: Project): Promise<void>;

    getSections(): Promise<Section[]>;
    saveSection(section: Section): Promise<void>;

    saveAttachment(file: File): Promise<string>; // Returns path/ID
    getAttachment(id: string): Promise<string | null>; // Returns Base64 or URL

    addComment(taskId: string, comment: string): Promise<Comment>;
}

class WebAdapter implements DataAdapter {
    private readonly TASKS_KEY = 'todolist_tasks_v1';
    private readonly PROJECTS_KEY = 'todolist_projects_v1';
    private readonly SECTIONS_KEY = 'todolist_sections_v1';
    private debugDelay = 0; // Simulate network latency

    async getTasks(): Promise<TodoItem[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.TASKS_KEY);
        // Default tasks if empty? Nah, just empty array
        return json ? JSON.parse(json) : [];
    }

    async saveTask(task: TodoItem): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const tasks = await this.getTasks();
        const index = tasks.findIndex(t => t.id === task.id);

        task.updatedAt = new Date(); // Update timestamp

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
                updatedAt: new Date()
            }];
        }
        return JSON.parse(json);
    }

    async saveProject(project: Project): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const projects = await this.getProjects();
        const index = projects.findIndex(p => p.id === project.id);

        project.updatedAt = new Date();

        if (index >= 0) {
            projects[index] = project;
        } else {
            projects.push(project);
        }
        localStorage.setItem(this.PROJECTS_KEY, JSON.stringify(projects));
    }

    async getSections(): Promise<Section[]> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const json = localStorage.getItem(this.SECTIONS_KEY);
        return json ? JSON.parse(json) : [];
    }

    async saveSection(section: Section): Promise<void> {
        await new Promise(r => setTimeout(r, this.debugDelay));
        const sections = await this.getSections();
        const index = sections.findIndex(s => s.id === section.id);

        section.updatedAt = new Date();

        if (index >= 0) {
            sections[index] = section;
        } else {
            sections.push(section);
        }
        localStorage.setItem(this.SECTIONS_KEY, JSON.stringify(sections));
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

        await this.saveTask(task);
        return newComment;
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

    async saveAttachment(file: File): Promise<string> {
        // We'll need to convert File to Base64 to send over bridge, or handle natively?
        // Bridge usually handles strings.
        return new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = async () => {
                const base64 = reader.result as string;
                // Remove data URL prefix for native?
                // const content = base64.split(',')[1]; 
                // actually native might want full data url or raw bytes. 
                // sending as is for now.
                const result = await this.postMessage('saveAttachment', {
                    name: file.name,
                    type: file.type,
                    data: base64
                });
                resolve(result); // Should return ID/Path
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
}

// Detect environment
const isNative = typeof (window as any).webkit !== 'undefined';

export const activeAdapter = isNative ? new NativeIOSAdapter() : new WebAdapter();
