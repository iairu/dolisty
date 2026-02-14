export interface TodoItem {
    id: string; // UUID
    title: string;
    notes?: string;
    isChecked: boolean;
    priority: number; // 1-4
    isRecurring: boolean;
    recurrenceRule?: string;
    dueDate?: Date;
    kanbanOrder: number;
    createdDate: Date;
    projectId?: string;
    sectionId?: string;
    parentId?: string; // For nested tasks
    attachments: string[]; // List of file paths or identifiers
}

export interface Project {
    id: string;
    name: string;
    color: string;
    viewStyle: 'list' | 'board';
    isFavorite: boolean;
}

export interface Section {
    id: string;
    name: string;
    projectId: string;
    sortOrder: number;
}
