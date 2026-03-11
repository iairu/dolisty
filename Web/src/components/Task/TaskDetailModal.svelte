<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem, Project, RecurrenceRule, CustomField } from '../../lib/types';
  import { activeAdapter } from '../../services/Adapter';
  import DatePicker from './DatePicker.svelte';
  import CommentThread from './CommentThread.svelte';
  import ShortcutHint from '../UI/ShortcutHint.svelte';
  import { RecurrenceService } from '../../lib/RecurrenceService';
  import { sparklesService } from '../../lib/SparklesService';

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

  // Flying paragraph blocks for description - free-form positioned text blocks
  interface FlyingParagraph {
      id: string;
      content: string;
      x: number;
      y: number;
      width: number;
      height: number;
      isMain: boolean; // Main block is undeletable, stays at top by default
      fontSize: number;
      fontWeight: string;
      fontFamily: string;
  }

  interface ParagraphConnection {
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

  // Load saved paragraph layout or initialize with empty main paragraph
  const savedLayout = task._paragraphLayout;
  const savedConnections = task._paragraphConnections || [];
  let flyingParagraphs = $state<FlyingParagraph[]>(
    savedLayout && savedLayout.length > 0
      ? savedLayout.map(layout => ({
          ...layout,
          content: layout.content || ''
        }))
      : [{
          id: 'main-1',
          content: '',
          x: 0,
          y: 0,
          width: 0,
          height: 0,
          isMain: true,
          fontSize: 14,
          fontWeight: 'normal',
          fontFamily: 'inherit'
        }]
  );
  
  let draggedParagraphId = $state<string | null>(null);
  let draggedParagraphOffset = $state<{ dx: number, dy: number } | null>(null);
  let resizingParagraphId = $state<string | null>(null);
  let resizeStartPos = $state<{ x: number, y: number, startWidth: number, startHeight: number } | null>(null);
  let selectedParagraphId = $state<string | null>(null);
  let editorContainerRef: HTMLDivElement | null = null;
  let focusedParagraphId = $state<string | null>(null);
  let paragraphFocusPending = $state(false);
  let editingParagraphId = $state<string | null>(null); // Track which paragraph is in edit mode

  // Canvas pan/zoom state for infinite canvas
  let canvasScale = $state(1);
  let canvasOffsetX = $state(0);
  let canvasOffsetY = $state(0);
  let isPanning = $state(false);
  let panStartPos = $state<{ x: number, y: number } | null>(null);
  let canvasContainerRef: HTMLDivElement | null = null;

  // Tab/View state for main content area
  type MainViewMode = 'markdown' | 'mindmap' | 'subtasks' | 'comments';
  let activeView = $state<MainViewMode>(task._viewMode || 'markdown');

  // Separate markdown content for description (independent of mindmap paragraphs)
  let markdownContent = $state(task.notes || '');

  // Connection state for mind map functionality
  let connections = $state<ParagraphConnection[]>(savedConnections);
  let isConnecting = $state(false);
  let connectionStartId = $state<string | null>(null);
  let connectionStartHandle = $state<'top' | 'right' | 'bottom' | 'left' | null>(null);
  let connectionMousePos = $state<{ x: number, y: number } | null>(null);

  // Track paragraph dimensions for accurate positioning
  let paragraphDimensions = $state<Map<string, { width: number, height: number }>>(new Map());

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

  onMount(() => {
      // Check if sparkles are enabled in localStorage
      const stored = localStorage.getItem('sparklesEnabled');
      sparklesEnabled = stored !== 'false'; // Default to true

      // Initialize paragraph dimensions after mount
      setTimeout(() => {
          flyingParagraphs.forEach(para => {
              const renderEl = document.querySelector(`.md-render[data-para-id="${para.id}"]`) as HTMLElement;
              if (renderEl) {
                  const rect = renderEl.getBoundingClientRect();
                  updateParagraphDimensions(para.id, rect.width, rect.height + 32);
              }
          });
      }, 100);

      // Center canvas on main paragraph
      setTimeout(() => {
          const mainPara = flyingParagraphs.find(p => p.isMain);
          if (mainPara && canvasContainerRef) {
              const container = canvasContainerRef;
              const containerRect = container.getBoundingClientRect();
              const paraWidth = mainPara.width || containerRect.width;
              const paraHeight = paragraphDimensions.get(mainPara.id)?.height || 100;

              // Center the main paragraph
              canvasOffsetX = (containerRect.width - paraWidth) / 2;
              canvasOffsetY = (containerRect.height - paraHeight) / 2;
          }
      }, 200);
  });

  // Handle canvas zoom with Ctrl+mouse wheel or trackpad pinch
  function handleCanvasWheel(e: WheelEvent) {
      // Ctrl/Cmd + wheel for zoom
      if (e.ctrlKey || e.metaKey || e.deltaY !== 0) {
          e.preventDefault();

          const container = canvasContainerRef;
          if (!container) return;

          const rect = container.getBoundingClientRect();
          const mouseX = e.clientX - rect.left;
          const mouseY = e.clientY - rect.top;

          // Calculate zoom factor (trackpad has smaller delta values)
          const zoomFactor = e.deltaY > 0 ? 0.9 : 1.1;
          const newScale = Math.min(Math.max(canvasScale * zoomFactor, 0.1), 5);

          // Adjust offset to zoom toward mouse position
          const scaleRatio = newScale / canvasScale;
          canvasOffsetX = mouseX - (mouseX - canvasOffsetX) * scaleRatio;
          canvasOffsetY = mouseY - (mouseY - canvasOffsetY) * scaleRatio;
          canvasScale = newScale;
      }
  }

  // Handle canvas panning - right click drag or middle mouse or space+drag
  function handleCanvasMouseDown(e: MouseEvent) {
      // Right click (button 2), middle mouse (button 1), or Alt+left click
      if (e.button === 1 || e.button === 2 || (e.button === 0 && e.altKey)) {
          e.preventDefault();
          isPanning = true;
          panStartPos = { x: e.clientX - canvasOffsetX, y: e.clientY - canvasOffsetY };
          if (canvasContainerRef) {
              canvasContainerRef.classList.add('panning');
          }
      }
  }

  function handleCanvasMouseMove(e: MouseEvent) {
      if (isPanning && panStartPos) {
          canvasOffsetX = e.clientX - panStartPos.x;
          canvasOffsetY = e.clientY - panStartPos.y;
      }
  }

  function handleCanvasMouseUp(e: MouseEvent) {
      if (isPanning) {
          isPanning = false;
          panStartPos = null;
          if (canvasContainerRef) {
              canvasContainerRef.classList.remove('panning');
          }
      }
  }

  // Pinch zoom support for touch devices
  let initialPinchDistance = $state(0);
  let initialPinchScale = $state(1);

  function handleTouchStart(e: TouchEvent) {
      if (e.touches.length === 2) {
          const dx = e.touches[0].clientX - e.touches[1].clientX;
          const dy = e.touches[0].clientY - e.touches[1].clientY;
          initialPinchDistance = Math.sqrt(dx * dx + dy * dy);
          initialPinchScale = canvasScale;
      }
  }

  function handleTouchMove(e: TouchEvent) {
      if (e.touches.length === 2 && initialPinchDistance > 0) {
          e.preventDefault();
          const dx = e.touches[0].clientX - e.touches[1].clientX;
          const dy = e.touches[0].clientY - e.touches[1].clientY;
          const distance = Math.sqrt(dx * dx + dy * dy);
          const scaleRatio = distance / initialPinchDistance;
          canvasScale = Math.min(Math.max(initialPinchScale * scaleRatio, 0.25), 3);
      }
  }

  function handleTouchEnd() {
      initialPinchDistance = 0;
  }

  function resetCanvasView() {
      canvasScale = 1;
      canvasOffsetX = 0;
      canvasOffsetY = 0;
  }

  // Focus new paragraph textarea when added
  $effect(() => {
      if (paragraphFocusPending && focusedParagraphId) {
          const textarea = document.querySelector(`textarea[data-para-id="${focusedParagraphId}"]`) as HTMLTextAreaElement;
          if (textarea) {
              textarea.focus();
              textarea.select();
          }
          paragraphFocusPending = false;
      }
  });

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

  // Flying paragraph management
  function addFlyingParagraph(x?: number, y?: number) {
      const container = editorContainerRef;
      const newX = x ?? (container ? container.clientWidth / 2 - 150 : 100);
      const newY = y ?? (container ? container.clientHeight / 2 - 50 : 100);

      const newParagraph: FlyingParagraph = {
          id: `para-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
          content: '', // Start with empty content
          x: newX,
          y: newY,
          width: 0, // Auto-size
          height: 0, // Auto-size
          isMain: false,
          fontSize: 14,
          fontWeight: 'normal',
          fontFamily: 'inherit'
      };
      flyingParagraphs = [...flyingParagraphs, newParagraph];

      // Select and focus the new paragraph
      selectedParagraphId = newParagraph.id;
      focusedParagraphId = newParagraph.id;
      paragraphFocusPending = true;

      syncNotes();
  }

  function updateParagraphContent(id: string, content: string) {
      flyingParagraphs = flyingParagraphs.map(p =>
          p.id === id ? { ...p, content } : p
      );
      // Don't auto-delete empty paragraphs - they stay with blinking cursor
      // Only delete when explicitly requested via delete button or Delete key
      syncNotes();
  }

  function deleteFlyingParagraph(id: string) {
      const para = flyingParagraphs.find(p => p.id === id);
      if (para?.isMain) return; // Cannot delete main paragraph
      // Also remove connections to/from this paragraph
      connections = connections.filter(c => c.fromId !== id && c.toId !== id);
      flyingParagraphs = flyingParagraphs.filter(p => p.id !== id);
      syncNotes();
  }

  // Connection management for mind map
  function startConnection(e: MouseEvent, paraId: string, handle: 'top' | 'right' | 'bottom' | 'left') {
      e.stopPropagation();
      isConnecting = true;
      connectionStartId = paraId;
      connectionStartHandle = handle;
      const container = editorContainerRef;
      if (container) {
          const rect = container.getBoundingClientRect();
          connectionMousePos = {
              x: e.clientX - rect.left,
              y: e.clientY - rect.top
          };
      }
  }

  function completeConnection(e: MouseEvent, paraId: string, handle: 'top' | 'right' | 'bottom' | 'left') {
      e.stopPropagation();
      if (isConnecting && connectionStartId && connectionStartId !== paraId) {
          // Calculate exact coordinates for both ends
          const startPara = flyingParagraphs.find(p => p.id === connectionStartId);
          const endPara = flyingParagraphs.find(p => p.id === paraId);
          
          if (startPara && endPara) {
              const startPos = getHandlePosition(startPara, connectionStartHandle!);
              const endPos = getHandlePosition(endPara, handle);
              
              // Create new connection with stored coordinates
              const newConnection: ParagraphConnection = {
                  id: `conn-${Date.now()}`,
                  fromId: connectionStartId,
                  toId: paraId,
                  fromHandle: connectionStartHandle!,
                  toHandle: handle,
                  fromX: startPos.x,
                  fromY: startPos.y,
                  toX: endPos.x,
                  toY: endPos.y
              };
              connections = [...connections, newConnection];
          }
      }
      isConnecting = false;
      connectionStartId = null;
      connectionStartHandle = null;
      connectionMousePos = null;
  }

  function cancelConnection() {
      isConnecting = false;
      connectionStartId = null;
      connectionStartHandle = null;
      connectionMousePos = null;
  }

  function deleteConnection(connectionId: string) {
      connections = connections.filter(c => c.id !== connectionId);
  }

  function getHandlePosition(para: FlyingParagraph, handle: 'top' | 'right' | 'bottom' | 'left') {
      const dims = paragraphDimensions.get(para.id);
      const width = dims?.width || para.width || 200;
      const height = Math.max(dims?.height || para.height || 30, 18); // Minimum 18px height
      
      switch (handle) {
          case 'top':
              return { x: para.x + width / 2, y: para.y };
          case 'right':
              return { x: para.x + width, y: para.y + height / 2 };
          case 'bottom':
              return { x: para.x + width / 2, y: para.y + height };
          case 'left':
              return { x: para.x, y: para.y + height / 2 };
      }
  }

  function startParagraphDrag(e: MouseEvent, id: string) {
      e.preventDefault();
      e.stopPropagation();
      const para = flyingParagraphs.find(p => p.id === id);
      if (!para) return;

      draggedParagraphId = id;

      // Calculate offset from mouse to paragraph position (accounting for canvas zoom/pan)
      const container = canvasContainerRef;
      if (container) {
          const rect = container.getBoundingClientRect();
          // Convert screen coordinates to canvas coordinates
          const canvasX = (e.clientX - rect.left - canvasOffsetX) / canvasScale;
          const canvasY = (e.clientY - rect.top - canvasOffsetY) / canvasScale;
          draggedParagraphOffset = {
              dx: canvasX - para.x,
              dy: canvasY - para.y
          };
      }
  }

  function handleParagraphDrop(e: MouseEvent, id: string) {
      e.stopPropagation();
      draggedParagraphId = null;
      draggedParagraphOffset = null;
  }

  function handleGlobalMouseMove(e: MouseEvent) {
      // Handle paragraph dragging (accounting for canvas zoom/pan)
      if (draggedParagraphId && draggedParagraphOffset) {
          const container = canvasContainerRef;
          if (container) {
              const rect = container.getBoundingClientRect();
              // Convert screen coordinates to canvas coordinates
              const canvasX = (e.clientX - rect.left - canvasOffsetX) / canvasScale;
              const canvasY = (e.clientY - rect.top - canvasOffsetY) / canvasScale;
              const newX = canvasX - draggedParagraphOffset.dx;
              const newY = canvasY - draggedParagraphOffset.dy;

              flyingParagraphs = flyingParagraphs.map(p =>
                  p.id === draggedParagraphId ? { ...p, x: newX, y: newY } : p
              );
          }
      }

      // Handle paragraph resizing
      if (resizingParagraphId && resizeStartPos) {
          const para = flyingParagraphs.find(p => p.id === resizingParagraphId);
          if (para) {
              const deltaX = (e.clientX - resizeStartPos.x) / canvasScale;
              const deltaY = (e.clientY - resizeStartPos.y) / canvasScale;
              flyingParagraphs = flyingParagraphs.map(p =>
                  p.id === resizingParagraphId
                      ? {
                          ...p,
                          width: Math.max(100, (resizeStartPos.startWidth || 200) + deltaX),
                          height: Math.max(50, (resizeStartPos.startHeight || 100) + deltaY)
                        }
                      : p
              );
          }
      }

      // Update connection mouse position (accounting for canvas zoom/pan)
      if (isConnecting && canvasContainerRef) {
          const rect = canvasContainerRef.getBoundingClientRect();
          connectionMousePos = {
              x: (e.clientX - rect.left - canvasOffsetX) / canvasScale,
              y: (e.clientY - rect.top - canvasOffsetY) / canvasScale
          };
      }
  }

  function handleGlobalMouseUp() {
      if (draggedParagraphId) {
          handleParagraphDrop({ stopPropagation: () => {} } as MouseEvent, draggedParagraphId);
          // Update connection coordinates after drag
          updateConnectionCoordinates(draggedParagraphId);
      }
      if (resizingParagraphId) {
          // Update connection coordinates after resize
          updateConnectionCoordinates(resizingParagraphId);
      }
      resizingParagraphId = null;
      resizeStartPos = null;
      if (isConnecting) {
          cancelConnection();
      }
  }

  // Update connection coordinates when paragraph moves or resizes
  function updateConnectionCoordinates(paraId: string) {
      const para = flyingParagraphs.find(p => p.id === paraId);
      if (!para) return;
      
      connections = connections.map(conn => {
          let updated = false;
          let newFromX = conn.fromX;
          let newFromY = conn.fromY;
          let newToX = conn.toX;
          let newToY = conn.toY;
          
          if (conn.fromId === paraId) {
              const pos = getHandlePosition(para, conn.fromHandle);
              newFromX = pos.x;
              newFromY = pos.y;
              updated = true;
          }
          
          if (conn.toId === paraId) {
              const pos = getHandlePosition(para, conn.toHandle);
              newToX = pos.x;
              newToY = pos.y;
              updated = true;
          }
          
          return updated ? { ...conn, fromX: newFromX, fromY: newFromY, toX: newToX, toY: newToY } : conn;
      });
  }

  function handleResizeStart(e: MouseEvent, id: string) {
      e.stopPropagation();
      const para = flyingParagraphs.find(p => p.id === id);
      if (!para) return;

      resizingParagraphId = id;
      resizeStartPos = {
          x: e.clientX,
          y: e.clientY,
          startWidth: para.width || 200,
          startHeight: para.height || 100
      };

      // Update connection coordinates after resize ends (handled in mouseup)
  }

  function updateParagraphDimensions(id: string, width: number, height: number) {
      paragraphDimensions.set(id, { width, height });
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

  function selectParagraph(id: string) {
      selectedParagraphId = id;
  }

  function updateParagraphStyle(id: string, updates: Partial<FlyingParagraph>) {
      flyingParagraphs = flyingParagraphs.map(p => 
          p.id === id ? { ...p, ...updates } : p
      );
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

      // Save paragraph layout data (positions, sizes, styles, and content for all paragraphs)
      const paragraphLayout = flyingParagraphs.map(p => ({
          id: p.id,
          isMain: p.isMain,
          x: p.x,
          y: p.y,
          width: p.width,
          height: p.height,
          fontSize: p.fontSize,
          fontWeight: p.fontWeight,
          fontFamily: p.fontFamily,
          content: p.content
      }));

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
          _paragraphLayout: paragraphLayout,
          _paragraphConnections: connections,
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
</script>

<svelte:window 
    onkeydown={(e) => {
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
        // Delete selected paragraph with Delete key
        if (e.key === 'Delete' && selectedParagraphId) {
            deleteFlyingParagraph(selectedParagraphId);
            selectedParagraphId = null;
        }
    }}
    onmousemove={handleGlobalMouseMove}
    onmouseup={handleGlobalMouseUp}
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
            <!-- Left Column: Main Content -->
            <div class="onenote-main">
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
                            <textarea
                                class="markdown-editor"
                                bind:value={markdownContent}
                                placeholder="Write your description in markdown..."
                            ></textarea>
                        </div>
                    {/if}

                    <!-- Mind Map View -->
                    {#if activeView === 'mindmap'}
                        <div class="mindmap-view">
                            <!-- Infinite canvas container with pan/zoom -->
                            <div
                                class="canvas-container"
                                bind:this={canvasContainerRef}
                                onwheel={handleCanvasWheel}
                                onmousedown={handleCanvasMouseDown}
                                onmousemove={handleCanvasMouseMove}
                                onmouseup={handleCanvasMouseUp}
                                onmouseleave={handleCanvasMouseUp}
                                ontouchstart={handleTouchStart}
                                ontouchmove={handleTouchMove}
                                ontouchend={handleTouchEnd}
                            >
                                <!-- Canvas content with transform -->
                                <div
                                    class="canvas-content"
                                    style="transform: translate({canvasOffsetX}px, {canvasOffsetY}px) scale({canvasScale}); transform-origin: 0 0;"
                                >
                                    <!-- Flying paragraphs container - absolute positioning for free movement -->
                                    <div
                                        class="flying-paragraphs-container"
                                        bind:this={editorContainerRef}
                                        onmousemove={handleGlobalMouseMove}
                                        onmouseup={handleGlobalMouseUp}
                                        onmouseleave={handleGlobalMouseUp}
                                        onclick={(e) => {
                                            // Deselect on background click and cancel connection
                                            if (e.target === e.currentTarget) {
                                                selectedParagraphId = null;
                                                if (isConnecting) cancelConnection();
                                            }
                                        }}
                                    >
                        <!-- SVG layer for connection lines (rendered first to be behind paragraphs) -->
                        <svg class="connections-svg" width="100%" height="100%" style="position: absolute; top: 0; left: 0; pointer-events: none; z-index: 0;">
                            {#each connections as conn (conn.id)}
                                {#if conn.fromX !== undefined && conn.fromY !== undefined && conn.toX !== undefined && conn.toY !== undefined}
                                    <!-- Use stored coordinates for persistent rendering -->
                                    <path
                                        class="connection-line"
                                        d="M {conn.fromX} {conn.fromY} C {conn.fromX} {(conn.fromY + conn.toY) / 2}, {conn.toX} {(conn.fromY + conn.toY) / 2}, {conn.toX} {conn.toY}"
                                        onclick={(e) => {
                                            e.stopPropagation();
                                            if (selectedParagraphId) deleteConnection(conn.id);
                                        }}
                                        style="pointer-events: stroke;"
                                    />
                                {:else}
                                    <!-- Fallback: calculate positions dynamically (for old connections without stored coords) -->
                                    {@const fromPara = flyingParagraphs.find(p => p.id === conn.fromId)}
                                    {@const toPara = flyingParagraphs.find(p => p.id === conn.toId)}
                                    {@const fromPos = fromPara ? getHandlePosition(fromPara, conn.fromHandle) : null}
                                    {@const toPos = toPara ? getHandlePosition(toPara, conn.toHandle) : null}
                                    {#if fromPos && toPos}
                                        <path
                                            class="connection-line"
                                            d="M {fromPos.x} {fromPos.y} C {fromPos.x} {(fromPos.y + toPos.y) / 2}, {toPos.x} {(fromPos.y + toPos.y) / 2}, {toPos.x} {toPos.y}"
                                            onclick={(e) => {
                                                e.stopPropagation();
                                                if (selectedParagraphId) deleteConnection(conn.id);
                                            }}
                                            style="pointer-events: stroke;"
                                        />
                                    {/if}
                                {/if}
                            {/each}
                            {#if isConnecting && connectionStartId && connectionMousePos}
                                {@const startPara = flyingParagraphs.find(p => p.id === connectionStartId)}
                                {@const startPos = startPara ? getHandlePosition(startPara, connectionStartHandle!) : null}
                                {#if startPos}
                                    <line
                                        class="connection-line-drawing"
                                        x1={startPos.x} y1={startPos.y}
                                        x2={connectionMousePos.x} y2={connectionMousePos.y}
                                    />
                                {/if}
                            {/if}
                        </svg>

                        {#each flyingParagraphs as para (para.id)}
                            <div
                                class="flying-paragraph"
                                class:selected={selectedParagraphId === para.id}
                                class:is-main={para.isMain}
                                class:dragging={draggedParagraphId === para.id}
                                style="left: {para.x}px; top: {para.y}px; width: {para.width || 200}px;"
                                onclick={(e) => {
                                    e.stopPropagation();
                                    selectParagraph(para.id);
                                }}
                                onmousedown={(e) => {
                                    if (e.button === 0) {
                                        // Left click - prepare for drag (works for all paragraphs including main)
                                        const handle = e.target as HTMLElement;
                                        if (!handle.closest('.connection-handle') &&
                                            !handle.closest('.paragraph-resize-handle') &&
                                            !handle.closest('.paragraph-delete-btn') &&
                                            !handle.closest('textarea') &&
                                            !handle.closest('.md-render')) {
                                            startParagraphDrag(e, para.id);
                                        }
                                    }
                                }}
                            >
                                <!-- Connection handles (shown when connecting or selected) -->
                                <div class="connection-handles" class:show={isConnecting || selectedParagraphId === para.id}>
                                    <div
                                        class="connection-handle top"
                                        class:active={isConnecting && connectionStartId === para.id && connectionStartHandle === 'top'}
                                        onmousedown={(e) => startConnection(e, para.id, 'top')}
                                        onmouseup={(e) => completeConnection(e, para.id, 'top')}
                                        title="Connect from top"
                                    ></div>
                                    <div
                                        class="connection-handle right"
                                        class:active={isConnecting && connectionStartId === para.id && connectionStartHandle === 'right'}
                                        onmousedown={(e) => startConnection(e, para.id, 'right')}
                                        onmouseup={(e) => completeConnection(e, para.id, 'right')}
                                        title="Connect from right"
                                    ></div>
                                    <div
                                        class="connection-handle bottom"
                                        class:active={isConnecting && connectionStartId === para.id && connectionStartHandle === 'bottom'}
                                        onmousedown={(e) => startConnection(e, para.id, 'bottom')}
                                        onmouseup={(e) => completeConnection(e, para.id, 'bottom')}
                                        title="Connect from bottom"
                                    ></div>
                                    <div
                                        class="connection-handle left"
                                        class:active={isConnecting && connectionStartId === para.id && connectionStartHandle === 'left'}
                                        onmousedown={(e) => startConnection(e, para.id, 'left')}
                                        onmouseup={(e) => completeConnection(e, para.id, 'left')}
                                        title="Connect from left"
                                    ></div>
                                </div>

                                <!-- Drag handle (shown for all paragraphs) -->
                                <div
                                    class="paragraph-drag-handle"
                                    title={para.isMain ? "📌 Main Description Area (drag to move, resize to adjust)" : "Drag to move"}
                                >
                                    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <line x1="8" y1="6" x2="21" y2="6"></line>
                                        <line x1="8" y1="12" x2="21" y2="12"></line>
                                        <line x1="8" y1="18" x2="21" y2="18"></line>
                                    </svg>
                                    {#if para.isMain}
                                        <span class="main-label">Main</span>
                                    {/if}
                                </div>

                                <!-- Content area with markdown rendering -->
                                <div class="paragraph-content-wrapper">
                                    {#if editingParagraphId === para.id}
                                        <!-- Edit mode: textarea -->
                                        <textarea
                                            class="paragraph-textarea paragraph-textarea-edit"
                                            class:empty={para.isMain && !para.content.trim()}
                                            data-para-id={para.id}
                                            value={para.content}
                                            placeholder={para.isMain ? "Start typing your description here... (markdown supported)" : ""}
                                            oninput={(e) => {
                                                updateParagraphContent(para.id, e.currentTarget.value);
                                                // Auto-expand textarea height
                                                e.currentTarget.style.height = 'auto';
                                                const newHeight = Math.max(e.currentTarget.scrollHeight, 18);
                                                e.currentTarget.style.height = newHeight + 'px';
                                                // Update paragraph dimensions for connection line positioning
                                                const rect = e.currentTarget.getBoundingClientRect();
                                                if (rect) {
                                                    updateParagraphDimensions(para.id, rect.width + 16, rect.height + 32);
                                                }
                                            }}
                                            onblur={(e) => {
                                                editingParagraphId = null;
                                                // Update dimensions after switching to render mode
                                                setTimeout(() => {
                                                    const renderEl = document.querySelector(`.md-render[data-para-id="${para.id}"]`) as HTMLElement;
                                                    if (renderEl) {
                                                        const rect = renderEl.getBoundingClientRect();
                                                        updateParagraphDimensions(para.id, rect.width, rect.height + 32);
                                                    }
                                                }, 50);
                                            }}
                                            style="font-size: {para.fontSize}px; font-weight: {para.fontWeight}; font-family: {para.fontFamily};"
                                            onclick={(e) => e.stopPropagation()}
                                            autofocus
                                        ></textarea>
                                    {:else}
                                        <!-- Render mode: rendered markdown -->
                                        <div
                                            class="md-render"
                                            data-para-id={para.id}
                                            onclick={(e) => {
                                                e.stopPropagation();
                                                selectParagraph(para.id);
                                                editingParagraphId = para.id;
                                            }}
                                            ondblclick={(e) => {
                                                e.stopPropagation();
                                                editingParagraphId = para.id;
                                            }}
                                        >
                                            {#if para.content.trim()}
                                                {@html parseMarkdown(para.content)}
                                            {:else if para.isMain}
                                                <span class="md-placeholder">Start typing your description here... (markdown supported)</span>
                                            {:else}
                                                <span class="md-placeholder">Empty paragraph (click to edit)</span>
                                            {/if}
                                        </div>
                                    {/if}
                                </div>

                                <!-- Resize handle (shown for all paragraphs) -->
                                <div
                                    class="paragraph-resize-handle"
                                    onmousedown={(e) => handleResizeStart(e, para.id)}
                                    title="Drag to resize"
                                >
                                    <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <line x1="22" y1="22" x2="11" y2="22"></line>
                                        <line x1="22" y1="22" x2="22" y2="11"></line>
                                    </svg>
                                </div>

                                <!-- Delete button (only for non-main paragraphs, shown on hover/select) -->
                                {#if !para.isMain && selectedParagraphId === para.id}
                                    <button
                                        class="paragraph-delete-btn"
                                        onclick={(e) => {
                                            e.stopPropagation();
                                            deleteFlyingParagraph(para.id);
                                            selectedParagraphId = null;
                                        }}
                                        title="Delete paragraph (or press Delete key)"
                                    >
                                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                            <line x1="18" y1="6" x2="6" y2="18"></line>
                                            <line x1="6" y1="6" x2="18" y2="18"></line>
                                        </svg>
                                    </button>
                                {/if}
                            </div>
                        {/each}

                        <!-- Floating Add Button (bottom right corner) -->
                        <button
                            class="floating-add-btn"
                            onclick={() => addFlyingParagraph()}
                            title="Add flying paragraph (Ctrl+Click to add at specific location)"
                        >
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <line x1="12" y1="5" x2="12" y2="19"></line>
                                <line x1="5" y1="12" x2="19" y2="12"></line>
                            </svg>
                        </button>
                    </div>
                        </div>
                    </div>
                    </div>
                    {/if}

                    <!-- Subtasks View -->
                    {#if activeView === 'subtasks'}
                        <div class="subtasks-view">
                            <ul class="subtasks-list">
                                {#each subtasks as sub (sub.id)}
                                    <li class="subtask-item" onclick={(e) => {
                                        if (!sub.isChecked) triggerSparkles(e);
                                        ontoggleSubtask(sub);
                                    }}>
                                        <div class="subtask-checkbox" class:checked={sub.isChecked}>
                                            {#if sub.isChecked}<span class="checkmark">✓</span>{/if}
                                        </div>
                                        <span class:checked={sub.isChecked}>{sub.title}</span>
                                    </li>
                                {/each}
                            </ul>
                            <div class="add-subtask-row-fixed">
                                <span class="add-subtask-plus">+</span>
                                <input
                                    type="text"
                                    bind:value={newSubtaskTitle}
                                    placeholder="Add a subtask"
                                    id="new-subtask-input"
                                    onkeydown={(e) => e.key === 'Enter' && addSubtask()}
                                />
                            </div>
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
                                />
                            </div>
                        </div>
                    {/if}
                </div>
            </div>

            <!-- Right Column: Metadata Sidebar -->
            <div class="onenote-sidebar">
                <div class="sidebar-section">
                    <h4 class="sidebar-title">Details</h4>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Project</label>
                        <select class="sidebar-select" bind:value={projectId}>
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
                            onselect={(e) => { dueDateStr = e.detail.date; isDatePickerOpen = false; }}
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
                            />
                            {#if timeStr}
                                <button class="sidebar-clear-btn" onclick={() => { timeStr = ''; }}>✕</button>
                            {/if}
                        </div>
                    </div>

                    <div class="sidebar-field">
                        <label class="sidebar-label">Priority</label>
                        <select class="sidebar-select priority-select" bind:value={priority}>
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
                                {#each attachments as attId}
                                    <li class="attachment-item">
                                        <span class="attachment-icon">📎</span>
                                        <span class="attachment-name">Attachment {attId.slice(0, 8)}</span>
                                    </li>
                                {/each}
                            </ul>
                        {/if}
                    </div>
                </div>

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

<style>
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

    .subtasks-view {
        position: relative;
        display: flex;
        flex-direction: column;
    }

    .subtasks-list-wrapper {
        flex: 1;
        overflow-y: auto;
        padding-right: 4px;
    }

    .subtasks-list {
        list-style: none;
        padding: 0;
        margin: 0;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .add-subtask-row-fixed {
        position: sticky;
        bottom: 0;
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 12px;
        background: var(--color-bg-base);
        border-radius: 8px;
        border: 1px solid var(--color-border);
        box-shadow: 0 -2px 8px rgba(0, 0, 0, 0.1);
        z-index: 10;
        margin-top: 8px;
        flex-shrink: 0;
    }

    .add-subtask-row-fixed:hover {
        background: var(--color-bg-hover);
        border-color: var(--color-primary);
    }

    .add-subtask-row-fixed input {
        flex: 1;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: 14px;
        padding: 4px 8px;
    }

    .add-subtask-row-fixed input:focus {
        outline: none;
    }

    .add-subtask-row {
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
            max-height: 300px;
        }

        .modal-container.onenote-style {
            height: 95vh;
            max-width: 100%;
        }
    }
</style>
