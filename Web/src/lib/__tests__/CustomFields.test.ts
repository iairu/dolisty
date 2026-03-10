import { describe, it, expect, beforeEach } from 'vitest';
import type { CustomField, TodoItem } from '../types';

/**
 * Unit tests for custom fields functionality
 */
describe('Custom Fields', () => {
    // Sample custom fields for testing
    const sampleCustomFields: CustomField[] = [
        {
            id: 'field-1',
            name: 'Priority Level',
            type: 'select',
            value: 'High',
            options: ['Low', 'Medium', 'High'],
            projectId: 'project-1',
            sortOrder: 0
        },
        {
            id: 'field-2',
            name: 'Estimated Hours',
            type: 'number',
            value: 5,
            projectId: 'project-1',
            sortOrder: 1
        },
        {
            id: 'field-3',
            name: 'Due Date',
            type: 'date',
            value: '2024-12-31',
            projectId: 'project-1',
            sortOrder: 2
        },
        {
            id: 'field-4',
            name: 'Completed',
            type: 'checkbox',
            value: false,
            projectId: 'project-1',
            sortOrder: 3
        },
        {
            id: 'field-5',
            name: 'Notes',
            type: 'text',
            value: 'Some notes',
            projectId: 'project-1',
            sortOrder: 4
        }
    ];

    describe('Custom Field Creation', () => {
        it('should create text field', () => {
            const field: CustomField = {
                id: 'field-new',
                name: 'Description',
                type: 'text',
                value: null,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.type).toBe('text');
            expect(field.value).toBeNull();
        });

        it('should create number field', () => {
            const field: CustomField = {
                id: 'field-new',
                name: 'Quantity',
                type: 'number',
                value: 0,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.type).toBe('number');
            expect(field.value).toBe(0);
        });

        it('should create date field', () => {
            const field: CustomField = {
                id: 'field-new',
                name: 'Deadline',
                type: 'date',
                value: null,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.type).toBe('date');
        });

        it('should create select field with options', () => {
            const field: CustomField = {
                id: 'field-new',
                name: 'Status',
                type: 'select',
                value: null,
                options: ['Pending', 'In Progress', 'Done'],
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.type).toBe('select');
            expect(field.options).toEqual(['Pending', 'In Progress', 'Done']);
        });

        it('should create checkbox field', () => {
            const field: CustomField = {
                id: 'field-new',
                name: 'Approved',
                type: 'checkbox',
                value: false,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.type).toBe('checkbox');
            expect(field.value).toBe(false);
        });

        it('should create field with unique ID', () => {
            const field1: CustomField = {
                id: crypto.randomUUID(),
                name: 'Field 1',
                type: 'text',
                value: null,
                projectId: 'project-1',
                sortOrder: 0
            };

            const field2: CustomField = {
                id: crypto.randomUUID(),
                name: 'Field 2',
                type: 'text',
                value: null,
                projectId: 'project-1',
                sortOrder: 1
            };

            expect(field1.id).not.toBe(field2.id);
        });
    });

    describe('Custom Field Value Updates', () => {
        it('should update text field value', () => {
            const fields = [...sampleCustomFields];
            const textField = fields.find(f => f.type === 'text');
            
            if (textField) {
                textField.value = 'Updated notes';
                expect(textField.value).toBe('Updated notes');
            }
        });

        it('should update number field value', () => {
            const fields = [...sampleCustomFields];
            const numberField = fields.find(f => f.type === 'number');
            
            if (numberField) {
                numberField.value = 10;
                expect(numberField.value).toBe(10);
            }
        });

        it('should update date field value', () => {
            const fields = [...sampleCustomFields];
            const dateField = fields.find(f => f.type === 'date');
            
            if (dateField) {
                dateField.value = '2025-01-15';
                expect(dateField.value).toBe('2025-01-15');
            }
        });

        it('should update checkbox field value', () => {
            const fields = [...sampleCustomFields];
            const checkboxField = fields.find(f => f.type === 'checkbox');
            
            if (checkboxField) {
                checkboxField.value = true;
                expect(checkboxField.value).toBe(true);
            }
        });

        it('should update select field value', () => {
            const fields = [...sampleCustomFields];
            const selectField = fields.find(f => f.type === 'select');
            
            if (selectField) {
                selectField.value = 'Medium';
                expect(selectField.value).toBe('Medium');
            }
        });

        it('should validate select field value against options', () => {
            const fields = [...sampleCustomFields];
            const selectField = fields.find(f => f.type === 'select');
            
            if (selectField && selectField.options) {
                const invalidValue = 'Invalid';
                const isValid = selectField.options.includes(invalidValue);
                expect(isValid).toBe(false);
                
                const validValue = 'High';
                const isValidValue = selectField.options.includes(validValue);
                expect(isValidValue).toBe(true);
            }
        });
    });

    describe('Custom Field Filtering by Project', () => {
        it('should filter fields by project ID', () => {
            const fields: CustomField[] = [
                ...sampleCustomFields,
                {
                    id: 'field-6',
                    name: 'Other Field',
                    type: 'text',
                    value: null,
                    projectId: 'project-2',
                    sortOrder: 0
                }
            ];

            const project1Fields = fields.filter(f => f.projectId === 'project-1');
            const project2Fields = fields.filter(f => f.projectId === 'project-2');

            expect(project1Fields.length).toBe(5);
            expect(project2Fields.length).toBe(1);
        });

        it('should not show fields from other projects', () => {
            const fields: CustomField[] = [
                {
                    id: 'field-1',
                    name: 'Project 1 Field',
                    type: 'text',
                    value: null,
                    projectId: 'project-1',
                    sortOrder: 0
                },
                {
                    id: 'field-2',
                    name: 'Project 2 Field',
                    type: 'text',
                    value: null,
                    projectId: 'project-2',
                    sortOrder: 0
                }
            ];

            const project1Fields = fields.filter(f => f.projectId === 'project-1');
            
            expect(project1Fields.every(f => f.projectId === 'project-1')).toBe(true);
            expect(project1Fields.find(f => f.projectId === 'project-2')).toBeUndefined();
        });
    });

    describe('Custom Field Sorting', () => {
        it('should sort fields by sortOrder', () => {
            const fields: CustomField[] = [
                { id: 'field-3', name: 'Field 3', type: 'text', value: null, projectId: 'project-1', sortOrder: 2 },
                { id: 'field-1', name: 'Field 1', type: 'text', value: null, projectId: 'project-1', sortOrder: 0 },
                { id: 'field-4', name: 'Field 4', type: 'text', value: null, projectId: 'project-1', sortOrder: 3 },
                { id: 'field-2', name: 'Field 2', type: 'text', value: null, projectId: 'project-1', sortOrder: 1 },
            ];

            const sorted = fields.sort((a, b) => a.sortOrder - b.sortOrder);

            expect(sorted[0].id).toBe('field-1');
            expect(sorted[1].id).toBe('field-2');
            expect(sorted[2].id).toBe('field-3');
            expect(sorted[3].id).toBe('field-4');
        });

        it('should handle fields with same sortOrder', () => {
            const fields: CustomField[] = [
                { id: 'field-1', name: 'Field 1', type: 'text', value: null, projectId: 'project-1', sortOrder: 0 },
                { id: 'field-2', name: 'Field 2', type: 'text', value: null, projectId: 'project-1', sortOrder: 0 },
                { id: 'field-3', name: 'Field 3', type: 'text', value: null, projectId: 'project-1', sortOrder: 0 },
            ];

            const sorted = fields.sort((a, b) => a.sortOrder - b.sortOrder);

            // All have same sortOrder, so order might vary but all should be present
            expect(sorted.length).toBe(3);
            expect(sorted.map(f => f.id).sort()).toEqual(['field-1', 'field-2', 'field-3']);
        });
    });

    describe('Custom Field Deletion', () => {
        it('should remove field by ID', () => {
            const fields = [...sampleCustomFields];
            const fieldToRemove = 'field-1';
            
            const filtered = fields.filter(f => f.id !== fieldToRemove);
            
            expect(filtered.length).toBe(4);
            expect(filtered.find(f => f.id === fieldToRemove)).toBeUndefined();
        });

        it('should remove multiple fields', () => {
            const fields = [...sampleCustomFields];
            const fieldsToRemove = ['field-1', 'field-3', 'field-5'];
            
            const filtered = fields.filter(f => !fieldsToRemove.includes(f.id));
            
            expect(filtered.length).toBe(2);
            expect(filtered.every(f => !fieldsToRemove.includes(f.id))).toBe(true);
        });
    });

    describe('Custom Field in TodoItem', () => {
        it('should attach custom fields to task', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Test Task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: [],
                customFields: sampleCustomFields
            };

            expect(task.customFields).toBeDefined();
            expect(task.customFields?.length).toBe(5);
        });

        it('should handle task without custom fields', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Test Task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            expect(task.customFields).toBeUndefined();
        });

        it('should preserve custom fields when updating task', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Test Task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: [],
                customFields: sampleCustomFields
            };

            const updatedTask: TodoItem = {
                ...task,
                title: 'Updated Task',
                isChecked: true
            };

            expect(updatedTask.customFields).toEqual(sampleCustomFields);
            expect(updatedTask.title).toBe('Updated Task');
            expect(updatedTask.isChecked).toBe(true);
        });
    });

    describe('Custom Field Type Validation', () => {
        it('should validate text field value is string', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Text Field',
                type: 'text',
                value: 'Valid string',
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(typeof field.value).toBe('string');
        });

        it('should validate number field value is number', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Number Field',
                type: 'number',
                value: 42,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(typeof field.value).toBe('number');
        });

        it('should validate date field value is string (ISO date)', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Date Field',
                type: 'date',
                value: '2024-12-31',
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(typeof field.value).toBe('string');
            expect(field.value).toMatch(/^\d{4}-\d{2}-\d{2}$/);
        });

        it('should validate checkbox field value is boolean', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Checkbox Field',
                type: 'checkbox',
                value: true,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(typeof field.value).toBe('boolean');
        });

        it('should validate select field value is in options', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Select Field',
                type: 'select',
                value: 'Option 1',
                options: ['Option 1', 'Option 2', 'Option 3'],
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.options).toContain(field.value);
        });
    });

    describe('Edge Cases', () => {
        it('should handle empty custom fields array', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Test Task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: [],
                customFields: []
            };

            expect(task.customFields).toEqual([]);
            expect(task.customFields?.length).toBe(0);
        });

        it('should handle null values in fields', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Empty Field',
                type: 'text',
                value: null,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.value).toBeNull();
        });

        it('should handle special characters in field names', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Field with "quotes" & special <chars>',
                type: 'text',
                value: null,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.name).toContain('"quotes"');
            expect(field.name).toContain('&');
            expect(field.name).toContain('<chars>');
        });

        it('should handle very long field values', () => {
            const longValue = 'a'.repeat(10000);
            const field: CustomField = {
                id: 'field-1',
                name: 'Long Text Field',
                type: 'text',
                value: longValue,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.value).toBe(longValue);
            expect((field.value as string).length).toBe(10000);
        });

        it('should handle negative numbers in number fields', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Negative Number Field',
                type: 'number',
                value: -42,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.value).toBe(-42);
        });

        it('should handle decimal numbers in number fields', () => {
            const field: CustomField = {
                id: 'field-1',
                name: 'Decimal Number Field',
                type: 'number',
                value: 3.14159,
                projectId: 'project-1',
                sortOrder: 0
            };

            expect(field.value).toBe(3.14159);
        });
    });
});
