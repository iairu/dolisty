<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem, Project, RecurrenceRule, CustomField } from '../../lib/types';
  import { activeAdapter } from '../../services/Adapter';
  import DatePicker from './DatePicker.svelte';
  import CommentThread from './CommentThread.svelte';
  import ShortcutHint from '../UI/ShortcutHint.svelte';
  import { RecurrenceService } from '../../lib/RecurrenceService';

  let isDatePickerOpen = $state(false);

  let { 
      task, 
      subtasks = [], 
      projects = [],
      onsave,
      oncreateSubtask,
      ontoggleSubtask,
      onclose
  } = $props<{ 
      task: TodoItem, 
      subtasks: TodoItem[],
      projects: Project[],
      onsave: (updatedTask: TodoItem) => void,
      oncreateSubtask: (detail: { parentId: string, title: string }) => void,
      ontoggleSubtask: (sub: TodoItem) => void,
      onclose: () => void
  }>();

  // Local state for editing
  // svelte-ignore state_referenced_locally
  let title = $state(task.title);
  // svelte-ignore state_referenced_locally
  let notes = $state(task.notes || '');
  // svelte-ignore state_referenced_locally
  let priority = $state(task.priority);
  // svelte-ignore state_referenced_locally
  let dueDateStr = $state(task.dueDate ? new Date(task.dueDate).toISOString().split('T')[0] : '');
  // svelte-ignore state_referenced_locally
  let projectId = $state(task.projectId || 'inbox');
  // svelte-ignore state_referenced_locally
  let attachments = $state(task.attachments || []);
  // svelte-ignore state_referenced_locally
  let tags = $state<string[]>(task.tags || []);
  let newTagInput = $state('');
  
  // Recurrence state
  // svelte-ignore state_referenced_locally
  let isRecurring = $state(task.isRecurring || false);
  // svelte-ignore state_referenced_locally
  let recurrenceRule = $state(task.recurrenceRule ? { ...task.recurrenceRule } : null);
  let isRecurrenceDropdownOpen = $state(false);
  let isEndDateOpen = $state(false);
  // svelte-ignore state_referenced_locally
  let endDateStr = $state(task.recurrenceRule?.endDate ? new Date(task.recurrenceRule.endDate).toISOString().split('T')[0] : '');
  
  // Custom interval state
  let customIntervalInput = $state(task.recurrenceRule?.frequency === 'custom' && task.recurrenceRule.interval ? task.recurrenceRule.interval.toString() : '3');
  let customUnitInput = $state<'days' | 'weeks' | 'months' | 'years'>(task.recurrenceRule?.frequency === 'custom' ? (task.recurrenceRule.customUnit || 'days') : 'days');
  let isCustomIntervalOpen = $state(false);

  // Day of week checkboxes state
  let isDaySelectorOpen = $state(false);
  // svelte-ignore state_referenced_locally
  let selectedDays = $state<number[]>(task.recurrenceRule?.frequency === 'weekly' && task.recurrenceRule.daysOfWeek ? [...task.recurrenceRule.daysOfWeek] : []);

  // Time of day state
  // svelte-ignore state_referenced_locally
  let timeStr = $state(task.dueTime || '');

  // Custom fields state
  // svelte-ignore state_referenced_locally
  let customFields = $state<CustomField[]>(task.customFields ? [...task.customFields] : []);
  let isAddingCustomField = $state(false);
  let newFieldName = $state('');
  let newFieldType = $state<'text' | 'number' | 'date' | 'select' | 'checkbox'>('text');

  let newSubtaskTitle = $state('');

  function addCustomField() {
      if (!newFieldName.trim() || !task.projectId) return;
      const newField: CustomField = {
          id: crypto.randomUUID(),
          name: newFieldName.trim(),
          type: newFieldType,
          value: newFieldType === 'checkbox' ? false : null,
          projectId: task.projectId,
          sortOrder: customFields.length
      };
      customFields = [...customFields, newField];
      newFieldName = '';
      isAddingCustomField = false;
  }

  function updateCustomFieldValue(fieldId: string, value: any) {
      customFields = customFields.map(f => 
          f.id === fieldId ? { ...f, value } : f
      );
  }

  function removeCustomField(fieldId: string) {
      customFields = customFields.filter(f => f.id !== fieldId);
  }

  function toggleDay(day: number) {
      const index = selectedDays.indexOf(day);
      if (index > -1) {
          selectedDays = selectedDays.filter(d => d !== day);
      } else {
          selectedDays = [...selectedDays, day].sort();
      }
      
      // Update recurrence rule if we have selected days
      if (selectedDays.length > 0) {
          isRecurring = true;
          recurrenceRule = { frequency: 'weekly', daysOfWeek: selectedDays };
      }
  }
  
  function applySelectedDays() {
      if (selectedDays.length > 0) {
          isRecurring = true;
          recurrenceRule = { frequency: 'weekly', daysOfWeek: selectedDays };
      } else {
          // If no days selected, unset recurrence
          isRecurring = false;
          recurrenceRule = null;
      }
      isDaySelectorOpen = false;
  }
  
  function save() {
      // Auto-set due date for recurring tasks if not already set
      let finalDueDateStr = dueDateStr;
      if (isRecurring && !dueDateStr) {
          // Set default due date based on recurrence type
          const today = new Date();
          if (recurrenceRule?.frequency === 'weekdays') {
              // For weekdays, set to today if weekday, otherwise next weekday
              const day = today.getDay();
              if (day === 0) { // Sunday
                  today.setDate(today.getDate() + 1);
              } else if (day === 6) { // Saturday
                  today.setDate(today.getDate() + 2);
              }
          } else if (recurrenceRule?.frequency === 'weekly' && recurrenceRule.daysOfWeek) {
              // For specific days, set to next occurrence
              const currentDay = today.getDay();
              const selectedDay = recurrenceRule.daysOfWeek[0];
              let daysToAdd = selectedDay - currentDay;
              if (daysToAdd <= 0) daysToAdd += 7;
              today.setDate(today.getDate() + daysToAdd);
          } else if (recurrenceRule?.frequency === 'hourly' || (recurrenceRule?.frequency === 'custom' && recurrenceRule.customUnit === 'hours')) {
              // For hourly, set to current hour
              finalDueDateStr = today.toISOString().split('T')[0];
          } else {
              // Default: set to today
          }
          finalDueDateStr = today.toISOString().split('T')[0];
      }

      const updatedTask: TodoItem = {
          ...task,
          title,
          notes,
          priority,
          projectId: projectId === 'inbox' ? undefined : projectId,
          dueDate: finalDueDateStr ? new Date(finalDueDateStr) : undefined,
          dueTime: timeStr || undefined,
          attachments,
          tags,
          isRecurring,
          customFields: customFields.length > 0 ? customFields : undefined,
          recurrenceRule: isRecurring ? {
              ...recurrenceRule,
              time: timeStr || undefined,
              endDate: endDateStr ? new Date(endDateStr) : undefined
          } : undefined,
          updatedAt: new Date()
      };
      onsave(updatedTask);
      onclose(); // Close after saving
  }

  function addTag() {
      const t = newTagInput.trim().toLowerCase().replace(/[^a-z0-9_-]/g, '');
      if (t && !tags.includes(t)) tags = [...tags, t];
      newTagInput = '';
  }

  function removeTag(tag: string) {
      tags = tags.filter(t => t !== tag);
  }

  function addSubtask() {
      if (!newSubtaskTitle.trim()) return;
      oncreateSubtask({ parentId: task.id, title: newSubtaskTitle });
      newSubtaskTitle = '';
  }

  function getRecurrenceDescription(rule: RecurrenceRule | null): string {
      if (!rule) return 'Does not repeat';
      return RecurrenceService.getRecurrenceDescription(rule);
  }

  async function handleFileUpload(e: Event) {
      const input = e.target as HTMLInputElement;
      if (!input.files || input.files.length === 0) return;
      
      const file = input.files[0];
      try {
          const id = await activeAdapter.saveAttachment(file);
          attachments = [...attachments, id];
      } catch (err) {
          console.error("Upload failed", err);
          alert("Upload failed");
      }
  }
</script>

<svelte:window onkeydown={(e) => {
    if (e.key === 'Escape' && !isDatePickerOpen) {
        onclose();
    }
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
        save();
    }
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    
    if (e.key.toLowerCase() === 'd') {
        isDatePickerOpen = true;
    }
    if (e.key.toLowerCase() === 'p') {
        document.getElementById('priority')?.focus();
    }
    if (e.key.toLowerCase() === 's') {
        document.getElementById('new-subtask-input')?.focus();
    }
    if (e.key.toLowerCase() === 't') {
        document.getElementById('tag-input')?.focus();
    }
    if (e.key.toLowerCase() === 'a') {
        document.querySelector<HTMLInputElement>('input[type="file"]')?.click();
    }
}} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div 
    class="modal-backdrop"
    role="button"
    tabindex="0"
    onclick={onclose}
    aria-label="Close modal"
>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div 
        class="modal-container"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
    >
        <div class="modal-header">
             <input type="text" class="title-input" bind:value={title} placeholder="Task Name" />
             <button class="close-btn" onclick={onclose}>&times;</button>
        </div>
        
        <div class="modal-body">
            <!-- Left Column: Meat -->
            <div class="modal-main">
                 <textarea class="notes-input" bind:value={notes} placeholder="Description"></textarea>
                 
                 <!-- Subtasks Section -->
                 <div class="section">
                     <div class="section-header">Sub-tasks</div>
                     <ul class="subtask-list">
                         {#each subtasks as sub (sub.id)}
                             <li class="subtask-item" onclick={() => ontoggleSubtask(sub)} style="cursor:pointer">
                                 <div class="circle" class:checked={sub.isChecked}>
                                     {#if sub.isChecked}<span class="checkmark">✓</span>{/if}
                                 </div>
                                 <span class:checked={sub.isChecked}>{sub.title}</span>
                             </li>
                         {/each}
                     </ul>
                     <div class="add-subtask-row">
                         <input 
                            type="text" 
                            bind:value={newSubtaskTitle} 
                            placeholder="Add sub-task" id="new-subtask-input" 
                            onkeydown={(e) => e.key === 'Enter' && addSubtask()}
                         />
                         <button onclick={addSubtask} class="add-btn">Add <ShortcutHint key="S" /></button>
                     </div>
                 </div>

                  <!-- Comments Section -->
                  <div class="section">
                       <CommentThread
                           comments={task.comments ?? []}
                           taskId={task.id}
                           onaddComment={async (detail: { taskId: string, text: string }) => {
                               const c = await activeAdapter.addComment(detail.taskId, detail.text);
                               task = { ...task, comments: [...(task.comments ?? []), c] };
                               window.dispatchEvent(new Event('taskToggled')); // Refresh views if needed
                           }}
                       />
                  </div>
            </div>

            <!-- Right Column: Metadata Sidebar -->
            <div class="modal-sidebar">
                 <div class="form-group">
                     <label for="project">Project</label>
                     <select id="project" bind:value={projectId}>
                         <option value="inbox">Inbox</option>
                         {#each projects.filter(p => p.id !== 'inbox' && p.name.toLowerCase() !== 'inbox') as p}
                             <option value={p.id}>{p.name}</option>
                         {/each}
                     </select>
                 </div>
                 
                 <div class="form-group date-group">
                     <label for="due-date-btn">Due Date <ShortcutHint key="D" /></label>
                     <button id="due-date-btn" class="date-trigger" onclick={() => isDatePickerOpen = true}>
                         {dueDateStr ? new Date(dueDateStr).toLocaleDateString() : 'Add Due Date'}
                     </button>
                     <DatePicker
                         value={dueDateStr}
                         isOpen={isDatePickerOpen}
                         onselect={(e) => { dueDateStr = e.detail.date; isDatePickerOpen = false; }}
                         onclose={() => isDatePickerOpen = false}
                     />
                 </div>

                 <div class="form-group">
                     <label for="time-input">Time</label>
                     <div class="time-input-row">
                         <input
                             id="time-input"
                             type="time"
                             bind:value={timeStr}
                             class="time-input"
                             step="60"
                         />
                         {#if timeStr}
                             <button class="btn-icon" onclick={() => { timeStr = ''; }} aria-label="Clear time" title="Clear time">
                                 <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                     <line x1="18" y1="6" x2="6" y2="18"></line>
                                     <line x1="6" y1="6" x2="18" y2="18"></line>
                                 </svg>
                             </button>
                         {/if}
                     </div>
                 </div>

                 <div class="form-group">
                     <label for="priority">Priority <ShortcutHint key="P" /></label>
                     <select id="priority" bind:value={priority}>
                         <option value={1}>Priority 1</option>
                         <option value={2}>Priority 2</option>
                         <option value={3}>Priority 3</option>
                         <option value={4}>Priority 4</option>
                     </select>
                 </div>

                 <!-- Recurrence Section -->
                 <div class="form-group">
                     <label for="recurrence">Repeat</label>
                     <div class="recurrence-selector">
                         <button class="recurrence-toggle" onclick={() => isRecurrenceDropdownOpen = !isRecurrenceDropdownOpen}>
                             {#if isRecurring && recurrenceRule}
                                 🔁 {getRecurrenceDescription(recurrenceRule)}
                             {:else}
                                 Does not repeat
                             {/if}
                             <span class="dropdown-arrow">{isRecurrenceDropdownOpen ? '▲' : '▼'}</span>
                         </button>
                         {#if isRecurrenceDropdownOpen}
                             <div class="recurrence-dropdown">
                                 <button 
                                     class="recurrence-option" 
                                     class:selected={!isRecurring}
                                     onclick={() => { isRecurring = false; isRecurrenceDropdownOpen = false; }}
                                 >
                                     Does not repeat
                                 </button>
                                 <button 
                                     class="recurrence-option" 
                                     class:selected={isRecurring && recurrenceRule?.frequency === 'daily'}
                                     onclick={() => { 
                                         isRecurring = true; 
                                         recurrenceRule = { frequency: 'daily', interval: 1 }; 
                                         isRecurrenceDropdownOpen = false; 
                                     }}
                                 >
                                     📅 Daily
                                 </button>
                                 <button 
                                     class="recurrence-option" 
                                     class:selected={isRecurring && recurrenceRule?.frequency === 'weekdays'}
                                     onclick={() => { 
                                         isRecurring = true; 
                                         recurrenceRule = { frequency: 'weekdays' }; 
                                         isRecurrenceDropdownOpen = false; 
                                     }}
                                 >
                                     📅 Weekdays (Mon-Fri)
                                 </button>
                                 <button 
                                     class="recurrence-option" 
                                     class:selected={isRecurring && recurrenceRule?.frequency === 'weekly'}
                                     onclick={() => { 
                                         isRecurring = true; 
                                         recurrenceRule = { frequency: 'weekly', interval: 1 }; 
                                         isRecurrenceDropdownOpen = false; 
                                     }}
                                 >
                                     📅 Weekly
                                 </button>
                                 <button 
                                     class="recurrence-option" 
                                     class:selected={isRecurring && recurrenceRule?.frequency === 'monthly'}
                                     onclick={() => { 
                                         isRecurring = true; 
                                         recurrenceRule = { frequency: 'monthly', interval: 1 }; 
                                         isRecurrenceDropdownOpen = false; 
                                     }}
                                 >
                                     📅 Monthly
                                 </button>
                                 <button
                                     class="recurrence-option"
                                     class:selected={isRecurring && recurrenceRule?.frequency === 'yearly'}
                                     onclick={() => {
                                         isRecurring = true;
                                         recurrenceRule = { frequency: 'yearly', interval: 1 };
                                         isRecurrenceDropdownOpen = false;
                                     }}
                                 >
                                     📅 Yearly
                                 </button>
                                 <div class="recurrence-divider"></div>
                                 <button
                                     class="recurrence-option"
                                     onclick={() => {
                                         isDaySelectorOpen = !isDaySelectorOpen;
                                         isCustomIntervalOpen = false;
                                         isEndDateOpen = false;
                                     }}
                                 >
                                     📅 Specific days
                                     <span class="dropdown-arrow">{isDaySelectorOpen ? '▲' : '▼'}</span>
                                 </button>
                                 {#if isDaySelectorOpen}
                                     <div class="day-selector-editor">
                                         <div class="day-checkboxes">
                                             {#each ['S', 'M', 'T', 'W', 'T', 'F', 'S'] as dayLabel, index}
                                                 <label class="day-checkbox" class:selected={selectedDays.includes(index)}>
                                                     <input
                                                         type="checkbox"
                                                         checked={selectedDays.includes(index)}
                                                         onchange={() => toggleDay(index)}
                                                     />
                                                     <span class="day-label">{dayLabel}</span>
                                                     <span class="day-full-name">{['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'][index]}</span>
                                                 </label>
                                             {/each}
                                         </div>
                                         <div class="day-selector-actions">
                                             <button class="btn small primary" onclick={applySelectedDays}>Apply</button>
                                             <button class="btn small secondary" onclick={() => { isDaySelectorOpen = false; }}>Cancel</button>
                                         </div>
                                     </div>
                                 {/if}
                                 <div class="recurrence-divider"></div>
                                 <button
                                     class="recurrence-option"
                                     onclick={() => {
                                         isCustomIntervalOpen = !isCustomIntervalOpen;
                                         isDaySelectorOpen = false;
                                         isEndDateOpen = false;
                                     }}
                                 >
                                     🔢 Every N days/weeks
                                     <span class="dropdown-arrow">{isCustomIntervalOpen ? '▲' : '▼'}</span>
                                 </button>
                                 {#if isCustomIntervalOpen}
                                     <div class="custom-interval-editor">
                                         <div class="interval-inputs">
                                             <input 
                                                 type="number" 
                                                 bind:value={customIntervalInput}
                                                 min="1"
                                                 max="365"
                                                 class="interval-number-input"
                                             />
                                             <select bind:value={customUnitInput} class="interval-unit-select">
                                                 <option value="days">Days</option>
                                                 <option value="weeks">Weeks</option>
                                                 <option value="months">Months</option>
                                                 <option value="years">Years</option>
                                             </select>
                                         </div>
                                         <div class="interval-actions">
                                             <button class="btn small primary" onclick={() => { 
                                                 isRecurring = true; 
                                                 recurrenceRule = { 
                                                     frequency: 'custom', 
                                                     interval: parseInt(customIntervalInput) || 1, 
                                                     customUnit: customUnitInput 
                                                 }; 
                                                 isCustomIntervalOpen = false; 
                                                 isRecurrenceDropdownOpen = false;
                                             }}>Apply</button>
                                             <button class="btn small secondary" onclick={() => { isCustomIntervalOpen = false; }}>Cancel</button>
                                         </div>
                                     </div>
                                 {/if}
                                 <div class="recurrence-divider"></div>
                                 <button 
                                     class="recurrence-option" 
                                     onclick={() => { isEndDateOpen = !isEndDateOpen; isCustomIntervalOpen = false; }}
                                 >
                                     {endDateStr ? '✏️ Edit end date' : '🛑 Set end date'}
                                     <span class="dropdown-arrow">{isEndDateOpen ? '▲' : '▼'}</span>
                                 </button>
                                 {#if isEndDateOpen}
                                     <div class="end-date-editor">
                                         <input 
                                             type="date" 
                                             bind:value={endDateStr}
                                             min={new Date().toISOString().split('T')[0]}
                                             class="end-date-input"
                                         />
                                         <div class="end-date-actions">
                                             <button class="btn small primary" onclick={() => { isEndDateOpen = false; }}>Done</button>
                                             {#if endDateStr}
                                                 <button class="btn small secondary" onclick={() => { endDateStr = ''; isEndDateOpen = false; }}>Clear</button>
                                             {/if}
                                         </div>
                                     </div>
                                 {/if}
                             </div>
                         {/if}
                     </div>
                 </div>

                 <!-- Tags Section -->
                 <div class="form-group">
                     <label for="tag-input">Tags <ShortcutHint key="T" /></label>
                     <div class="tags-editor">
                         {#each tags as tag}
                             <span class="tag-pill">
                                 @{tag}
                                 <button class="plain-btn tag-remove" onclick={() => removeTag(tag)} aria-label="Remove tag">
                                     ×
                                 </button>
                             </span>
                         {/each}
                         <input
                             id="tag-input"
                             type="text"
                             class="tag-input"
                             bind:value={newTagInput}
                             placeholder="Add tag…"
                             onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addTag(); } }}
                         />
                     </div>
                 </div>

                 <!-- Custom Fields Section -->
                 {#if task.projectId}
                 <div class="section custom-fields-section">
                     <div class="section-header-row">
                         <span class="form-label">Custom Fields</span>
                         <button class="btn-icon small" onclick={() => isAddingCustomField = !isAddingCustomField} title="Add custom field">
                             <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                 <line x1="12" y1="5" x2="12" y2="19"></line>
                                 <line x1="5" y1="12" x2="19" y2="12"></line>
                             </svg>
                         </button>
                     </div>
                     
                     {#if isAddingCustomField}
                         <div class="add-custom-field-form">
                             <input 
                                 type="text" 
                                 bind:value={newFieldName} 
                                 placeholder="Field name" 
                                 class="custom-field-input"
                             />
                             <select bind:value={newFieldType} class="custom-field-select">
                                 <option value="text">Text</option>
                                 <option value="number">Number</option>
                                 <option value="date">Date</option>
                                 <option value="select">Select</option>
                                 <option value="checkbox">Checkbox</option>
                             </select>
                             <div class="custom-field-actions">
                                 <button class="btn small primary" onclick={addCustomField}>Add</button>
                                 <button class="btn small secondary" onclick={() => { isAddingCustomField = false; newFieldName = ''; }}>Cancel</button>
                             </div>
                         </div>
                     {/if}

                     {#if customFields.length > 0}
                         <div class="custom-fields-list">
                             {#each customFields as field (field.id)}
                                 <div class="custom-field-item">
                                     <label class="custom-field-label">{field.name}</label>
                                     {#if field.type === 'text'}
                                         <input 
                                             type="text" 
                                             value={field.value as string || ''} 
                                             oninput={(e) => updateCustomFieldValue(field.id, e.currentTarget.value)}
                                             class="custom-field-input"
                                         />
                                     {:else if field.type === 'number'}
                                         <input 
                                             type="number" 
                                             value={field.value as number || ''} 
                                             oninput={(e) => updateCustomFieldValue(field.id, parseFloat(e.currentTarget.value) || 0)}
                                             class="custom-field-input"
                                         />
                                     {:else if field.type === 'date'}
                                         <input 
                                             type="date" 
                                             value={field.value ? new Date(field.value as string).toISOString().split('T')[0] : ''} 
                                             onchange={(e) => updateCustomFieldValue(field.id, e.currentTarget.value)}
                                             class="custom-field-input"
                                         />
                                     {:else if field.type === 'checkbox'}
                                         <label class="checkbox-label">
                                             <input 
                                                 type="checkbox" 
                                                 checked={field.value as boolean || false} 
                                                 onchange={(e) => updateCustomFieldValue(field.id, e.currentTarget.checked)}
                                             />
                                             <span>{field.name}</span>
                                         </label>
                                     {:else if field.type === 'select' && field.options}
                                         <select 
                                             value={field.value as string || ''} 
                                             onchange={(e) => updateCustomFieldValue(field.id, e.currentTarget.value)}
                                             class="custom-field-select"
                                         >
                                             {#each field.options as option}
                                                 <option value={option}>{option}</option>
                                             {/each}
                                         </select>
                                     {/if}
                                     <button 
                                         class="btn-icon small remove-field-btn" 
                                         onclick={() => removeCustomField(field.id)}
                                         title="Remove field"
                                     >
                                         <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                             <line x1="18" y1="6" x2="6" y2="18"></line>
                                             <line x1="6" y1="6" x2="18" y2="18"></line>
                                         </svg>
                                     </button>
                                 </div>
                             {/each}
                         </div>
                     {:else if !isAddingCustomField}
                         <p class="no-custom-fields">No custom fields for this project. Click + to add one.</p>
                     {/if}
                 </div>
                 {/if}

                 <!-- Attachments Section -->
                 <div class="section attachments-section">
                     <span class="form-label">Attachments</span>
                     <ul class="attachment-list">
                         {#each attachments as attId}
                             <li class="attachment-item">
                                 📎 {attId.substring(0,8)}
                             </li>
                         {/each}
                     </ul>
                     <div class="file-upload">
                         <label class="btn secondary small">
                             <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48"></path></svg>
                             Add File <ShortcutHint key="A" />
                             <input type="file" onchange={handleFileUpload} style="display: none;" />
                         </label>
                     </div>
                 </div>
            </div>
        </div>
        
        <div class="modal-footer">
            <button class="btn secondary" onclick={onclose}>Cancel <ShortcutHint key="Esc" /></button>
            <button class="btn primary" onclick={save}>Save <ShortcutHint key="⌘ Enter" /></button>
        </div>
    </div>
</div>

<style>
    .modal-backdrop {
        position: fixed;
        top: 0; left: 0; right: 0; bottom: 0;
        background: rgba(0,0,0,0.5);
        display: flex;
        justify-content: center;
        align-items: flex-start;
        padding-top: 5vh;
        z-index: 2000;
        backdrop-filter: blur(2px);
    }
    
    .modal-container {
        width: 100%;
        max-width: 800px;
        max-height: 90vh;
        background: var(--color-bg-base);
        border-radius: var(--border-radius-base);
        box-shadow: var(--shadow-modal);
        display: flex;
        flex-direction: column;
        overflow: hidden;
        animation: scaleIn 0.2s ease-out;
    }

    :root[data-theme="retro98"] .modal-container {
        border: var(--border-outset);
    }
    
    .modal-header {
        padding: 16px 24px;
        display: flex;
        gap: 16px;
        border-bottom: 1px solid var(--color-divider);
        align-items: center;
        background: var(--color-bg-base);
        z-index: 2;
    }
    
    .title-input {
        flex: 1;
        font-size: 20px;
        border: 1px solid transparent;
        border-radius: 4px;
        padding: 4px 8px;
        background: transparent;
        color: var(--color-text-primary);
        font-weight: 700;
        transition: border-color 0.2s, background-color 0.2s;
    }
    .title-input:focus { 
        outline: none;
        border-color: var(--color-border);
        background-color: var(--color-bg-hover);
    }
    
    .close-btn {
        background: var(--color-bg-hover);
        background: transparent;
        border: var(--button-border);
        font-size: 20px;
        cursor: pointer;
        padding: 4px 10px;
        color: var(--color-text-secondary);
        border-radius: var(--button-radius);
        display: flex;
        align-items: center;
        gap: 4px;
        transition: all 0.15s;
    }
    .close-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }
    
    :root[data-theme="retro98"] .close-btn {
        border: var(--border-outset);
        border-radius: 0;
        background: #c0c0c0;
        color: black;
        width: 18px;
        height: 18px;
        font-size: 14px;
        justify-content: center;
        padding: 0;
        font-weight: bold;
    }
    :root[data-theme="retro98"] .close-btn:active {
        border: var(--border-inset);
    }
    
    .modal-body {
        padding: 24px;
        display: grid;
        grid-template-columns: 2fr 1fr;
        gap: 32px;
        overflow-y: auto;
    }

    @media (max-width: 768px) {
        .modal-body {
            grid-template-columns: 1fr;
            padding: 16px;
        }
    }
    
    .modal-main {
        display: flex;
        flex-direction: column;
        gap: 24px;
    }

    .modal-sidebar {
        display: flex;
        flex-direction: column;
        gap: 20px;
        background: var(--color-bg-sidebar);
        padding: 16px;
        border-radius: var(--button-radius);
        border: var(--button-border);
    }
    
    :root[data-theme="retro98"] .modal-sidebar {
        border: var(--border-inset);
    }
    
    .notes-input {
        width: 100%;
        min-height: 120px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        padding: 12px;
        font-family: inherit;
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        resize: vertical;
        font-size: 14px;
        line-height: 1.5;
        transition: border-color 0.2s, background-color 0.2s;
        box-shadow: none;
    }
    .notes-input:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }
    
    .form-group {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }
    
    .form-group label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }
    
    .form-group.date-group {
        position: relative;
    }

    .date-trigger {
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
        text-align: left;
        width: 100%;
        transition: border-color 0.2s;
    }
    
    :root[data-theme="retro98"] .date-trigger {
        border: var(--border-inset);
        background: white;
    }

    .date-trigger:hover {
        border-color: var(--color-text-secondary);
    }

    .time-input {
        width: 100%;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
        transition: border-color 0.2s;
    }

    .time-input:hover {
        border-color: var(--color-text-secondary);
    }

    .time-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .time-input-row {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .time-input {
        flex: 1;
    }

    .btn-icon {
        background: transparent;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        padding: 6px;
        cursor: pointer;
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
        flex-shrink: 0;
    }

    .btn-icon:hover {
        background: var(--color-bg-hover);
        border-color: var(--color-priority-1);
        color: var(--color-priority-1);
    }

    select {
        padding: 3px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
    }
    select:hover {
        border-color: var(--color-text-secondary);
    }
    
    .modal-footer {
        padding: 16px 24px;
        border-top: 1px solid var(--color-divider);
        display: flex;
        justify-content: flex-end;
        gap: 12px;
        background: var(--color-bg-base);
    }
    
    .btn {
        padding: 8px 16px;
        border-radius: var(--button-radius);
        cursor: pointer;
        font-weight: 600;
        font-size: 13px;
        border: var(--button-border);
        background: var(--button-bg);
        color: var(--button-text);
        transition: all 0.2s;
        display: inline-flex;
        align-items: center;
        gap: 6px;
    }
    
    .btn.secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        border-color: var(--color-border);
    }
    .btn.secondary:hover {
        opacity: 0.8;
    }
    
    .btn.primary {
        background: var(--color-priority-1);
        color: white;
    }
    .btn.primary:hover {
        filter: brightness(0.9);
    }

    .section {
        display: flex;
        flex-direction: column;
        gap: 12px;
    }
    .section-header {
        font-size: 16px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .section-header-row {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    /* Custom Fields */
    .custom-fields-section {
        border-top: 1px solid var(--color-divider);
        padding-top: 12px;
    }

    .add-custom-field-form {
        display: flex;
        flex-wrap: wrap;
        gap: 8px;
        margin-bottom: 12px;
    }

    .custom-field-input {
        flex: 1;
        min-width: 150px;
        padding: 6px 10px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
    }

    .custom-field-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .custom-field-select {
        padding: 6px 10px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        cursor: pointer;
    }

    .custom-field-actions {
        display: flex;
        gap: 8px;
        width: 100%;
    }

    .custom-fields-list {
        display: flex;
        flex-direction: column;
        gap: 10px;
    }

    .custom-field-item {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 8px;
        background: var(--color-bg-sidebar);
        border-radius: 6px;
        border: 1px solid var(--color-border);
    }

    .custom-field-label {
        font-size: var(--font-size-sm);
        font-weight: 500;
        color: var(--color-text-secondary);
        min-width: 100px;
    }

    .custom-field-item .custom-field-input,
    .custom-field-item .custom-field-select {
        flex: 1;
    }

    .checkbox-label {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: var(--font-size-sm);
        cursor: pointer;
    }

    .remove-field-btn {
        margin-left: auto;
        color: var(--color-text-secondary);
    }

    .remove-field-btn:hover {
        color: var(--color-priority-1);
    }

    .no-custom-fields {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
        font-style: italic;
    }

    .subtask-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .subtask-item {
        display: flex;
        align-items: center;
        gap: 12px;
        font-size: 14px;
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-base);
    }
    :root[data-theme="retro98"] .subtask-item {
        border: var(--border-inset);
    }
    .circle {
        width: 16px; height: 16px;
        border: 1px solid var(--color-text-secondary);
        border-radius: 50%;
        cursor: pointer;
        transition: all 0.2s;
    }
    .circle.checked { 
        background: var(--color-text-secondary); 
    }
    .subtask-item span.checked { 
        text-decoration: line-through; 
        color: var(--color-text-secondary); 
    }

    .add-subtask-row {
        display: flex;
        gap: 8px;
    }
    .add-subtask-row input {
        flex: 1;
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        font-size: 14px;
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] .add-subtask-row input {
        border: var(--border-inset);
    }
    .add-subtask-row input:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }
    .add-btn {
        padding: 0 16px;
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-weight: 600;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        cursor: pointer;
    }

    .attachments-section label {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .attachment-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .attachment-item {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 13px;
        color: var(--color-text-primary);
        padding: 6px 10px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 4px;
    }
    
    .btn.small {
        font-size: 12px;
        padding: 6px 12px;
        width: 100%;
        justify-content: center;
    }

    /* ── Tags editor ──────────────────────────────────────────────────────── */
    .tags-editor {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
        align-items: center;
        min-height: 36px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        padding: 3px 8px;
        background: var(--color-bg-base);
    }

    .tag-pill {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        padding: 2px 8px 2px 8px;
        border-radius: 20px;
        background: color-mix(in srgb, var(--color-priority-2) 12%, transparent);
        border: 1px solid color-mix(in srgb, var(--color-priority-2) 30%, transparent);
        font-size: 12px;
        color: var(--color-priority-2);
        font-family: var(--font-family-mono);
    }

    .tag-remove {
        font-size: 14px;
        line-height: 1;
        cursor: pointer;
        color: var(--color-text-secondary);
        padding: 0;
        width: 16px;
        height: 16px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 50%;
    }
    .tag-remove:hover { color: var(--color-priority-1); background: none !important; }

    .tag-input {
        flex: 1;
        min-width: 80px;
        border: none;
        background: transparent;
        font-size: 13px;
        color: var(--color-text-primary);
        padding: 4px 0;
    }
    .tag-input:focus { outline: none; }

    /* Recurrence Selector */
    .recurrence-selector {
        position: relative;
    }

    .recurrence-toggle {
        width: 100%;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        text-align: left;
        cursor: pointer;
        display: flex;
        justify-content: space-between;
        align-items: center;
        transition: border-color 0.2s;
    }

    .recurrence-toggle:hover {
        border-color: var(--color-primary);
    }

    .dropdown-arrow {
        font-size: 10px;
        color: var(--color-text-secondary);
        margin-left: 8px;
    }

    .recurrence-dropdown {
        position: absolute;
        top: 100%;
        left: 0;
        right: 0;
        margin-top: 4px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 6px;
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
        z-index: 100;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .recurrence-option {
        padding: 10px 12px;
        border: none;
        background: transparent;
        text-align: left;
        font-size: 14px;
        color: var(--color-text-primary);
        cursor: pointer;
        transition: background-color 0.15s;
    }

    .recurrence-option:hover {
        background: var(--color-bg-hover);
    }

    .recurrence-option.selected {
        background: color-mix(in srgb, var(--color-primary) 15%, transparent);
        color: var(--color-primary);
        font-weight: 500;
    }

    .recurrence-divider {
        height: 1px;
        background: var(--color-border);
        margin: 6px 12px;
    }

    .end-date-editor {
        padding: 12px;
        background: var(--color-bg-sidebar);
        border-top: 1px solid var(--color-border);
    }

    .end-date-input {
        width: 100%;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        margin-bottom: 8px;
    }

    .end-date-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .end-date-actions {
        display: flex;
        gap: 8px;
        justify-content: flex-end;
    }

    /* Custom Interval Editor */
    .custom-interval-editor {
        padding: 12px;
        background: var(--color-bg-sidebar);
        border-top: 1px solid var(--color-border);
    }

    .interval-inputs {
        display: flex;
        gap: 8px;
        margin-bottom: 8px;
    }

    .interval-number-input {
        flex: 0 0 80px;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
    }

    .interval-number-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .interval-unit-select {
        flex: 1;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
    }

    .interval-unit-select:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .interval-actions {
        display: flex;
        gap: 8px;
        justify-content: flex-end;
    }

    /* Day Selector Editor */
    .day-selector-editor {
        padding: 12px;
        background: var(--color-bg-sidebar);
        border-top: 1px solid var(--color-border);
    }

    .day-checkboxes {
        display: flex;
        gap: 6px;
        justify-content: center;
        margin-bottom: 10px;
    }

    .day-checkbox {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 2px;
        padding: 8px 10px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        cursor: pointer;
        transition: all 0.15s;
        position: relative;
    }

    .day-checkbox:hover {
        border-color: var(--color-primary);
        background: var(--color-bg-hover);
    }

    .day-checkbox.selected {
        background: color-mix(in srgb, var(--color-primary) 20%, transparent);
        border-color: var(--color-primary);
    }

    .day-checkbox input[type="checkbox"] {
        position: absolute;
        opacity: 0;
        width: 0;
        height: 0;
    }

    .day-label {
        font-size: 16px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .day-checkbox.selected .day-label {
        color: var(--color-primary);
    }

    .day-full-name {
        font-size: 9px;
        color: var(--color-text-secondary);
        text-transform: uppercase;
    }

    .day-selector-actions {
        display: flex;
        gap: 8px;
        justify-content: flex-end;
    }
</style>
