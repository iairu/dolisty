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
    comments?: Comment[];
    history?: ActionLog[];
    updatedAt: Date; // For sync conflict resolution

    // RESEARCH 3.2: Field-Level Conflict Resolution
    title_modified_at?: Date;
    status_modified_at?: Date;

    // RESEARCH 3.4: Hybrid Logical Clock
    hlc_timestamp?: string;
}

export interface Comment {
    id: string;
    text: string;
    createdAt: Date;
    author: string; // "User" for now
}

export interface ActionLog {
    id: string; // UUID
    taskId: string;
    actionType: 'created' | 'completed' | 'uncompleted' | 'deleted' | 'updated';
    timestamp: Date;
    projectId?: string;

    // Optional metadata for "Updated"
    fieldChanged?: string;
    oldValue?: any;
    newValue?: any;
}

// Legacy alias for backward compat
export type ChangeLog = ActionLog;

export interface Project {
    id: string;
    name: string;
    color: string;
    viewStyle: 'list' | 'board';
    isFavorite: boolean;
    updatedAt: Date;

    // RESEARCH 3.4: Hybrid Logical Clock
    hlc_timestamp?: string;
}

export interface Section {
    id: string;
    name: string;
    projectId: string;
    sortOrder: number;
    updatedAt: Date;

    // RESEARCH 3.4: Hybrid Logical Clock
    hlc_timestamp?: string;
}
