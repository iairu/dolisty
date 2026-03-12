<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem, Project, RecurrenceRule, CustomField, NodeLayout } from '../../lib/types';
  import { activeAdapter } from '../../services/Adapter';
  import DatePicker from './DatePicker.svelte';
  import CommentThread from './CommentThread.svelte';
  import ShortcutHint from '../UI/ShortcutHint.svelte';
  import { RecurrenceService } from '../../lib/RecurrenceService';
  import { sparklesService } from '../../lib/SparklesService';
  import NodeSystem from './NodeSystem.svelte';
  import { HistoryManager, type HistoryEntry } from '../../lib/HistoryManager';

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

  // Local history manager for undo/redo within modal
  const modalHistory = new HistoryManager(50);

  // Snapshot of initial task state for undo/redo
  let initialTaskState: TodoItem | null = null;

  // Local state for editing
  // svelte-ignore state_referenced_locally
  let title = $state(task.title);
  // svelte-ignore state_referenced_locally
  let notes = $state(task.notes || '');

  let nodeLayout = $state(task._nodeLayout);

  // Mobile layout state
  let activeMobileTab = $state<'main' | 'sidebar'>('main');

  // Tab/View state for main content area
  type MainViewMode = 'markdown' | 'mindmap' | 'subtasks' | 'comments';
  let activeView = $state<MainViewMode>(task._viewMode || 'markdown');

  // Separate markdown content for description (independent of mindmap paragraphs)
  let markdownContent = $state(task.notes || '');

  // Markdown preview mode
  let isMarkdownPreview = $state(false);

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

  // Sparkles effect state
  let sparklesEnabled = $state(true);

  // Track if changes have been made
  let hasUnsavedChanges = $state(false);

  // Attachment preview state
  let selectedAttachmentId = $state<string | null>(null);
  let attachmentPreviewData = $state<{
      id: string;
      name: string;
      mimeType: string;
      size: number;
      dataUrl: string;
  } | null>(null);

  // Show attachment preview
  async function showAttachmentPreview(attId: string) {
      try {
          const dataUrl = await activeAdapter.getAttachment(attId);
          const preview = await activeAdapter.getAttachmentPreview(attId);
          
          if (dataUrl && preview) {
              attachmentPreviewData = {
                  id: preview.id,
                  name: preview.name,
                  mimeType: preview.mimeType,
                  size: preview.size,
                  dataUrl
              };
              selectedAttachmentId = attId;
          }
      } catch (err) {
          console.error('Failed to load attachment preview:', err);
          alert('Failed to load attachment preview');
      }
  }

  // Store metadata for all attachments to display filenames
  let attachmentMetadata = $state<Record<string, { id: string; name: string; mimeType: string; size: number }>>({});

  // Load metadata when attachments array changes
  $effect(() => {
      if (attachments && attachments.length > 0) {
          for (const attId of attachments) {
              if (!attachmentMetadata[attId]) {
                  activeAdapter.getAttachmentPreview(attId)
                      .then(preview => {
                          if (preview) {
                              attachmentMetadata[attId] = preview;
                          }
                      })
                      .catch(err => console.error('Failed to load metadata for', attId, err));
              }
          }
      }
  });

  // Track renaming state
  let renamingAttachmentId = $state<string | null>(null);
  let renamingAttachmentName = $state('');

  function startRenameAttachment(attId: string) {
      renamingAttachmentId = attId;
      renamingAttachmentName = attachmentMetadata[attId]?.name || `Attachment ${attId.slice(0, 8)}`;
  }

  async function saveAttachmentRename() {
      if (!renamingAttachmentId || !renamingAttachmentName.trim()) {
          renamingAttachmentId = null;
          return;
      }
      
      const attId = renamingAttachmentId;
      const newName = renamingAttachmentName.trim();
      
      try {
          // Update via adapter
          await activeAdapter.renameAttachment(attId, newName);
          
          // Update local metadata cache
          if (attachmentMetadata[attId]) {
              attachmentMetadata[attId] = { ...attachmentMetadata[attId], name: newName };
          } else {
              // Fetch it and then update
              const preview = await activeAdapter.getAttachmentPreview(attId);
              if (preview) attachmentMetadata[attId] = preview;
          }
          
          // Also update active preview if it's the one being renamed
          if (attachmentPreviewData && attachmentPreviewData.id === attId) {
              attachmentPreviewData.name = newName;
          }
          
      } catch (e) {
          console.error('Failed to rename attachment', e);
          alert('Failed to rename attachment');
      } finally {
          renamingAttachmentId = null;
          renamingAttachmentName = '';
      }
  }

  // Remove attachment
  async function removeAttachment(attId: string) {
      try {
          // Only delete after user confirms
          await activeAdapter.deleteAttachment(attId);
          // Remove from local attachments array
          attachments = attachments.filter(id => id !== attId);
          // Record change for undo/redo
          const previousState = snapshotCurrentState();
          recordChange('update', previousState, snapshotCurrentState());
      } catch (err) {
          console.error('Failed to delete attachment:', err);
          alert('Failed to delete attachment');
      }
  }

  // Reference to NodeSystem for calling sync
  let nodeSystemRef: any = null;

  // Sync subtasks when switching to mindmap view
  $effect(() => {
    if (activeView === 'mindmap' && nodeSystemRef && typeof nodeSystemRef.syncSubtasksToNodes === 'function') {
      nodeSystemRef.syncSubtasksToNodes();
    }
  });

  onMount(() => {
      // Check if sparkles are enabled in localStorage
      const stored = localStorage.getItem('sparklesEnabled');
      sparklesEnabled = stored !== 'false'; // Default to true
      
      // Save initial state for undo/redo
      initialTaskState = { ...task };
  });

  // Record a change for undo/redo
  function recordChange(
      action: 'update' | 'mindmap_update' | 'view_change',
      previousState: any,
      newState: any
  ) {
      modalHistory.record(
          action === 'mindmap_update' ? 'update' : action,
          task.id,
          previousState,
          newState,
          task.projectId
      );
      hasUnsavedChanges = true;
  }

  // Undo the last change
  function handleUndo() {
      const entry = modalHistory.undo();
      if (!entry || !entry.previousState) return;
      
      // Apply the previous state back
      if (entry.previousState.title !== undefined) title = entry.previousState.title;
      if (entry.previousState.notes !== undefined) {
          markdownContent = entry.previousState.notes;
          notes = entry.previousState.notes;
      }
      if (entry.previousState.priority !== undefined) priority = entry.previousState.priority;
      if (entry.previousState.projectId !== undefined) projectId = entry.previousState.projectId || 'inbox';
      if (entry.previousState.dueDate !== undefined) {
          dueDateStr = entry.previousState.dueDate ? new Date(entry.previousState.dueDate).toISOString().split('T')[0] : '';
      }
      if (entry.previousState.dueTime !== undefined) timeStr = entry.previousState.dueTime || '';
      if (entry.previousState.tags !== undefined) tags = entry.previousState.tags || [];
      if (entry.previousState.attachments !== undefined) attachments = entry.previousState.attachments || [];
      if (entry.previousState._nodeLayout !== undefined) nodeLayout = entry.previousState._nodeLayout;
      if (entry.previousState.isRecurring !== undefined) isRecurring = entry.previousState.isRecurring;
      if (entry.previousState.recurrenceRule !== undefined) recurrenceRule = entry.previousState.recurrenceRule;
      if (entry.previousState.customFields !== undefined) customFields = entry.previousState.customFields || [];
      
      hasUnsavedChanges = modalHistory.canUndo();
  }

  // Redo the last undone change
  function handleRedo() {
      const entry = modalHistory.redo();
      if (!entry || !entry.newState) return;
      
      // Apply the new state back
      if (entry.newState.title !== undefined) title = entry.newState.title;
      if (entry.newState.notes !== undefined) {
          markdownContent = entry.newState.notes;
          notes = entry.newState.notes;
      }
      if (entry.newState.priority !== undefined) priority = entry.newState.priority;
      if (entry.newState.projectId !== undefined) projectId = entry.newState.projectId || 'inbox';
      if (entry.newState.dueDate !== undefined) {
          dueDateStr = entry.newState.dueDate ? new Date(entry.newState.dueDate).toISOString().split('T')[0] : '';
      }
      if (entry.newState.dueTime !== undefined) timeStr = entry.newState.dueTime || '';
      if (entry.newState.tags !== undefined) tags = entry.newState.tags || [];
      if (entry.newState.attachments !== undefined) attachments = entry.newState.attachments || [];
      if (entry.newState._nodeLayout !== undefined) nodeLayout = entry.newState._nodeLayout;
      if (entry.newState.isRecurring !== undefined) isRecurring = entry.newState.isRecurring;
      if (entry.newState.recurrenceRule !== undefined) recurrenceRule = entry.newState.recurrenceRule;
      if (entry.newState.customFields !== undefined) customFields = entry.newState.customFields || [];
      
      hasUnsavedChanges = modalHistory.canUndo();
  }

  // Snapshot current state for undo/redo (call before making changes)
  function snapshotCurrentState(): any {
      return {
          title,
          notes: markdownContent,
          priority,
          projectId,
          dueDate: dueDateStr ? new Date(dueDateStr) : undefined,
          dueTime: timeStr,
          tags,
          attachments,
          _nodeLayout: nodeLayout,
          isRecurring,
          recurrenceRule,
          customFields
      };
  }

  // Debounce timer for recording changes
  let recordTimeout: ReturnType<typeof setTimeout> | null = null;

  // Debounced recording for text edits (title, notes)
  function recordDebouncedChange(field: 'title' | 'notes') {
      if (recordTimeout) clearTimeout(recordTimeout);
      
      const previousState = snapshotCurrentState();
      
      recordTimeout = setTimeout(() => {
          const newState = snapshotCurrentState();
          if (JSON.stringify(previousState) !== JSON.stringify(newState)) {
              recordChange('update', previousState, newState);
          }
      }, 1000); // Record after 1 second of no changes
  }

  function triggerSparkles(e: MouseEvent) {
      if (!sparklesEnabled) return;
      const cursorX = e.clientX - 15;
      const cursorY = e.clientY - 15;
      sparklesService.show({
          x: cursorX,
          y: cursorY,
          duration: 1000
      });
  }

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

  // Simple markdown parser for rendering
  function parseMarkdown(text: string): string {
      if (!text) return '';
      
      let html = text
          // Escape HTML
          .replace(/&/g, '&amp;')
          .replace(/</g, '&lt;')
          .replace(/>/g, '&gt;')
          // Headings (must be at start of line)
          .replace(/^###### (.+)$/gm, '<span class="md-h6">$1</span>')
          .replace(/^##### (.+)$/gm, '<span class="md-h5">$1</span>')
          .replace(/^#### (.+)$/gm, '<span class="md-h4">$1</span>')
          .replace(/^### (.+)$/gm, '<span class="md-h3">$1</span>')
          .replace(/^## (.+)$/gm, '<span class="md-h2">$1</span>')
          .replace(/^# (.+)$/gm, '<span class="md-h1">$1</span>')
          // Bold (must come before italic)
          .replace(/\*\*(.+?)\*\*/g, '<strong class="md-bold">$1</strong>')
          .replace(/__(.+?)__/g, '<strong class="md-bold">$1</strong>')
          // Italic
          .replace(/\*(.+?)\*/g, '<em class="md-italic">$1</em>')
          .replace(/_(.+?)_/g, '<em class="md-italic">$1</em>')
          // Strikethrough
          .replace(/~~(.+?)~~/g, '<del class="md-strikethrough">$1</del>')
          // Inline code
          .replace(/`(.+?)`/g, '<code class="md-code">$1</code>')
          // Links
          .replace(/\[(.+?)\]\((.+?)\)/g, '<a href="$2" class="md-link" target="_blank" rel="noopener">$1</a>')
          // Images
          .replace(/!\[(.+?)\]\((.+?)\)/g, '<img src="$2" alt="$1" class="md-image" />')
          // Blockquote
          .replace(/^> (.+)$/gm, '<blockquote class="md-blockquote">$1</blockquote>')
          // Unordered lists
          .replace(/^[-*+] (.+)$/gm, '<li class="md-list-item"><span class="md-list-bullet">•</span> $1</li>')
          // Ordered lists
          .replace(/^\d+\. (.+)$/gm, '<li class="md-list-item md-ordered">$1</li>')
          // Horizontal rule
          .replace(/^---$/gm, '<hr class="md-hr" />')
          .replace(/^\*\*\*$/gm, '<hr class="md-hr" />')
          // Line breaks (preserve newlines)
          .replace(/\n/g, '<br class="md-br" />');
      
      return html;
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

      // Record the change for undo/redo before saving
      const previousState = initialTaskState || task;
      const newState = {
          title,
          notes: markdownContent,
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
          _nodeLayout: nodeLayout,
          _viewMode: activeView
      };
      recordChange('update', previousState, newState);

      const updatedTask: TodoItem = {
          ...task,
          title,
          notes: markdownContent, // Save markdown content as notes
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
          _nodeLayout: nodeLayout,
          _viewMode: activeView,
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

  function toggleTaskNote() {
      if (title.startsWith('!')) {
          // Turn into task - remove exclamation mark
          title = title.slice(1).trim();
      } else {
          // Turn into note - add exclamation mark
          title = '! ' + title;
      }
  }

  // Format file size
  function formatFileSize(bytes: number): string {
      if (bytes === 0) return '0 B';
      const k = 1024;
      const sizes = ['B', 'KB', 'MB', 'GB'];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return Math.round(bytes / Math.pow(k, i) * 100) / 100 + ' ' + sizes[i];
  }

  // Get file icon based on mime type
  function getFileIcon(mimeType: string): string {
      if (mimeType.startsWith('image/')) return '🖼️';
      if (mimeType.startsWith('video/')) return '🎬';
      if (mimeType.startsWith('audio/')) return '🎵';
      if (mimeType.includes('pdf')) return '📄';
      if (mimeType.includes('word') || mimeType.includes('document')) return '📝';
      if (mimeType.includes('excel') || mimeType.includes('spreadsheet')) return '📊';
      if (mimeType.includes('powerpoint') || mimeType.includes('presentation')) return '📊';
      if (mimeType.includes('zip') || mimeType.includes('compressed')) return '📦';
      if (mimeType.includes('text/')) return '📄';
      return '📎';
  }
</script>

<svelte:window
    onkeydown={(e) => {
        if (e.key === 'Escape' && !isDatePickerOpen) {
            onclose();
        }
        // Undo: Cmd/Ctrl+Z
        if ((e.metaKey || e.ctrlKey) && e.key === 'z' && !e.shiftKey) {
            e.preventDefault();
            handleUndo();
        }
        // Redo: Cmd/Ctrl+Y or Cmd/Ctrl+Shift+Z
        if ((e.metaKey || e.ctrlKey) && (e.key === 'y' || (e.key === 'z' && e.shiftKey))) {
            e.preventDefault();
            handleRedo();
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
    }}
/>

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
        class="modal-container onenote-style"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
    >
        <div class="modal-body onenote-layout">
            <!-- Mobile Tabs (< 900px) -->
            <div class="mobile-tabs">
                <button 
                    class="mobile-tab-btn" 
                    class:active={activeMobileTab === 'main'}
                    onclick={() => activeMobileTab = 'main'}
                >
                    Details
                </button>
                <button 
                    class="mobile-tab-btn" 
                    class:active={activeMobileTab === 'sidebar'}
                    onclick={() => activeMobileTab = 'sidebar'}
                >
                    Settings & Activity
                </button>
            </div>

            <!-- Left Column: Main Content -->
            <div class="onenote-main" class:mobile-hidden={activeMobileTab !== 'main'}>
                <!-- Sticky Header with Title and Tabs -->
                <div class="sticky-header">
                    <!-- Title Area - OneNote Style -->
                    <div class="onenote-title-area">
                        <div class="title-row">
                            <input
                                type="text"
                                class="onenote-title-input"
                                bind:value={title}
                                placeholder="Untitled Task"
                                oninput={() => recordDebouncedChange('title')}
                            />
                            <button
                                class="title-toggle-btn"
                                onclick={toggleTaskNote}
                                title={title.startsWith('!') ? "Turn into Task" : "Turn into Note"}
                            >
                                {#if title.startsWith('!')}
                                    <span class="toggle-icon">📝</span>
                                    <span class="toggle-label">Note</span>
                                {:else}
                                    <span class="toggle-icon">✓</span>
                                    <span class="toggle-label">Task</span>
                                {/if}
                            </button>
                        </div>
                    </div>

                    <!-- View Tabs -->
                    <div class="view-tabs">
                        <button
                            class="view-tab"
                            class:active={activeView === 'markdown'}
                            onclick={() => activeView = 'markdown'}
                        >
                            <span class="tab-icon">📄</span>
                            Markdown
                        </button>
                        <button
                            class="view-tab"
                            class:active={activeView === 'mindmap'}
                            onclick={() => activeView = 'mindmap'}
                        >
                            <span class="tab-icon">🗺️</span>
                            Mind Map
                        </button>
                        <button
                            class="view-tab"
                            class:active={activeView === 'subtasks'}
                            onclick={() => activeView = 'subtasks'}
                        >
                            <span class="tab-icon">✓</span>
                            Subtasks
                        </button>
                        <button
                            class="view-tab"
                            class:active={activeView === 'comments'}
                            onclick={() => activeView = 'comments'}
                        >
                            <span class="tab-icon">💬</span>
                            Comments
                        </button>
                    </div>
                </div>

                <!-- View Content Area -->
                <div class="view-content">
                    <!-- Markdown View -->
                    {#if activeView === 'markdown'}
                        <div class="markdown-view">
                            <div class="markdown-toolbar">
                                <button 
                                    class="markdown-toggle-btn" 
                                    class:active={!isMarkdownPreview}
                                    onclick={() => isMarkdownPreview = false}
                                >
                                    Edit
                                </button>
                                <button 
                                    class="markdown-toggle-btn" 
                                    class:active={isMarkdownPreview}
                                    onclick={() => isMarkdownPreview = true}
                                >
                                    Preview
                                </button>
                            </div>
                            {#if !isMarkdownPreview}
                                <textarea
                                    class="markdown-editor"
                                    bind:value={markdownContent}
                                    placeholder="Write your description in markdown..."
                                    oninput={() => recordDebouncedChange('notes')}
                                ></textarea>
                            {:else}
                                <div class="markdown-preview">
                                    {#if markdownContent.trim()}
                                        {@html parseMarkdown(markdownContent)}
                                    {:else}
                                        <span class="md-placeholder">No content</span>
                                    {/if}
                                </div>
                            {/if}
                        </div>
                    {/if}

                    <!-- Mind Map View -->
                    {#if activeView === 'mindmap'}
                        <div class="mindmap-view" style="width: 100%; height: 100%; overflow: hidden; position: relative;">
                            <NodeSystem 
                                bind:this={nodeSystemRef}
                                {task} 
                                {subtasks} 
                                onSave={(updatedTask) => {
                                    const previousLayout = nodeLayout;
                                    nodeLayout = updatedTask._nodeLayout;
                                    // Record mindmap layout change
                                    recordChange('mindmap_update', 
                                        { _nodeLayout: previousLayout },
                                        { _nodeLayout: nodeLayout }
                                    );
                                }} 
                            />
                        </div>
                    {/if}

                    <!-- Subtasks View -->
                    {#if activeView === 'subtasks'}
                        <div class="subtasks-view">
                            <div class="add-subtask-row-sticky">
                                <span class="add-subtask-plus">+</span>
                                <input
                                    type="text"
                                    bind:value={newSubtaskTitle}
                                    placeholder="Add a subtask..."
                                    id="new-subtask-input"
                                    onkeydown={(e) => e.key === 'Enter' && addSubtask()}
                                />
                            </div>
                            <ul class="subtasks-list">
                                {#each subtasks as sub (sub.id)}
                                    <li 
                                        class="subtask-item" 
                                        class:completed={sub.isChecked}
                                        onclick={(e) => {
                                            if (!sub.isChecked) triggerSparkles(e);
                                            ontoggleSubtask(sub);
                                        }}
                                    >
                                        <div class="checkbox-container">
                                            <button class="task-checkbox" class:checked={sub.isChecked} onclick={(e) => {
                                                e.stopPropagation();
                                                if (!sub.isChecked) triggerSparkles(e);
                                                ontoggleSubtask(sub);
                                            }} aria-label="Toggle subtask">
                                                {#if sub.isChecked}
                                                    <svg width="12" height="12" viewBox="0 0 24 24" class="check-icon">
                                                        <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
                                                    </svg>
                                                {/if}
                                            </button>
                                        </div>
                                        <span class="subtask-title" class:checked={sub.isChecked}>{sub.title}</span>
                                    </li>
                                {/each}
                            </ul>
                        </div>
                    {/if}

                    <!-- Comments View -->
                    {#if activeView === 'comments'}
                        <div class="comments-view">
                            <div class="comments-thread">
                                <CommentThread
                                    comments={task.comments ?? []}
                                    taskId={task.id}
                                    onaddComment={async (detail: { taskId: string, text: string }) => {
                                        const c = await activeAdapter.addComment(detail.taskId, detail.text);
                                        task = { ...task, comments: [...(task.comments ?? []), c] };
                                        window.dispatchEvent(new Event('taskToggled'));
                                    }}
                                    onDeleteComment={async (detail: { taskId: string, commentId: string }) => {
                                        await activeAdapter.deleteComment(detail.taskId, detail.commentId);
                                        task = { ...task, comments: (task.comments ?? []).filter(c => c.id !== detail.commentId) };
                                        window.dispatchEvent(new Event('taskToggled'));
                                    }}
                                />
                            </div>
                        </div>
                    {/if}
                </div>
            </div>

            <!-- Right Column: Metadata Sidebar -->
            <div class="onenote-sidebar" class:mobile-hidden={activeMobileTab !== 'sidebar'}>
                <div class="sidebar-section">
                    <h4 class="sidebar-title">Details</h4>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Project</label>
                        <select 
                            class="sidebar-select" 
                            bind:value={projectId}
                            onchange={() => {
                                const previousState = snapshotCurrentState();
                                recordChange('update', previousState, snapshotCurrentState());
                            }}
                        >
                            <option value="inbox">📥 Inbox</option>
                            {#each projects.filter(p => p.id !== 'inbox' && p.name.toLowerCase() !== 'inbox') as p}
                                <option value={p.id}>{p.name}</option>
                            {/each}
                        </select>
                    </div>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Due Date</label>
                        <button class="sidebar-date-btn" onclick={() => isDatePickerOpen = true}>
                            {#if dueDateStr}
                                <span class="date-icon">📅</span>
                                <span>{new Date(dueDateStr).toLocaleDateString()}</span>
                            {:else}
                                <span class="date-icon">📅</span>
                                <span class="no-date">Add due date</span>
                            {/if}
                        </button>
                        <DatePicker
                            value={dueDateStr}
                            isOpen={isDatePickerOpen}
                            onselect={(e) => {
                                const previousState = snapshotCurrentState();
                                dueDateStr = e.detail.date;
                                recordChange('update', previousState, snapshotCurrentState());
                                isDatePickerOpen = false;
                            }}
                            onclose={() => isDatePickerOpen = false}
                        />
                    </div>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Time</label>
                        <div class="sidebar-time-row">
                            <input
                                type="time"
                                bind:value={timeStr}
                                class="sidebar-time-input"
                                step="60"
                                onchange={() => {
                                    const previousState = snapshotCurrentState();
                                    recordChange('update', previousState, snapshotCurrentState());
                                }}
                            />
                            {#if timeStr}
                                <button class="sidebar-clear-btn" onclick={() => { 
                                    const previousState = snapshotCurrentState();
                                    timeStr = '';
                                    recordChange('update', previousState, snapshotCurrentState());
                                }}>✕</button>
                            {/if}
                        </div>
                    </div>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Priority</label>
                        <select 
                            class="sidebar-select priority-select" 
                            id="priority"
                            bind:value={priority}
                            onchange={() => {
                                const previousState = snapshotCurrentState();
                                recordChange('update', previousState, snapshotCurrentState());
                            }}
                        >
                            <option value={1}>🔴 Priority 1</option>
                            <option value={2}>🟠 Priority 2</option>
                            <option value={3}>🔵 Priority 3</option>
                            <option value={4}>⚪ Priority 4</option>
                        </select>
                    </div>
                </div>

                <div class="sidebar-divider"></div>

                <div class="sidebar-section">
                    <h4 class="sidebar-title">Recurrence</h4>
                    <div class="sidebar-field">
                        <button class="sidebar-recurrence-btn" onclick={() => isRecurrenceDropdownOpen = !isRecurrenceDropdownOpen}>
                            {#if isRecurring && recurrenceRule}
                                <span class="recurrence-icon">🔁</span>
                                <span class="recurrence-text">{getRecurrenceDescription(recurrenceRule)}</span>
                            {:else}
                                <span class="recurrence-icon">🔁</span>
                                <span class="no-recurrence">Does not repeat</span>
                            {/if}
                            <span class="dropdown-arrow">{isRecurrenceDropdownOpen ? '▲' : '▼'}</span>
                        </button>

                        {#if isRecurrenceDropdownOpen}
                            <div class="recurrence-dropdown-menu">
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
                                    📅 Weekdays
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

                <div class="sidebar-divider"></div>

                <div class="sidebar-section">
                    <h4 class="sidebar-title">Tags</h4>
                    <div class="sidebar-field">
                        <div class="tags-container">
                            {#each tags as tag}
                                <span class="tag-chip">
                                    @{tag}
                                    <button class="tag-remove" onclick={() => tags = tags.filter(t => t !== tag)}>✕</button>
                                </span>
                            {/each}
                        </div>
                        <input
                            type="text"
                            class="sidebar-tag-input"
                            bind:value={newTagInput}
                            placeholder="Add tag..."
                            onkeydown={(e) => {
                                if (e.key === 'Enter' && newTagInput.trim()) {
                                    tags = [...tags, newTagInput.trim()];
                                    newTagInput = '';
                                }
                            }}
                        />
                    </div>
                </div>

                <div class="sidebar-divider"></div>

                <div class="sidebar-section">
                    <h4 class="sidebar-title">Attachments</h4>
                    <div class="sidebar-field">
                        <label class="sidebar-attachment-btn">
                            <span>📎 Add Attachment</span>
                            <input type="file" hidden onchange={handleFileUpload} />
                        </label>
                        {#if attachments.length > 0}
                            <ul class="sidebar-attachment-list">
                                {#each attachments as attId (attId)}
                                    <li class="attachment-item" onclick={() => { if (renamingAttachmentId !== attId) showAttachmentPreview(attId); }}>
                                        <div class="attachment-item-content">
                                            <span class="attachment-file-icon">📎</span>
                                            <div class="attachment-info">
                                                {#if renamingAttachmentId === attId}
                                                    <input 
                                                        type="text" 
                                                        class="attachment-rename-input"
                                                        bind:value={renamingAttachmentName}
                                                        onclick={(e) => e.stopPropagation()}
                                                        onkeydown={(e) => {
                                                            if (e.key === 'Enter') saveAttachmentRename();
                                                            if (e.key === 'Escape') renamingAttachmentId = null;
                                                        }}
                                                        onblur={saveAttachmentRename}
                                                        autofocus
                                                    />
                                                {:else}
                                                    <span class="attachment-filename">
                                                        {attachmentMetadata[attId]?.name || `Attachment ${attId.slice(0, 8)}...`}
                                                    </span>
                                                {/if}
                                                <span class="attachment-meta">Click to preview</span>
                                            </div>
                                        </div>
                                        <div class="attachment-actions">
                                            {#if renamingAttachmentId !== attId}
                                                <button 
                                                    class="attachment-action-btn rename" 
                                                    onclick={(e) => { e.stopPropagation(); startRenameAttachment(attId); }}
                                                    title="Rename"
                                                >
                                                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                        <path d="M12 20h9"></path>
                                                        <path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"></path>
                                                    </svg>
                                                </button>
                                            {/if}
                                            <button 
                                                class="attachment-action-btn" 
                                                onclick={(e) => { e.stopPropagation(); showAttachmentPreview(attId); }}
                                                title="Preview"
                                            >
                                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                    <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"></path>
                                                    <circle cx="12" cy="12" r="3"></circle>
                                                </svg>
                                            </button>
                                            <button 
                                                class="attachment-action-btn delete" 
                                                onclick={(e) => { e.stopPropagation(); removeAttachment(attId); }}
                                                title="Delete (Save task to confirm)"
                                            >
                                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                    <line x1="18" y1="6" x2="6" y2="18"></line>
                                                    <line x1="6" y1="6" x2="18" y2="18"></line>
                                                </svg>
                                            </button>
                                        </div>
                                    </li>
                                {/each}
                            </ul>
                        {/if}
                    </div>
                </div>

                <!-- Attachment Preview Modal - macOS Finder Style -->
                {#if selectedAttachmentId && attachmentPreviewData}
                    <div class="attachment-preview-backdrop" onclick={(e) => { if (e.target === e.currentTarget) selectedAttachmentId = null; }}>
                        <div class="attachment-preview-modal" role="dialog" aria-modal="true">
                            <!-- Header -->
                            <div class="attachment-preview-header">
                                <div class="attachment-preview-title">
                                    <span>{getFileIcon(attachmentPreviewData.mimeType)}</span>
                                    <span>{attachmentPreviewData.name}</span>
                                </div>
                                <button class="attachment-preview-close" onclick={() => selectedAttachmentId = null}>
                                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <line x1="18" y1="6" x2="6" y2="18"></line>
                                        <line x1="6" y1="6" x2="18" y2="18"></line>
                                    </svg>
                                </button>
                            </div>

                            <!-- Content -->
                            <div class="attachment-preview-content">
                                <!-- Sidebar with metadata -->
                                <div class="attachment-preview-sidebar">
                                    <div class="preview-info-row">
                                        <span class="preview-info-label">Kind</span>
                                        <span class="preview-info-value">{attachmentPreviewData.mimeType}</span>
                                    </div>
                                    <div class="preview-info-row">
                                        <span class="preview-info-label">Size</span>
                                        <span class="preview-info-value">{formatFileSize(attachmentPreviewData.size)}</span>
                                    </div>
                                    <div class="preview-info-row">
                                        <span class="preview-info-label">Filename</span>
                                        <span class="preview-info-value">{attachmentPreviewData.name}</span>
                                    </div>
                                </div>

                                <!-- Main preview area -->
                                <div class="attachment-preview-main">
                                    {#if attachmentPreviewData.mimeType.startsWith('image/')}
                                        <img 
                                            class="attachment-preview-image" 
                                            src={attachmentPreviewData.dataUrl} 
                                            alt={attachmentPreviewData.name}
                                        />
                                    {:else if attachmentPreviewData.mimeType.includes('pdf')}
                                        <iframe 
                                            class="attachment-preview-pdf" 
                                            src={attachmentPreviewData.dataUrl}
                                            title={attachmentPreviewData.name}
                                        ></iframe>
                                    {:else if attachmentPreviewData.mimeType.startsWith('video/')}
                                        <video class="attachment-preview-image" controls>
                                            <source src={attachmentPreviewData.dataUrl} type={attachmentPreviewData.mimeType} />
                                            Your browser does not support video playback.
                                        </video>
                                    {:else if attachmentPreviewData.mimeType.startsWith('audio/')}
                                        <audio controls>
                                            <source src={attachmentPreviewData.dataUrl} type={attachmentPreviewData.mimeType} />
                                            Your browser does not support audio playback.
                                        </audio>
                                    {:else}
                                        <div class="attachment-preview-generic">
                                            <div class="attachment-preview-generic-icon">
                                                {getFileIcon(attachmentPreviewData.mimeType)}
                                            </div>
                                            <div class="attachment-preview-generic-text">
                                                Preview not available for this file type
                                            </div>
                                        </div>
                                    {/if}
                                </div>
                            </div>

                            <!-- Actions -->
                            <div class="attachment-preview-actions">
                                <span style="margin-right: auto; font-size: 12px; color: var(--color-text-secondary); opacity: 0.8;">
                                    *Save task to confirm deletion
                                </span>
                                <a 
                                    class="btn-download" 
                                    href={attachmentPreviewData.dataUrl} 
                                    download={attachmentPreviewData.name}
                                >
                                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                                        <polyline points="7 10 12 15 17 10"></polyline>
                                        <line x1="12" y1="15" x2="12" y2="3"></line>
                                    </svg>
                                    Download
                                </a>
                                <button
                                    class="btn-delete"
                                    onclick={async () => {
                                        if (selectedAttachmentId) {
                                            await removeAttachment(selectedAttachmentId);
                                            // Only close preview if attachment was actually deleted
                                            if (!attachments.includes(selectedAttachmentId)) {
                                                selectedAttachmentId = null;
                                                attachmentPreviewData = null;
                                            }
                                        }
                                    }}
                                >
                                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <polyline points="3 6 5 6 21 6"></polyline>
                                        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path>
                                    </svg>
                                    Delete
                                </button>
                            </div>
                        </div>
                    </div>
                {/if}

                <!-- Custom Fields Section -->
                {#if task.projectId}
                <div class="sidebar-divider"></div>

                <div class="sidebar-section">
                    <h4 class="sidebar-title">Custom Fields</h4>
                    <div class="sidebar-field">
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

                        {#if !isAddingCustomField && customFields.length === 0}
                            <button class="btn-icon small add-custom-field-btn" onclick={() => isAddingCustomField = true} title="Add custom field">
                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <line x1="12" y1="5" x2="12" y2="19"></line>
                                    <line x1="5" y1="12" x2="19" y2="12"></line>
                                </svg>
                            </button>
                        {/if}
                    </div>
                </div>
                {/if}
            </div>
        </div>

        <div class="modal-footer onenote-footer">
            <button class="btn-cancel" onclick={onclose}>Cancel</button>
            <button class="btn-save" onclick={save}>Save Changes</button>
        </div>
    </div>
</div>

<style lang="css">
    .modal-backdrop {
        position: fixed;
        top: 0; left: 0; right: 0; bottom: 0;
        background: rgba(0,0,0,0.5);
        display: flex;
        justify-content: center;
        align-items: flex-start;
        padding-top: 5vh;
        z-index: 1300;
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

    .btn-icon.small {
        width: 24px;
        height: 24px;
        padding: 4px;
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

    .btn.small {
        font-size: 12px;
        padding: 6px 12px;
        width: auto;
        justify-content: center;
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

    .add-custom-field-btn {
        width: 100%;
        margin-top: 8px;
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
        border: 2px solid #000000;
        border-radius: 0;
    }

    :root[data-theme="retro98"] .task-checkbox {
        border: 2px solid #000000;
        border-radius: 0;
    }

    :root[data-theme="retro98"] .task-checkbox.checked {
        background: #000000;
    }

    :root[data-theme="retro98"] .add-subtask-row-sticky {
        border: 2px solid #000000;
        border-radius: 0;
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

    /* ═══════════════════════════════════════════════════════════ */
    /* OneNote-Style Modal Layout                                  */
    /* ═══════════════════════════════════════════════════════════ */

    .modal-container.onenote-style {
        max-width: 1200px;
        height: 85vh;
    }

    .modal-body.onenote-layout {
        display: grid;
        grid-template-columns: 1fr 320px;
        flex: 1;
        overflow: hidden;
        padding: 0;
    }

    /* Main Content Area (Left Side) */
    .onenote-main {
        padding: 24px;
        overflow: hidden;
        border-right: 1px solid var(--color-divider);
        max-height: calc(85vh - 60px);
        display: flex;
        flex-direction: column;
    }

    .sticky-header {
        flex-shrink: 0;
    }

    .view-content {
        flex: 1;
        overflow: hidden;
        display: flex;
        flex-direction: column;
        min-height: 0;
    }

    .view-content > div {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
    }

    /* Sidebar */
    .onenote-sidebar {
        padding: 20px;
        overflow-y: auto;
        background: var(--color-bg-sidebar);
        max-height: calc(85vh - 60px);
    }
    .onenote-title-area {
        margin-bottom: 24px;
    }

    .title-row {
        display: flex;
        align-items: center;
        gap: 12px;
    }

    .onenote-title-input {
        flex: 1;
        font-size: 42px;
        font-weight: 800;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        padding: 8px 0;
        border-bottom: 3px solid transparent;
        transition: border-color 0.2s;
        letter-spacing: -0.5px;
        line-height: 1.2;
    }

    .onenote-title-input:focus {
        outline: none;
        border-bottom-color: var(--color-primary);
    }

    .onenote-title-input::placeholder {
        color: var(--color-text-secondary);
        opacity: 0.5;
    }

    .title-toggle-btn {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 8px 14px;
        border-radius: 20px;
        border: 2px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
        white-space: nowrap;
        flex-shrink: 0;
    }

    .title-toggle-btn:hover {
        border-color: var(--color-primary);
        background: var(--color-bg-hover);
        transform: translateY(-1px);
    }

    .title-toggle-btn:active {
        transform: translateY(0);
    }

    .toggle-icon {
        font-size: 16px;
    }

    .toggle-label {
        font-weight: 600;
    }

    /* Sticky Header with Title and Tabs */
    .sticky-header {
        position: sticky;
        top: 0;
        background: var(--color-bg-base);
        z-index: 100;
        border-bottom: 1px solid var(--color-divider);
        padding-bottom: 12px;
    }

    .view-tabs {
        display: flex;
        gap: 4px;
        margin-top: 12px;
        border-bottom: 1px solid var(--color-border);
        padding-bottom: 0;
    }

    .view-tab {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 10px 16px;
        border: none;
        border-bottom: 2px solid transparent;
        background: transparent;
        color: var(--color-text-secondary);
        font-size: 13px;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.15s;
        border-radius: 8px 8px 0 0;
        margin-bottom: -1px;
    }

    .view-tab:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .view-tab.active {
        background: var(--color-bg-base);
        border-bottom-color: var(--color-primary);
        color: var(--color-primary);
        font-weight: 600;
    }

    .tab-icon {
        font-size: 14px;
    }

    /* View Content Area */
    .view-content {
        flex: 1;
        min-height: 0;
        overflow: hidden;
    }

    /* Markdown View */
    .markdown-view {
        flex: 1;
        min-height: 0;
        overflow: hidden;
        display: flex;
        flex-direction: column;
    }

    .markdown-editor {
        flex: 1;
        width: 100%;
        min-height: 0;
        padding: 16px;
        border: 1px solid var(--color-border);
        border-radius: 8px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        font-family: inherit;
        line-height: 1.6;
        resize: none;
        overflow-y: auto;
    }

    .markdown-editor:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .markdown-editor::-webkit-scrollbar {
        width: 8px;
    }

    .markdown-editor::-webkit-scrollbar-track {
        background: transparent;
    }

    .markdown-editor::-webkit-scrollbar-thumb {
        background: var(--color-border);
        border-radius: 4px;
    }

    .markdown-editor::-webkit-scrollbar-thumb:hover {
        background: var(--color-text-secondary);
    }

    .markdown-toolbar {
        display: flex;
        gap: 4px;
        padding: 8px 0;
        border-bottom: 1px solid var(--color-border);
        margin-bottom: 8px;
    }

    .markdown-toggle-btn {
        padding: 6px 12px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        background: transparent;
        color: var(--color-text-secondary);
        font-size: 12px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
    }

    .markdown-toggle-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .markdown-toggle-btn.active {
        background: var(--color-primary);
        border-color: var(--color-primary);
        color: white;
    }

    .markdown-preview {
        flex: 1;
        min-height: 0;
        padding: 16px;
        border: 1px solid var(--color-border);
        border-radius: 8px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        line-height: 1.6;
        overflow-y: auto;
    }

    .markdown-preview::-webkit-scrollbar {
        width: 8px;
    }

    .markdown-preview::-webkit-scrollbar-track {
        background: transparent;
    }

    .markdown-preview::-webkit-scrollbar-thumb {
        background: var(--color-border);
        border-radius: 4px;
    }

    .md-placeholder {
        color: var(--color-text-secondary);
        font-style: italic;
        opacity: 0.6;
    }

    /* Markdown Rendering in Preview */
    .markdown-preview :global(.md-h1) {
        display: block;
        font-size: 2em;
        font-weight: 700;
        line-height: 1.3;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .markdown-preview :global(.md-h2) {
        display: block;
        font-size: 1.5em;
        font-weight: 600;
        line-height: 1.35;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .markdown-preview :global(.md-h3) {
        display: block;
        font-size: 1.25em;
        font-weight: 600;
        line-height: 1.4;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .markdown-preview :global(.md-bold) {
        font-weight: 700;
    }

    .markdown-preview :global(.md-italic) {
        font-style: italic;
    }

    .markdown-preview :global(.md-strikethrough) {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    .markdown-preview :global(.md-code) {
        font-family: var(--font-family-mono, 'SF Mono', Monaco, monospace);
        font-size: 0.9em;
        padding: 2px 6px;
        border-radius: 4px;
        background: var(--color-bg-hover);
        color: var(--color-priority-2);
        border: 1px solid var(--color-border);
    }

    .markdown-preview :global(.md-link) {
        color: var(--color-primary);
        text-decoration: underline;
        text-underline-offset: 2px;
    }

    .markdown-preview :global(.md-blockquote) {
        display: block;
        border-left: 3px solid var(--color-primary);
        padding-left: 12px;
        margin: 8px 0;
        color: var(--color-text-secondary);
        font-style: italic;
        background: color-mix(in srgb, var(--color-primary) 5%, transparent);
        padding: 8px 12px;
        border-radius: 0 4px 4px 0;
    }

    .markdown-preview :global(.md-list-item) {
        display: flex;
        align-items: flex-start;
        gap: 8px;
        padding: 2px 0;
        line-height: 1.5;
    }

    .markdown-preview :global(.md-hr) {
        border: none;
        border-top: 2px solid var(--color-border);
        margin: 16px 0;
    }

    /* Mind Map View */
    .mindmap-view {
        flex: 1;
        min-height: 0;
        overflow: hidden;
        position: relative;
    }

    /* Subtasks View */
    .subtasks-view {
        flex: 1;
        min-height: 0;
        padding: 16px;
        background: var(--color-bg-sidebar);
        border-radius: 8px;
        overflow-y: auto;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .subtasks-view::-webkit-scrollbar {
        width: 8px;
    }

    .subtasks-view::-webkit-scrollbar-track {
        background: transparent;
    }

    .subtasks-view::-webkit-scrollbar-thumb {
        background: var(--color-border);
        border-radius: 4px;
    }

    .add-subtask-row-sticky {
        position: sticky;
        top: 0;
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 12px 16px;
        background: var(--color-bg-base);
        border-radius: 8px;
        border: 2px solid var(--color-border);
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        z-index: 10;
        flex-shrink: 0;
        transition: all 0.15s ease;
    }

    .add-subtask-row-sticky:hover {
        border-color: color-mix(in srgb, var(--color-primary) 30%, var(--color-border));
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
        transform: translateY(-1px);
    }

    .add-subtask-row-sticky:focus-within {
        border-color: var(--color-primary);
        box-shadow: 0 4px 12px rgba(74, 158, 255, 0.15);
    }

    .add-subtask-plus {
        font-size: 18px;
        font-weight: 300;
        color: var(--color-primary);
        flex-shrink: 0;
    }

    .add-subtask-row-sticky input {
        flex: 1;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 15px;
        font-weight: 500;
        padding: 4px 8px;
    }

    .add-subtask-row-sticky input:focus {
        outline: none;
    }

    .add-subtask-row-sticky input::placeholder {
        color: var(--color-text-secondary);
        opacity: 0.6;
        font-weight: 400;
    }

    .subtasks-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .subtask-item {
        display: flex;
        align-items: flex-start;
        gap: 12px;
        padding: 10px 12px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 8px;
        cursor: pointer;
        transition: all 0.15s ease;
        min-height: 40px;
    }

    .subtask-item:hover {
        background: var(--color-bg-hover);
        border-color: color-mix(in srgb, var(--color-primary) 30%, var(--color-border));
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
    }

    .subtask-item.completed {
        opacity: 0.6;
    }

    .subtask-item.completed .subtask-title {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    .checkbox-container {
        flex-shrink: 0;
        padding-top: 1px;
    }

    .task-checkbox {
        width: 18px;
        height: 18px;
        border-radius: 4px;
        border: 2px solid var(--color-border);
        background: transparent;
        padding: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        cursor: pointer;
        transition: all 0.15s ease;
        flex-shrink: 0;
    }

    .task-checkbox:hover {
        border-color: var(--color-primary);
        background: color-mix(in srgb, var(--color-primary) 10%, transparent);
    }

    .task-checkbox.checked {
        background: var(--color-primary);
        border-color: var(--color-primary);
    }

    .check-icon {
        color: white;
    }

    .subtask-title {
        flex: 1;
        font-size: 14px;
        color: var(--color-text-primary);
        line-height: 1.4;
        word-break: break-word;
        min-width: 0;
        padding-top: 1px;
    }

    .subtask-title.checked {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    /* Legacy styles - removed */
    .add-subtask-row-fixed {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 12px;
        background: var(--color-bg-base);
        border-radius: 8px;
        border: 1px solid var(--color-border);
    }

    .add-subtask-row:hover {
        background: var(--color-bg-hover);
    }

    .add-subtask-plus {
        width: 24px;
        height: 24px;
        border-radius: 50%;
        background: var(--color-bg-hover);
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 18px;
        font-weight: 300;
        flex-shrink: 0;
    }

    .add-subtask-row input {
        flex: 1;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 14px;
        padding: 4px 8px;
    }

    .add-subtask-row input:focus {
        outline: none;
    }

    /* Comments View */
    .comments-view {
        flex: 1;
        min-height: 0;
        padding: 16px;
        background: var(--color-bg-sidebar);
        border-radius: 8px;
        overflow-y: auto;
        display: flex;
        flex-direction: column;
    }

    .comments-view::-webkit-scrollbar {
        width: 8px;
    }

    .comments-view::-webkit-scrollbar-track {
        background: transparent;
    }

    .comments-view::-webkit-scrollbar-thumb {
        background: var(--color-border);
        border-radius: 4px;
    }

    .comments-view {
        position: relative;
    }

    .comments-thread {
        padding-bottom: 80px; /* Space for fixed comment input */
    }

    /* Editor Area */
    .onenote-editor-area {
        margin-bottom: 24px;
        border: 1px solid var(--color-border);
        border-radius: 8px;
        overflow: hidden;
    }

    .onenote-editor-toolbar {
        padding: 8px 12px;
        background: var(--color-bg-sidebar);
        border-bottom: 1px solid var(--color-border);
    }

    .editor-label {
        font-size: 12px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .onenote-editor-textarea {
        width: 100%;
        min-height: 200px;
        padding: 16px;
        border: none;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 15px;
        line-height: 1.6;
        resize: vertical;
        font-family: inherit;
    }

    .onenote-editor-textarea:focus {
        outline: none;
    }

    .onenote-editor-textarea::placeholder {
        color: var(--color-text-secondary);
        opacity: 0.6;
    }

    /* Editor Toolbar Actions */
    .editor-toolbar-actions {
        display: flex;
        gap: 4px;
    }

    .toolbar-btn {
        width: 28px;
        height: 28px;
        border-radius: 4px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .toolbar-btn:hover {
        background: var(--color-bg-hover);
        border-color: var(--color-primary);
    }

    /* Add Block Container */
    .add-block-container {
        padding: 12px;
        background: var(--color-bg-sidebar);
        border-bottom: 1px solid var(--color-border);
    }

    .add-block-textarea {
        width: 100%;
        min-height: 60px;
        padding: 10px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        font-family: inherit;
        resize: vertical;
        margin-bottom: 8px;
    }

    .add-block-textarea:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .add-block-actions {
        display: flex;
        gap: 8px;
        justify-content: flex-end;
    }

    .btn-add-block {
        padding: 6px 16px;
        border-radius: 6px;
        border: none;
        background: var(--color-primary);
        color: var(--color-text-on-primary);
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
    }

    .btn-add-block:hover {
        opacity: 0.9;
    }

    .btn-cancel-block {
        padding: 6px 16px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        transition: all 0.15s;
    }

    .btn-cancel-block:hover {
        background: var(--color-bg-hover);
    }

    /* Content Blocks Container */
    .content-blocks-container {
        padding: 16px;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .empty-description {
        text-align: center;
        padding: 40px 20px;
        color: var(--color-text-secondary);
    }

    .empty-icon {
        font-size: 48px;
        display: block;
        margin-bottom: 12px;
    }

    .empty-description p {
        margin: 0;
        font-size: 14px;
    }

    /* Draggable Content Block */
    .content-block {
        display: flex;
        align-items: flex-start;
        gap: 8px;
        padding: 12px;
        border-radius: 8px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        transition: all 0.2s;
        cursor: grab;
    }

    .content-block:hover {
        border-color: var(--color-primary);
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
    }

    .content-block.dragging {
        opacity: 0.5;
        background: var(--color-bg-hover);
        border-color: var(--color-primary);
    }

    .block-drag-handle {
        width: 24px;
        height: 24px;
        border-radius: 4px;
        background: var(--color-bg-hover);
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
        cursor: grab;
        transition: all 0.15s;
    }

    .content-block:hover .block-drag-handle {
        background: var(--color-primary);
        color: white;
    }

    .block-content {
        flex: 1;
        min-width: 0;
    }

    .block-textarea {
        width: 100%;
        min-height: 40px;
        padding: 8px;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 14px;
        font-family: inherit;
        resize: vertical;
        line-height: 1.5;
    }

    .block-textarea:focus {
        outline: none;
    }

    .block-heading {
        font-size: 20px;
        font-weight: 700;
        min-height: 30px;
    }

    .block-list {
        display: flex;
        align-items: flex-start;
        gap: 8px;
    }

    .list-bullet {
        font-size: 18px;
        color: var(--color-text-secondary);
        line-height: 1.5;
        flex-shrink: 0;
    }

    .block-list-item {
        flex: 1;
        min-height: 28px;
    }

    .block-delete-btn {
        width: 24px;
        height: 24px;
        border-radius: 4px;
        border: none;
        background: transparent;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
        opacity: 0;
        transition: all 0.15s;
    }

    .content-block:hover .block-delete-btn {
        opacity: 1;
    }

    .block-delete-btn:hover {
        background: var(--color-priority-1);
        color: white;
    }

    /* Flying Paragraphs */
    .flying-paragraphs-container {
        position: relative;
        width: 100%;
        height: 100%;
        background: var(--color-bg-sidebar);
        border-radius: 8px;
        overflow: visible;
    }

    /* Infinite Canvas */
    .canvas-container {
        position: absolute;
        top: 0;
        left: 0;
        width: 100%;
        height: 100%;
        overflow: hidden;
        cursor: default;
        background: var(--color-bg-base);
        border-radius: 8px;
    }

    .canvas-container::-webkit-scrollbar {
        display: none;
    }

    .canvas-container {
        -ms-overflow-style: none;
        scrollbar-width: none;
    }

    .canvas-container:active {
        cursor: grab;
    }

    .canvas-container.panning {
        cursor: grabbing;
    }

    .canvas-content {
        position: absolute;
        top: 0;
        left: 0;
        width: 5000px;
        height: 5000px;
        transform-origin: 0 0;
        will-change: transform;
    }

    .zoom-indicator {
        font-size: 12px;
        font-weight: 600;
        color: var(--color-text-secondary);
        padding: 0 8px;
        display: flex;
        align-items: center;
    }

    /* Floating Add Button */
    .floating-add-btn {
        position: absolute;
        bottom: 16px;
        right: 16px;
        width: 56px;
        height: 56px;
        border-radius: 50%;
        border: none;
        background: var(--color-primary);
        color: white;
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
        transition: all 0.2s;
        z-index: 1000;
    }

    .floating-add-btn:hover {
        background: var(--color-primary);
        transform: scale(1.1) rotate(90deg);
        box-shadow: 0 6px 16px rgba(0, 0, 0, 0.4);
    }

    .floating-add-btn:active {
        transform: scale(0.95);
    }

    .flying-paragraph {
        position: absolute;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 8px;
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        transition: box-shadow 0.2s, border-color 0.2s, z-index 0s;
        cursor: text;
        display: flex;
        flex-direction: column;
        user-select: none;
        z-index: 5;
    }

    .flying-paragraph:hover {
        box-shadow: 0 4px 16px rgba(0, 0, 0, 0.15);
        border-color: var(--color-primary);
    }

    .flying-paragraph.selected {
        border-color: var(--color-primary);
        box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2), 0 0 0 2px color-mix(in srgb, var(--color-primary) 20%, transparent);
        z-index: 10;
    }

    .flying-paragraph.dragging {
        opacity: 0.9;
        box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
        cursor: grabbing;
        z-index: 10;
    }

    .flying-paragraph.is-main {
        border: 3px solid var(--color-primary);
        border-radius: 8px;
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
        z-index: 6;
    }

    .flying-paragraph.is-main:hover {
        border-color: var(--color-primary);
        box-shadow: 0 6px 16px rgba(0, 0, 0, 0.2);
    }

    .flying-paragraph.is-main.selected {
        border-color: var(--color-primary);
        box-shadow: 0 6px 20px rgba(0, 0, 0, 0.25), 0 0 0 3px color-mix(in srgb, var(--color-primary) 25%, transparent);
    }

    .flying-paragraph.is-main .paragraph-drag-handle {
        display: flex;
        background: var(--color-primary);
        color: white;
    }

    .flying-paragraph.is-main .paragraph-drag-handle svg {
        stroke: white;
    }

    .paragraph-drag-handle {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 6px;
        padding: 4px 8px;
        background: var(--color-bg-hover);
        border-bottom: 1px solid var(--color-border);
        border-radius: 8px 8px 0 0;
        cursor: grab;
        color: var(--color-text-secondary);
        transition: all 0.15s;
        flex-shrink: 0;
    }

    .paragraph-drag-handle:hover {
        background: var(--color-primary);
        color: white;
    }

    .paragraph-drag-handle:active {
        cursor: grabbing;
    }

    .main-label {
        font-size: 10px;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.5px;
        opacity: 0.9;
    }

    .flying-paragraph.is-main .paragraph-drag-handle .main-label {
        color: white;
    }

    .paragraph-content-wrapper {
        flex: 1;
        padding: 8px;
        min-height: 18px;
    }

    .paragraph-textarea {
        width: 100%;
        min-height: 18px;
        padding: 4px;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 14px;
        font-family: inherit;
        resize: none;
        line-height: 1.5;
        overflow: hidden;
    }

    .paragraph-textarea:focus {
        outline: none;
    }

    .paragraph-textarea.empty {
        color: var(--color-text-secondary);
        font-style: italic;
    }

    .paragraph-textarea::placeholder {
        color: var(--color-text-secondary);
        opacity: 0.6;
    }

    .paragraph-textarea-edit {
        width: 100%;
        min-height: 18px;
        padding: 4px;
        border: 1px dashed var(--color-primary);
        border-radius: 4px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        font-family: inherit;
        resize: none;
        line-height: 1.5;
        overflow: hidden;
    }

    .paragraph-textarea-edit:focus {
        outline: none;
        border-color: var(--color-primary);
        background: var(--color-bg-base);
    }

    /* Markdown Rendering */
    .md-render {
        width: 100%;
        min-height: 18px;
        padding: 4px;
        font-size: 14px;
        line-height: 1.6;
        color: var(--color-text-primary);
        cursor: text;
    }

    .md-render:hover {
        background: color-mix(in srgb, var(--color-primary) 5%, transparent);
        border-radius: 4px;
    }

    .md-placeholder {
        color: var(--color-text-secondary);
        font-style: italic;
        opacity: 0.6;
    }

    /* Markdown Headings */
    .md-h1 {
        display: block;
        font-size: 2em;
        font-weight: 700;
        line-height: 1.3;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .md-h2 {
        display: block;
        font-size: 1.5em;
        font-weight: 600;
        line-height: 1.35;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .md-h3 {
        display: block;
        font-size: 1.25em;
        font-weight: 600;
        line-height: 1.4;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .md-h4 {
        display: block;
        font-size: 1.1em;
        font-weight: 600;
        line-height: 1.4;
        margin: 0.5em 0;
        color: var(--color-text-primary);
    }

    .md-h5 {
        display: block;
        font-size: 1em;
        font-weight: 600;
        line-height: 1.5;
        margin: 0.5em 0;
        color: var(--color-text-secondary);
    }

    .md-h6 {
        display: block;
        font-size: 0.9em;
        font-weight: 600;
        line-height: 1.5;
        margin: 0.5em 0;
        color: var(--color-text-secondary);
    }

    /* Markdown Text Formatting */
    .md-bold {
        font-weight: 700;
        color: var(--color-text-primary);
    }

    .md-italic {
        font-style: italic;
        color: var(--color-text-primary);
    }

    .md-strikethrough {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    .md-code {
        font-family: var(--font-family-mono, 'SF Mono', Monaco, monospace);
        font-size: 0.9em;
        padding: 2px 6px;
        border-radius: 4px;
        background: var(--color-bg-hover);
        color: var(--color-priority-2);
        border: 1px solid var(--color-border);
    }

    /* Markdown Links */
    .md-link {
        color: var(--color-primary);
        text-decoration: underline;
        text-underline-offset: 2px;
    }

    .md-link:hover {
        color: var(--color-primary-dark, var(--color-primary));
        text-decoration: none;
    }

    /* Markdown Images */
    .md-image {
        max-width: 100%;
        height: auto;
        border-radius: 4px;
        margin: 8px 0;
    }

    /* Markdown Blockquote */
    .md-blockquote {
        display: block;
        border-left: 3px solid var(--color-primary);
        padding-left: 12px;
        margin: 8px 0;
        color: var(--color-text-secondary);
        font-style: italic;
        background: color-mix(in srgb, var(--color-primary) 5%, transparent);
        padding: 8px 12px;
        border-radius: 0 4px 4px 0;
    }

    /* Markdown Lists */
    .md-list-item {
        display: flex;
        align-items: flex-start;
        gap: 8px;
        padding: 2px 0;
        line-height: 1.5;
    }

    .md-list-bullet {
        color: var(--color-text-secondary);
        font-weight: bold;
        flex-shrink: 0;
    }

    .md-list-item.md-ordered {
        position: relative;
    }

    /* Markdown Horizontal Rule */
    .md-hr {
        border: none;
        border-top: 2px solid var(--color-border);
        margin: 16px 0;
    }

    .md-br {
        display: block;
        content: '';
        margin: 0;
        padding: 0;
    }

    .paragraph-resize-handle {
        position: absolute;
        bottom: 0;
        right: 0;
        width: 16px;
        height: 16px;
        cursor: nwse-resize;
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
        justify-content: center;
        opacity: 0;
        transition: opacity 0.15s;
    }

    .flying-paragraph:hover .paragraph-resize-handle,
    .flying-paragraph.selected .paragraph-resize-handle {
        opacity: 1;
    }

    .paragraph-resize-handle:hover {
        color: var(--color-primary);
    }

    .paragraph-delete-btn {
        position: absolute;
        top: -8px;
        right: -8px;
        width: 20px;
        height: 20px;
        border-radius: 50%;
        border: none;
        background: var(--color-priority-1);
        color: white;
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
        opacity: 0;
        transition: all 0.15s;
        z-index: 10;
    }

    .flying-paragraph.selected .paragraph-delete-btn {
        opacity: 1;
    }

    .paragraph-delete-btn:hover {
        background: var(--color-priority-1);
        transform: scale(1.1);
    }

    /* Connection Handles for Mind Map */
    .connection-handles {
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        pointer-events: none;
        opacity: 0;
        transition: opacity 0.15s;
        z-index: 20;
    }

    .connection-handles.show {
        opacity: 1;
    }

    .connection-handle {
        position: absolute;
        width: 14px;
        height: 14px;
        background: var(--color-bg-base);
        border: 2px solid var(--color-primary);
        border-radius: 50%;
        cursor: crosshair;
        pointer-events: auto;
        transition: all 0.15s;
        display: flex;
        align-items: center;
        justify-content: center;
        box-shadow: 0 2px 4px rgba(0, 0, 0, 0.2);
    }

    .connection-handle::after {
        content: '';
        width: 5px;
        height: 5px;
        background: var(--color-primary);
        border-radius: 50%;
        transition: all 0.15s;
    }

    .connection-handle:hover {
        border-color: var(--color-primary);
        transform: scale(1.4);
        box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
    }

    .connection-handle:hover::after {
        background: var(--color-primary);
        width: 7px;
        height: 7px;
    }

    .connection-handle.active {
        border-color: var(--color-primary);
        background: var(--color-primary);
        transform: scale(1.3);
    }

    .connection-handle.active::after {
        background: white;
    }

    .connection-handle.top {
        top: -7px;
        left: 50%;
        transform: translateX(-50%);
    }

    .connection-handle.right {
        right: -7px;
        top: 50%;
        transform: translateY(-50%);
    }

    .connection-handle.bottom {
        bottom: -7px;
        left: 50%;
        transform: translateX(-50%);
    }

    .connection-handle.left {
        left: -7px;
        top: 50%;
        transform: translateY(-50%);
    }

    /* Connection Lines (SVG) */
    .connections-svg {
        position: absolute;
        top: 0;
        left: 0;
        pointer-events: none;
        z-index: 0;
        overflow: visible;
    }

    .connection-line {
        fill: none;
        stroke: var(--color-border);
        stroke-width: 2.5;
        pointer-events: stroke;
        cursor: pointer;
        transition: stroke 0.15s, stroke-width 0.15s, stroke-dasharray 0.15s;
        stroke-linecap: round;
    }

    .connection-line:hover {
        stroke: var(--color-priority-1);
        stroke-width: 4;
        stroke-dasharray: 5, 3;
    }

    .connection-line-drawing {
        fill: none;
        stroke: var(--color-primary);
        stroke-width: 2.5;
        stroke-dasharray: 8, 4;
        pointer-events: none;
        stroke-linecap: round;
        animation: dashAnimation 1s linear infinite;
    }

    @keyframes dashAnimation {
        to {
            stroke-dashoffset: -12;
        }
    }

    /* Sections */
    .onenote-section {
        margin-top: 32px;
        padding-top: 24px;
        border-top: 1px solid var(--color-divider);
    }

    .onenote-section-header {
        display: flex;
        align-items: center;
        gap: 8px;
        margin-bottom: 16px;
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .section-icon {
        font-size: 16px;
    }

    /* Subtasks */
    .onenote-subtask-list {
        list-style: none;
        padding: 0;
        margin: 0 0 12px 0;
    }

    .onenote-subtask-item {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 8px 0;
        cursor: pointer;
        transition: background-color 0.15s;
        border-bottom: 1px solid var(--color-divider);
    }

    .onenote-subtask-item:last-child {
        border-bottom: none;
    }

    .onenote-subtask-item:hover {
        background: var(--color-bg-hover);
        padding-left: 8px;
        padding-right: 8px;
        border-radius: var(--button-radius);
    }

    .onenote-checkbox {
        width: 20px;
        height: 20px;
        border-radius: var(--button-radius);
        border: 1.5px solid var(--color-priority-4);
        background: color-mix(in srgb, var(--color-priority-4) 15%, transparent);
        display: flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
        transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
        cursor: pointer;
        position: relative;
    }

    .onenote-checkbox:hover {
        border-color: var(--color-priority-4);
        background: color-mix(in srgb, var(--color-priority-4) 20%, transparent);
    }

    .onenote-checkbox.checked {
        background: var(--color-priority-4);
        border-color: var(--color-priority-4);
    }

    .onenote-checkbox .checkmark {
        color: white;
        font-size: 12px;
        font-weight: bold;
    }

    .onenote-subtask-item span {
        font-size: 14px;
        color: var(--color-text-primary);
        transition: all 0.2s;
    }

    .onenote-subtask-item span.checked {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    .onenote-add-row {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px;
        border-radius: 6px;
        transition: background-color 0.15s;
    }

    .onenote-add-row:hover {
        background: var(--color-bg-hover);
    }

    .add-subtask-plus {
        width: 24px;
        height: 24px;
        border-radius: 50%;
        background: var(--color-bg-hover);
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 18px;
        font-weight: 300;
        flex-shrink: 0;
    }

    .onenote-add-row input {
        flex: 1;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 14px;
        padding: 4px 8px;
    }

    .onenote-add-row input:focus {
        outline: none;
    }

    /* Comments */
    .onenote-comments-container {
        margin-top: 12px;
    }

    /* Sidebar */
    .onenote-sidebar {
        padding: 20px;
        overflow-y: auto;
        background: var(--color-bg-sidebar);
    }

    .sidebar-section {
        margin-bottom: 24px;
    }

    .sidebar-title {
        font-size: 12px;
        font-weight: 700;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
        margin: 0 0 12px 0;
    }

    .sidebar-field {
        margin-bottom: 16px;
        position: relative;
    }

    .sidebar-label {
        display: block;
        font-size: 12px;
        font-weight: 600;
        color: var(--color-text-secondary);
        margin-bottom: 6px;
    }

    .sidebar-select {
        width: 100%;
        padding: 8px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        transition: all 0.15s;
    }

    .sidebar-select:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .sidebar-select.priority-select option[value="1"] { color: var(--color-priority-1); }
    .sidebar-select.priority-select option[value="2"] { color: var(--color-priority-2); }
    .sidebar-select.priority-select option[value="3"] { color: var(--color-priority-3); }
    .sidebar-select.priority-select option[value="4"] { color: var(--color-priority-4); }

    .sidebar-date-btn {
        width: 100%;
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        transition: all 0.15s;
        text-align: left;
    }

    .sidebar-date-btn:hover {
        border-color: var(--color-primary);
        background: var(--color-bg-hover);
    }

    .date-icon {
        font-size: 16px;
    }

    .no-date {
        color: var(--color-text-secondary);
        font-style: italic;
    }

    .sidebar-time-row {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .sidebar-time-input {
        flex: 1;
        padding: 8px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
    }

    .sidebar-clear-btn {
        width: 28px;
        height: 28px;
        border-radius: 50%;
        border: none;
        background: var(--color-bg-hover);
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 12px;
        transition: all 0.15s;
    }

    .sidebar-clear-btn:hover {
        background: var(--color-priority-1);
        color: white;
    }

    .sidebar-recurrence-btn {
        width: 100%;
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        transition: all 0.15s;
        text-align: left;
        justify-content: space-between;
    }

    .sidebar-recurrence-btn:hover {
        border-color: var(--color-primary);
    }

    .recurrence-icon {
        font-size: 16px;
    }

    .recurrence-text {
        flex: 1;
    }

    .no-recurrence {
        color: var(--color-text-secondary);
        font-style: italic;
    }

    .recurrence-dropdown-menu {
        margin-top: 8px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        box-shadow: var(--shadow-floating);
        overflow: hidden;
    }

    .recurrence-option {
        width: 100%;
        padding: 8px 12px;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 13px;
        cursor: pointer;
        text-align: left;
        transition: background-color 0.15s;
    }

    .recurrence-option:hover {
        background: var(--color-bg-hover);
    }

    .recurrence-option.selected {
        background: var(--color-bg-active);
        color: var(--color-text-active);
        font-weight: 600;
    }

    .sidebar-divider {
        height: 1px;
        background: var(--color-border);
        margin: 20px 0;
    }

    /* Tags */
    .tags-container {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
        margin-bottom: 8px;
    }

    .tag-chip {
        display: inline-flex;
        align-items: center;
        gap: 4px;
        padding: 4px 10px;
        background: color-mix(in srgb, var(--color-priority-2) 15%, transparent);
        color: var(--color-priority-2);
        border: 1px solid color-mix(in srgb, var(--color-priority-2) 30%, transparent);
        border-radius: 16px;
        font-size: 12px;
        font-weight: 500;
    }

    .tag-remove {
        width: 16px;
        height: 16px;
        border-radius: 50%;
        border: none;
        background: transparent;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 10px;
        transition: all 0.15s;
    }

    .tag-remove:hover {
        background: var(--color-priority-1);
        color: white;
    }

    .sidebar-tag-input {
        width: 100%;
        padding: 8px 12px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 13px;
    }

    .sidebar-tag-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    /* Attachments */
    .sidebar-attachment-btn {
        display: block;
        width: 100%;
        padding: 10px 12px;
        border-radius: 6px;
        border: 1px dashed var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-secondary);
        font-size: 13px;
        cursor: pointer;
        text-align: center;
        transition: all 0.15s;
    }

    .sidebar-attachment-btn:hover {
        border-color: var(--color-primary);
        color: var(--color-primary);
        background: var(--color-bg-hover);
    }

    .sidebar-attachment-list {
        list-style: none;
        padding: 0;
        margin: 12px 0 0 0;
    }

    .attachment-item {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px;
        border-radius: 6px;
        background: var(--color-bg-base);
        margin-bottom: 6px;
        font-size: 12px;
    }

    .attachment-icon {
        font-size: 14px;
    }

    .attachment-name {
        color: var(--color-text-primary);
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    /* Footer */
    .modal-footer.onenote-footer {
        padding: 16px 24px;
        border-top: 1px solid var(--color-divider);
        display: flex;
        justify-content: flex-end;
        gap: 12px;
        background: var(--color-bg-base);
    }

    .btn-cancel {
        padding: 10px 24px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: 14px;
        cursor: pointer;
        transition: all 0.15s;
    }

    .btn-cancel:hover {
        background: var(--color-bg-hover);
        border-color: var(--color-primary);
    }

    .btn-save {
        padding: 10px 24px;
        border-radius: 6px;
        border: none;
        background: var(--color-primary);
        color: var(--color-text-on-primary);
        font-size: 14px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
    }

    .btn-save:hover {
        opacity: 0.9;
        transform: translateY(-1px);
    }

    /* Responsive */
    @media (max-width: 768px) {
        .modal-body.onenote-layout {
            grid-template-columns: 1fr;
        }

        .onenote-sidebar {
            border-top: 1px solid var(--color-divider);
        }

        .modal-container.onenote-style {
            height: 95vh;
            max-width: 100%;
        }

        /* On small screens, make description take full height */
        .onenote-main {
            max-height: none;
            height: calc(95vh - 180px); /* Account for header, tabs, and footer */
        }

        .view-content {
            height: 100%;
        }

        .view-content > div {
            height: 100%;
        }

        .markdown-view {
            height: 100%;
        }

        .markdown-editor,
        .markdown-preview {
            flex: 1;
            min-height: 0;
            height: 100%;
        }

        /* Hide mindmap tab on small screens */
        .view-tab:nth-child(2) {
            display: none;
        }
    }

    /* Attachment Item */
    .attachment-item {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px 10px;
        background: var(--color-bg-hover);
        border-radius: 6px;
        margin-bottom: 6px;
        cursor: pointer;
        transition: all 0.15s;
        border: 1px solid transparent;
    }

    .attachment-item:hover {
        background: var(--color-bg-sidebar);
        border-color: var(--color-border);
    }

    .attachment-item-content {
        flex: 1;
        display: flex;
        align-items: center;
        gap: 8px;
        min-width: 0;
    }

    .attachment-file-icon {
        font-size: 20px;
        flex-shrink: 0;
    }

    .attachment-info {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .attachment-filename {
        font-size: 13px;
        font-weight: 500;
        color: var(--color-text-primary);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .attachment-rename-input {
        width: 100%;
        font-family: inherit;
        font-size: 13px;
        font-weight: 500;
        color: var(--color-text-primary);
        background: var(--color-bg-base);
        border: 1px solid var(--color-primary);
        border-radius: 4px;
        padding: 0px 4px;
        outline: none;
        box-sizing: border-box;
    }

    .attachment-meta {
        font-size: 11px;
        color: var(--color-text-secondary);
        display: flex;
        gap: 8px;
    }

    .attachment-actions {
        display: flex;
        gap: 4px;
        flex-shrink: 0;
    }

    .attachment-action-btn {
        width: 24px;
        height: 24px;
        border-radius: 4px;
        border: none;
        background: transparent;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
        opacity: 0;
    }

    .attachment-item:hover .attachment-action-btn {
        opacity: 1;
    }

    .attachment-action-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-primary);
    }

    .attachment-action-btn.delete:hover {
        color: #dc3545;
    }

    /* Attachment Preview Modal - macOS Finder Style */
    .attachment-preview-backdrop {
        position: fixed;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background: rgba(0, 0, 0, 0.75);
        backdrop-filter: blur(10px);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 9999;
        animation: fadeIn 0.2s ease-out;
    }

    @keyframes fadeIn {
        from { opacity: 0; }
        to { opacity: 1; }
    }

    .attachment-preview-modal {
        background: var(--color-bg-base);
        border-radius: 12px;
        box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
        max-width: 90vw;
        max-height: 90vh;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        animation: slideUp 0.3s ease-out;
    }

    @keyframes slideUp {
        from {
            opacity: 0;
            transform: translateY(20px);
        }
        to {
            opacity: 1;
            transform: translateY(0);
        }
    }

    .attachment-preview-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 12px 16px;
        background: var(--color-bg-sidebar);
        border-bottom: 1px solid var(--color-border);
    }

    .attachment-preview-title {
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-primary);
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .attachment-preview-close {
        width: 28px;
        height: 28px;
        border-radius: 6px;
        border: none;
        background: transparent;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
    }

    .attachment-preview-close:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .attachment-preview-content {
        flex: 1;
        display: flex;
        overflow: hidden;
        min-height: 400px;
        max-height: 70vh;
    }

    .attachment-preview-sidebar {
        width: 220px;
        background: var(--color-bg-sidebar);
        border-right: 1px solid var(--color-border);
        padding: 16px;
        display: flex;
        flex-direction: column;
        gap: 12px;
        overflow-y: auto;
    }

    .attachment-preview-main {
        flex: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        background: #1a1a1a;
        padding: 20px;
        overflow: auto;
    }

    .preview-info-row {
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .preview-info-label {
        font-size: 11px;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .preview-info-value {
        font-size: 13px;
        color: var(--color-text-primary);
        word-break: break-word;
    }

    .attachment-preview-image {
        max-width: 100%;
        max-height: 100%;
        object-fit: contain;
        border-radius: 4px;
    }

    .attachment-preview-pdf {
        width: 100%;
        height: 100%;
        border: none;
    }

    .attachment-preview-generic {
        text-align: center;
        color: var(--color-text-secondary);
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 16px;
    }

    .attachment-preview-generic-icon {
        font-size: 64px;
        opacity: 0.5;
    }

    .attachment-preview-generic-text {
        font-size: 14px;
    }

    .attachment-preview-actions {
        display: flex;
        gap: 8px;
        padding: 12px 16px;
        background: var(--color-bg-sidebar);
        border-top: 1px solid var(--color-border);
    }

    .btn-download {
        padding: 8px 16px;
        border-radius: 6px;
        border: none;
        background: var(--color-primary);
        color: white;
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 6px;
        transition: all 0.15s;
    }

    .btn-download:hover {
        filter: brightness(0.9);
    }

    .btn-delete {
        padding: 8px 16px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: transparent;
        color: #dc3545;
        font-size: 13px;
        font-weight: 600;
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 6px;
        transition: all 0.15s;
    }

    .btn-delete:hover {
        background: #dc3545;
        color: white;
    }

    /* Mobile Tabs and Layout */
    .mobile-tabs {
        display: none;
        width: 100%;
        border-bottom: 1px solid var(--color-border);
        background: var(--color-bg-sidebar);
        z-index: 10;
        flex-shrink: 0;
    }

    .mobile-tab-btn {
        flex: 1;
        padding: 12px;
        text-align: center;
        background: transparent;
        border: none;
        border-bottom: 2px solid transparent;
        color: var(--color-text-secondary);
        font-weight: 500;
        font-size: 14px;
        cursor: pointer;
        transition: all 0.2s;
    }

    .mobile-tab-btn.active {
        color: var(--color-primary);
        border-bottom-color: var(--color-primary);
        font-weight: 600;
        background: var(--color-bg-base);
    }

    @media (max-width: 900px) {
        .modal-body.onenote-layout {
            grid-template-columns: 1fr;
            display: flex;
            flex-direction: column;
        }

        .mobile-tabs {
            display: flex;
        }

        .onenote-main.mobile-hidden, .onenote-sidebar.mobile-hidden {
            display: none !important;
        }

        .onenote-main {
            border-right: none;
            padding: 16px;
        }

        .onenote-sidebar {
            padding: 16px;
        }

        /* On small screens, make description take full height */
        .onenote-main {
            max-height: none;
            height: calc(95vh - 180px); /* Account for header, tabs, and footer */
        }

        .view-content {
            height: 100%;
        }

        .view-content > div {
            height: 100%;
        }

        .markdown-view {
            height: 100%;
        }

        .markdown-editor,
        .markdown-preview {
            flex: 1;
            min-height: 0;
            height: 100%;
        }

        /* Hide mindmap tab on small screens */
        .view-tab:nth-child(2) {
            display: none;
        }
    }

    /* Compact Mode Styling for Sidebar */
    :global(:root[data-compact="true"]) .onenote-sidebar {
        padding: 12px;
        gap: 12px;
    }
    
    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-title {
        margin-bottom: 8px;
        margin-top: 8px;
        font-size: 11px;
    }

    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-field {
        margin-bottom: 8px;
        gap: 4px;
    }

    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-select,
    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-date-btn,
    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-time-input,
    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-recurrence-btn,
    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-attachment-btn {
        padding: 4px 8px;
        font-size: 13px;
        min-height: 28px;
    }

    :global(:root[data-compact="true"]) .onenote-sidebar .sidebar-divider {
        margin: 12px 0;
    }
</style>
