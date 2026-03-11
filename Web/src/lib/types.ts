export interface TodoItem {
    id: string; // UUID
    title: string;
    notes?: string;
    isChecked: boolean;
    priority: number; // 1-4
    isRecurring: boolean;
    recurrenceRule?: RecurrenceRule;
    dueDate?: Date;
    dueTime?: string; // Time of day in HH:MM format (separate from date)
    kanbanOrder: number;
    createdDate: Date;
    projectId?: string;
    sectionId?: string;
    parentId?: string; // For nested tasks
    tags?: string[];
    attachments: string[]; // List of file paths or identifiers
    comments?: Comment[];
    history?: ActionLog[];
    customFields?: CustomField[]; // Project-specific custom fields
    updatedAt: Date; // For sync conflict resolution

    // RESEARCH 3.2: Field-Level Conflict Resolution
    title_modified_at?: Date;
    status_modified_at?: Date;

    // RESEARCH 3.4: Hybrid Logical Clock
    hlc_timestamp?: string;

    // Recurring task: reference to original task
    originalTaskId?: string; // For cloned instances

    // Flying paragraph layout data (positions, sizes, styles)
    _paragraphLayout?: FlyingParagraphLayout[];
    _paragraphConnections?: ParagraphConnection[];
}

export interface FlyingParagraphLayout {
    id: string;
    isMain: boolean;
    x: number;
    y: number;
    width: number;
    height: number;
    fontSize: number;
    fontWeight: string;
    fontFamily: string;
    content?: string; // Content for non-main paragraphs (main paragraph content is in notes)
}

export interface ParagraphConnection {
    id: string;
    fromId: string;
    toId: string;
    fromHandle: 'top' | 'right' | 'bottom' | 'left';
    toHandle: 'top' | 'right' | 'bottom' | 'left';
    // Store exact coordinates for persistent rendering
    fromX?: number;
    fromY?: number;
    toX?: number;
    toY?: number;
}

export interface CustomField {
    id: string;
    name: string;
    type: 'text' | 'number' | 'date' | 'select' | 'checkbox';
    value: string | number | boolean | null;
    options?: string[]; // For select type
    projectId: string; // Custom fields are project-specific
    sortOrder: number;
}

export interface RecurrenceRule {
    frequency: 'daily' | 'weekly' | 'monthly' | 'yearly' | 'weekdays' | 'custom' | 'hourly';
    interval?: number; // For custom intervals (e.g., every 3 days)
    customUnit?: 'hours' | 'days' | 'weeks' | 'months' | 'years';
    daysOfWeek?: number[]; // For multiple days per week (0=Sunday, 6=Saturday)
    dayOfMonth?: number; // For monthly recurrence (1-31)
    endDate?: Date; // Optional end date for recurrence
    time?: string; // Time of day in HH:MM format (e.g., "09:00", "14:30")
}

export interface Comment {
    id: string;
    text: string;
    createdAt: Date;
    author: string; // "User" for now
}

export interface ActionLog {
    id: string; // UUID
    taskId?: string;
    projectId?: string;
    groupId?: string;
    actionType: 'created' | 'completed' | 'uncompleted' | 'deleted' | 'updated' | 'renamed' | 'moved' | 'undo' | 'redo';
    timestamp: Date;
    
    // Display names
    taskName?: string;
    projectName?: string;
    groupName?: string;
    
    // Optional metadata for "Updated"
    fieldChanged?: string;
    oldValue?: any;
    newValue?: any;
    metadata?: {
        priority?: number;
        dueDate?: string;
        projectName?: string;
        [key: string]: any;
    };
}

// Legacy alias for backward compat
export type ChangeLog = ActionLog;

export interface Project {
    id: string;
    name: string;
    color: string;
    viewStyle: 'list' | 'board';
    isFavorite: boolean;
    parentId?: string; // Optional: ID for nesting in Project Groups
    updatedAt: Date;

    // RESEARCH 3.4: Hybrid Logical Clock
    hlc_timestamp?: string;
}

export interface ProjectGroup {
    id: string;
    name: string;
    isCollapsed?: boolean;
    sortOrder: number;
    updatedAt: Date;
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
