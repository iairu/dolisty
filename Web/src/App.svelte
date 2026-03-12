<script lang="ts">
  import { onMount } from 'svelte';
  import { activeAdapter } from './services/Adapter';
  import { SearchIndex } from './services/SearchIndex';
  import { SoundService } from './services/SoundService';
  import { HLC } from './lib/HLC';
  import { DataService } from './services/DataService';
  import { CloudStorage } from './services/CloudStorage';
  import type { TodoItem, Project, Section, ProjectGroup } from './lib/types';
  import type { ParsedInput } from './lib/SmartInput/InputParser';
  import { RecurrenceService } from './lib/RecurrenceService';
  
  // Components
  import Sidebar from './components/Layout/Sidebar.svelte';
  import MainView from './components/Layout/MainView.svelte';
  import TaskInput from './components/Task/TaskInput.svelte';
  import ListView from './components/Views/ListView.svelte';
  import KanbanView from './components/Views/KanbanView.svelte';
  import CalendarView from './components/Views/CalendarView.svelte';
  import UpcomingView from './components/Views/UpcomingView.svelte';
  import GroupedListView from './components/Views/GroupedListView.svelte';
  import ProjectView from './components/Views/ProjectView.svelte';
  import KarmaView from './components/Views/KarmaView.svelte';
  import ActivityLog from './components/Views/ActivityLog.svelte';
  import HistoryLog from './components/Views/HistoryLog.svelte';
  import LabelsFiltersView from './components/Views/LabelsFiltersView.svelte';
  import TaskDetailModal from './components/Task/TaskDetailModal.svelte';
  import ThemeSwitcher from './components/Layout/ThemeSwitcher.svelte';
  import SettingsView from './components/Layout/SettingsView.svelte';
  import ContextMenu from './components/Task/ContextMenu.svelte';
  import GlobalQuickAdd from './components/Modals/GlobalQuickAdd.svelte';
  import CircularProgress from './components/UI/CircularProgress.svelte';
  import KeyboardCheatsheet from './components/Modals/KeyboardCheatsheet.svelte';
  import ConfirmationModal from './components/Modals/ConfirmationModal.svelte';
  import ShortcutHint from './components/UI/ShortcutHint.svelte';
  import BulkActionBar from './components/UI/BulkActionBar.svelte';
  import { shortcutManager } from './lib/ShortcutManager';
  import { historyManager } from './lib/HistoryManager';
  import { karmaNotificationService } from './lib/KarmaNotificationService';
  import { notificationQueueService } from './lib/NotificationQueueService';
  import { AutoExportService } from './services/AutoExportService';

  // Get HLC instance once
  const hlc = HLC.getInstance();

  // Svelte 5 Runes State
  let tasks = $state<TodoItem[]>([]);
  let projects = $state<Project[]>([]);
  let projectGroups = $state<ProjectGroup[]>([]);
  let sections = $state<Section[]>([]);
  let activeProjectId = $state<string | null>('inbox');
  let activeTagId = $state<string | null>(null); // For single tag view (from task click)
  let activeTagIds = $state<string[]>([]); // For multi-tag filtering (from sidebar)
  let viewMode = $state<'list' | 'board' | 'calendar'>('list');
  let isSidebarOpen = $state(window.innerWidth > 768);
  let searchQuery = $state('');
  let editingTask = $state<TodoItem | null>(null);
  let isSettingsOpen = $state(false);
  let isQuickAddOpen = $state(false);
  let isCheatsheetOpen = $state(false);
  let contextMenuData = $state<{ x: number, y: number, task: TodoItem } | null>(null);
  let groupBy = $state<'none' | 'date' | 'priority' | 'project' | 'section'>('date');
  let sortBy = $state<'kanban' | 'date' | 'priority' | 'name'>('kanban');
  // Phase 11-15: extended view routing
  let showKarmaView = $state(false);
  let showActivityLog = $state(false);
  let showHistoryLog = $state(false);
  let showLabelsFilters = $state(false);
  let showCompletedMap = $state<Record<string, boolean>>({});
  let confirmData = $state<{ title: string, message: string, onConfirm: () => void, type?: 'danger' | 'info' } | null>(null);
  let notification = $state<{ message: string, type: 'info' | 'success' } | null>(null);
  let notificationTimeout: ReturnType<typeof setTimeout> | null = null;
  let gameModeEnabled = $state(false);
  
  // Multi-select for bulk actions
  let selectedTaskIds = $state<Set<string>>(new Set());
  let isMultiSelectMode = $derived(selectedTaskIds.size > 0);
  
  // Karma tracking for notifications
  let lastTaskDate = $state<string | null>(null);
  let previousKarmaLevel = $state(1);

  // Matrix theme code generator
  const matrixChars = 'ｦｧｨｩｪｫｬｭｮｯｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝ 1234567890:・.=*+-<>¦｜';
  
  function generateMatrixCode(length: number): string {
      let result = '';
      for (let i = 0; i < length; i++) {
          result += matrixChars.charAt(Math.floor(Math.random() * matrixChars.length));
      }
      return result;
  }
  
  // Generate matrix columns for animation
  const matrixColumns = Array.from({ length: 30 }, (_, i) => ({
      left: i * 3.33,
      duration: 5 + Math.random() * 10,
      delay: Math.random() * 5,
      code: generateMatrixCode(50)
  }));
  
  let isMatrixTheme = $derived(false);
  
  $effect(() => {
      isMatrixTheme = document.documentElement.getAttribute('data-theme') === 'matrix';
  });

  function showConfirm(title: string, message: string, onConfirm: () => void, type: 'danger' | 'info' = 'danger') {
      confirmData = { title, message, onConfirm, type };
  }

  function showNotification(message: string, type: 'info' | 'success' = 'info') {
      if (notificationTimeout) clearTimeout(notificationTimeout);
      notification = { message, type };
      notificationTimeout = setTimeout(() => {
          notification = null;
      }, 2000);
  }

  function setSpecialView(view: 'karma' | 'activity' | 'history' | 'labels' | null) {
      showKarmaView = view === 'karma';
      showActivityLog = view === 'activity';
      showHistoryLog = view === 'history';
      showLabelsFilters = view === 'labels';
  }

  function toggleShowCompleted() {
      const key = activeProjectId || 'inbox';
      showCompletedMap[key] = !showCompletedMap[key];
      CloudStorage.setItem('showCompletedMap', JSON.stringify(showCompletedMap));
  }

  // Derived State (Performance Critical)
  let filteredTasks = $derived.by(() => {
    const isShowingCompleted = activeProjectId ? showCompletedMap[activeProjectId] : showCompletedMap['inbox'];

    // 1. Search Query
    if (searchQuery.trim()) {
        const foundTasks = SearchIndex.getInstance().search(searchQuery);
        return foundTasks.filter(t => (isShowingCompleted || !t.isChecked));
    }

    // 2. Multi-tag Filter (AND logic - all tags must match)
    if (activeTagIds.length > 0) {
        return tasks.filter(t => 
            t.tags && activeTagIds.every(tag => t.tags.includes(tag)) && 
            (isShowingCompleted || !t.isChecked)
        );
    }

    // 3. Single Tag Filter (from clicking tag in task)
    if (activeTagId) {
        return tasks.filter(t => 
            t.tags && t.tags.includes(activeTagId) && 
            (isShowingCompleted || !t.isChecked)
        );
    }

    // 4. Project/View Filtering
    if (activeProjectId === 'today') {
        const today = new Date();
        today.setHours(23, 59, 59, 999);
        return tasks.filter(t => {
            if (!isShowingCompleted && t.isChecked) return false;
            if (!t.dueDate) return false;
            return new Date(t.dueDate) <= today;
        });
    }

    if (activeProjectId === 'upcoming') {
        const today = new Date();
        today.setHours(0,0,0,0);
        return tasks.filter(t => t.dueDate && new Date(t.dueDate) >= today && (isShowingCompleted || !t.isChecked));
    }

    if (activeProjectId === 'inbox' || !activeProjectId) {
         // Inbox = No Project
         return tasks.filter(t => (!t.projectId || t.projectId === 'inbox') && (isShowingCompleted || !t.isChecked));
    }

    return tasks.filter(t => t.projectId === activeProjectId && (isShowingCompleted || !t.isChecked));
  });

  // Apply Sorting to filteredTasks
  let sortedTasks = $derived.by(() => {
      // Shallow copy to sort
      const base = [...filteredTasks];
      
      // Special Today View Sort?
      if (activeProjectId === 'today' && sortBy === 'kanban') {
          return base.sort((a,b) => {
              const pA = projects.find(p => p.id === a.projectId)?.name || 'Inbox';
              const pB = projects.find(p => p.id === b.projectId)?.name || 'Inbox';
              return pA.localeCompare(pB);
          });
      }

      if (sortBy === 'date') {
          return base.sort((a,b) => {
             if (!a.dueDate) return 1;
             if (!b.dueDate) return -1;
             return new Date(a.dueDate).getTime() - new Date(b.dueDate).getTime();
          });
      }
      
      if (sortBy === 'priority') {
          return base.sort((a,b) => a.priority - b.priority); // Ascending (1=High, 4=Low) - Wait, P1 is 1?
      }

      if (sortBy === 'name') {
           return base.sort((a,b) => a.title.localeCompare(b.title));
      }

      // Default Kanban
      return base.sort((a,b) => (a.kanbanOrder - b.kanbanOrder) || (new Date(a.createdDate).getTime() - new Date(b.createdDate).getTime()));
  });

  // Derived active sections
  let activeSections = $derived.by(() => {
    if (searchQuery.trim()) {
        // Show all sections that belong to any project that has search results
        // or any section that itself matches? Actually if we search, we want
        // to see the sections for the found tasks.
        const foundTaskSectionIds = filteredTasks.map(t => t.sectionId).filter(id => !!id);
        return sections.filter(s => foundTaskSectionIds.includes(s.id));
    }
    return sections
       .filter(s => s.projectId === (activeProjectId || 'inbox'))
       .sort((a,b) => (a.sortOrder ?? 0) - (b.sortOrder ?? 0));
  });

  // Derived list of all unique tags sorted by usage count
  let allTags = $derived.by(() => {
      const tagMap = new Map<string, number>();
      tasks.forEach(t => {
          if (t.tags && t.tags.length > 0) {
              // Deduplicate tags within each task to avoid double counting
              const uniqueTags = [...new Set(t.tags)];
              uniqueTags.forEach(tag => {
                  tagMap.set(tag, (tagMap.get(tag) || 0) + 1);
              });
          }
      });
      return Array.from(tagMap.entries())
          .sort((a, b) => b[1] - a[1]) // Sort by count descending
          .map(([tag, count]) => ({ tag, count }));
  });

  // Grouping
  let groupedTasks = $derived.by(() => {
      if (groupBy === 'none' || groupBy === 'date') return [];
      
      const groups: { name: string, tasks: TodoItem[] }[] = [];
      const map = new Map<string, TodoItem[]>();
      
      if (groupBy === 'priority') {
           sortedTasks.forEach(t => {
               const p = t.priority;
               const name = p === 1 ? 'Priority 1' : p === 2 ? 'Priority 2' : p === 3 ? 'Priority 3' : 'Priority 4';
               if (!map.has(name)) map.set(name, []);
               map.get(name)!.push(t);
           });
           ['Priority 1', 'Priority 2', 'Priority 3', 'Priority 4'].forEach(name => {
               if (map.has(name)) groups.push({ name, tasks: map.get(name)! });
           });
      } else if (groupBy === 'project') {
           sortedTasks.forEach(t => {
               const pid = t.projectId || 'inbox';
               const name = pid === 'inbox' ? 'Inbox' : (projects.find(p => p.id === pid)?.name || 'Unknown');
               if (!map.has(name)) map.set(name, []);
               map.get(name)!.push(t);
           });
           map.forEach((ts, name) => groups.push({ name, tasks: ts }));
           groups.sort((a,b) => a.name.localeCompare(b.name));
      } else if (groupBy === 'section') {
           // First: tasks with a section - show ALL sections, even empty ones
           // For Inbox/Today/Upcoming, use all sections since they aggregate from multiple projects
           const sectionsToUse = ['inbox', 'today', 'upcoming'].includes(activeProjectId || '')
               ? sections
               : activeSections;
           
           sectionsToUse.forEach(sec => {
               const secTasks = sortedTasks.filter(t => t.sectionId === sec.id);
               // Always show sections, even if empty (for drag-and-drop)
               groups.push({ name: sec.name, tasks: secTasks, sectionId: sec.id });
           });

           // Then: tasks with no section - always show this group too
           const unsectioned = sortedTasks.filter(t => !t.sectionId);
           groups.push({ name: 'No Section', tasks: unsectioned, sectionId: null });
      }
      return groups;
  });

  let activeProjectName = $derived.by(() => {
       if (showKarmaView) return "✨ Karma & Activity";
       if (showActivityLog) return "📋 Activity Log";
       if (showHistoryLog) return "📜 History Log";
       if (showLabelsFilters) return "🏷️ Labels & Filters";
       if (searchQuery) return "Search Results";
       if (activeTagIds.length > 0) {
           return activeTagIds.length === 1 
               ? `#${activeTagIds[0]}` 
               : `#${activeTagIds.join(' & #')}`;
       }
       if (activeTagId) return `#${activeTagId}`;
       if (activeProjectId === 'today') return "Today";
       if (activeProjectId === 'upcoming') return "Upcoming";
       if (activeProjectId === 'inbox' || !activeProjectId) return "Inbox";
       return projects.find(p => p.id === activeProjectId)?.name ?? "Unknown";
  });

  let projectProgress = $derived.by(() => {
      // Only show progress for actual projects
      if (!activeProjectId || ['inbox','today','upcoming','calendar'].includes(activeProjectId)) return null;
      if (searchQuery || showKarmaView || showActivityLog || showHistoryLog || showLabelsFilters) return null;
      
      const pTasks = tasks.filter(t => t.projectId === activeProjectId);
      if (pTasks.length === 0) return 0;
      return (pTasks.filter(t => t.isChecked).length / pTasks.length) * 100;
  });

  // Side Effects
  $effect(() => {
      // Keep Search Index in sync
      SearchIndex.getInstance().updateIndex(tasks);
  });

  onMount(async () => {
    // Initialize Theme
    await CloudStorage.syncKey('theme');
    await CloudStorage.syncKey('showCompletedMap');

    const storedTheme = CloudStorage.getItem('theme') || 'system';
    if (storedTheme !== 'system') {
        document.documentElement.setAttribute('data-theme', storedTheme);
    }

    // Load default view, sort, and group settings
    const storedView = localStorage.getItem('defaultView');
    const storedSort = localStorage.getItem('defaultSort');
    const storedGroup = localStorage.getItem('defaultGroupBy');
    
    if (storedView) viewMode = storedView as 'list' | 'board' | 'calendar';
    if (storedSort) sortBy = storedSort as 'kanban' | 'date' | 'priority' | 'name';
    if (storedGroup) groupBy = storedGroup as 'none' | 'date' | 'priority' | 'project' | 'section';

    // Load compact mode and keyboard hints settings
    const storedCompact = localStorage.getItem('compactMode');
    const storedHints = localStorage.getItem('keyboardHintsEnabled');
    const storedAnimations = localStorage.getItem('animationsEnabled');
    const storedGameMode = localStorage.getItem('gameModeEnabled');

    // Default to true if not explicitly disabled
    if (storedCompact !== 'false') {
        document.documentElement.setAttribute('data-compact', 'true');
    }
    if (storedHints === 'false') {
        document.documentElement.setAttribute('data-no-hints', 'true');
    }
    if (storedAnimations === 'false') {
        document.documentElement.setAttribute('data-no-animations', 'true');
    }
    if (storedGameMode === 'true') {
        gameModeEnabled = true;
    }

    await loadData();
    window.addEventListener('resize', handleResize);
    window.addEventListener('keydown', handleGlobalKeydown);
    window.addEventListener('settingChanged', handleSettingChanged);
    window.addEventListener('gameModeChanged', handleGameModeChanged);
    window.addEventListener('autoExportSettingsChanged', handleAutoExportSettingsChanged);

    // Initialize AutoExportService for Tauri app
    AutoExportService.init();

    // Attach ShortcutManager (lazy, safe for JSDOM)
    shortcutManager.init();
    shortcutManager
        .on('q', () => { isQuickAddOpen = true; })
        .on('?', () => { isCheatsheetOpen = true; })
        .on('m', () => { isSidebarOpen = !isSidebarOpen; })
        .on('/', (e) => { e.preventDefault(); document.querySelector<HTMLInputElement>('.search-input')?.focus(); })
        .on('Tab', (e) => { handleTabFocus(); })
        .on(',', () => { isSettingsOpen = true; })
        // Undo: Cmd/Ctrl+Z and Cmd/Ctrl+Shift+Z (both work)
        .onModifier('z', () => { handleUndo(); }, false)
        .onModifier('z', () => { handleUndo(); }, true)
        // Redo: Cmd/Ctrl+Y and Cmd/Ctrl+Shift+Y (both work)
        .onModifier('y', () => { handleRedo(); }, false)
        .onModifier('y', () => { handleRedo(); }, true)
        .onGSequence('i', () => { activeProjectId = 'inbox'; setSpecialView(null); })
        .onGSequence('t', () => { activeProjectId = 'today'; setSpecialView(null); })
        .onGSequence('u', () => { activeProjectId = 'upcoming'; setSpecialView(null); })
        .onGSequence('k', () => setSpecialView('karma'))
        .onGSequence('a', () => setSpecialView('activity'))
        .onGSequence('h', () => setSpecialView('history'))
        .onGSequence('l', () => setSpecialView('labels'))
        .onVSequence('l', () => viewMode = 'list')
        .onVSequence('b', () => viewMode = 'board')
        .onVSequence('c', () => viewMode = 'calendar')
        .onCSequence('p', () => { isSidebarOpen = true; window.dispatchEvent(new CustomEvent('triggerAddProject')); })
        .onCSequence('g', () => { isSidebarOpen = true; window.dispatchEvent(new CustomEvent('triggerAddGroup')); })
        .on('h', () => toggleShowCompleted());

    const handleNavigateProject = (e: any) => setActiveProject({ detail: e.detail } as CustomEvent);
    const handleNavigateTag = (e: any) => selectTag(e.detail);
    window.addEventListener('navigateProject', handleNavigateProject);
    window.addEventListener('navigateTag', handleNavigateTag);

    // Initialize desktop notifications
    notificationQueueService.init();

    return () => {
        window.removeEventListener('resize', handleResize);
        window.removeEventListener('keydown', handleGlobalKeydown);
        window.removeEventListener('navigateProject', handleNavigateProject);
        window.removeEventListener('navigateTag', handleNavigateTag);
        window.removeEventListener('settingChanged', handleSettingChanged);
        window.removeEventListener('gameModeChanged', handleGameModeChanged);
        shortcutManager.destroy();
    };
  });

  // Check for due tasks every time tasks are updated (must be at top level, not inside onMount)
  $effect(() => {
    if (tasks.length > 0) {
      notificationQueueService.syncTasks(tasks, projects);
    }
  });

  function handleGameModeChanged(e: any) {
      const { enabled } = e.detail;
      gameModeEnabled = enabled;
      // Force refresh of karma view when game mode is enabled
      if (enabled && showKarmaView) {
          // Small delay to ensure state is updated
          setTimeout(() => {
              window.dispatchEvent(new CustomEvent('refreshKarma'));
          }, 100);
      }
  }

  async function handleAutoExportSettingsChanged() {
      // Reload settings and restart auto-export service
      await AutoExportService.init();
  }
  
  function handleSettingChanged(e: any) {
      const { key, value } = e.detail;
      if (key === 'defaultView') {
          viewMode = value;
      } else if (key === 'defaultSort') {
          sortBy = value;
      } else if (key === 'defaultGroupBy') {
          groupBy = value;
      } else if (key === 'compactMode') {
          if (value === 'true') {
              document.documentElement.setAttribute('data-compact', 'true');
          } else {
              document.documentElement.removeAttribute('data-compact');
          }
      } else if (key === 'keyboardHintsEnabled') {
          if (value === 'false') {
              document.documentElement.setAttribute('data-no-hints', 'true');
          } else {
              document.documentElement.removeAttribute('data-no-hints');
          }
      } else if (key === 'animationsEnabled') {
          if (value === 'false') {
              document.documentElement.setAttribute('data-no-animations', 'true');
          } else {
              document.documentElement.removeAttribute('data-no-animations');
          }
      } else if (key === 'gameModeEnabled') {
          gameModeEnabled = value === 'true';
      } else if (key === 'notificationMode') {
          notificationQueueService.setMode(value);
      }
  }
  
  function handleResize() {
      if (window.innerWidth <= 768) {
          isSidebarOpen = false; // Auto-close sidebar on small screens
      }
  }
  
  function handleGlobalKeydown(e: KeyboardEvent) {
      // Cmd/Ctrl+R to reload window (Tauri desktop app)
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'r') {
          e.preventDefault();
          window.location.reload();
          return;
      }
      
      // Cmd+Q to quit app (macOS convention, Tauri desktop app)
      if (e.metaKey && e.key.toLowerCase() === 'q') {
          e.preventDefault();
          // Use Tauri's window API to close the app if available
          const isTauri = typeof window !== 'undefined' && !!((window as any).__TAURI__ || (window as any).__TAURI_INTERNALS__);
          if (isTauri) {
              import('@tauri-apps/api/window').then(({ getCurrentWindow }) => {
                  getCurrentWindow().close();
              }).catch(err => {
                  console.error("Failed to close Tauri window", err);
                  window.close();
              });
          } else {
              // Fallback for web browser
              window.close();
          }
          return;
      }
      
      if ((e.metaKey || e.ctrlKey) && e.key === 'p') {
          e.preventDefault();
      }
      // Escape closes modals
      if (e.key === 'Escape') {
          if (isQuickAddOpen) isQuickAddOpen = false;
          if (isSettingsOpen) isSettingsOpen = false;
          if (isCheatsheetOpen) isCheatsheetOpen = false;
      }
      // q, g+X etc. are handled by ShortcutManager
  }

  async function loadData() {
    console.log('[App] Loading data from localStorage...');

    // Initialize Tauri Notification IPC Listener if in Tauri env
    const isTauri = typeof window !== 'undefined' && !!((window as any).__TAURI__ || (window as any).__TAURI_INTERNALS__);
    if (isTauri) {
        import('@tauri-apps/api/event').then(({ listen }) => {
            listen('notification://action', (event) => {
                const payload = event.payload as { action: string, taskId: string };
                if (payload && payload.action === 'complete' && payload.taskId) {
                    console.log(`[App] Notification requested completion for task ID: ${payload.taskId}`);
                    // Find the task and trigger completion
                    const targetTask = tasks.find(t => t.id === payload.taskId);
                    if (targetTask && !targetTask.isChecked) {
                        const evt = new CustomEvent('toggle', { detail: targetTask });
                        handleToggleTask(evt);
                    }
                }
            }).catch(console.error);
        }).catch(err => {
            console.error("[App] Failed to bind to notification events", err);
        });
    }

    // Load from localStorage
    try {
      tasks = await activeAdapter.getTasks() as TodoItem[];
      projects = await activeAdapter.getProjects() as Project[];
      projectGroups = await activeAdapter.getProjectGroups() as ProjectGroup[];
      sections = await activeAdapter.getSections() as Section[];

      const storedCompleted = CloudStorage.getItem('showCompletedMap');
      if (storedCompleted) {
        showCompletedMap = DataService.safeParseJSON<Record<string, boolean>>(storedCompleted, {});
      }

      // Ensure a default group exists
      if (projectGroups.length === 0) {
          const defaultGroup: ProjectGroup = {
              id: '__default__',
              name: 'Default',
              isCollapsed: false,
              sortOrder: 0,
              updatedAt: new Date(),
              hlc_timestamp: hlc.now()
          };
          projectGroups = [defaultGroup];
          activeAdapter.saveProjectGroup(defaultGroup);
      }

      console.log(`[App] Data loaded instantly: ${tasks.length} tasks, ${projects.length} projects`);
    } catch (e) {
      console.error("[App] Failed to load data", e);
      // Initialize with empty arrays on error
      tasks = [];
      projects = [];
      projectGroups = [];
      sections = [];
    }
  }

  async function addTask(event: CustomEvent<ParsedInput>) {
    const parsed = event.detail;
    let targetProjectId = activeProjectId;

    if (parsed.projectId) {
         const found = projects.find(p => p.name.toLowerCase() === parsed.projectId?.toLowerCase());
         if (found) targetProjectId = found.id;
    }

    const startProject = (targetProjectId === 'inbox' || targetProjectId === null || targetProjectId === 'today' || targetProjectId === 'upcoming') ? undefined : targetProjectId;

    // Auto-assign due date for Today/Upcoming views if not explicitly set
    let dueDate = parsed.dueDate;
    if (!dueDate && (activeProjectId === 'today' || activeProjectId === 'upcoming')) {
        const today = new Date();
        today.setHours(23, 59, 59, 999);
        dueDate = today;
    }

    const newTask: TodoItem = {
      id: crypto.randomUUID(),
      title: parsed.title,
      isChecked: false,
      priority: parsed.priority ?? 4,
      isRecurring: !!parsed.recurrence,
      recurrenceRule: parsed.recurrence,
      dueDate,
      kanbanOrder: 0,
      createdDate: new Date(),
      projectId: startProject,
      tags: parsed.tags,
      attachments: [],
      updatedAt: new Date(),
      hlc_timestamp: hlc.now()
    };

    // Record history for undo
    historyManager.record('create', newTask.id, null, { ...newTask });

    tasks = [...tasks, newTask];
    await activeAdapter.saveTask(newTask);
  }

  async function handleCreateSubtask(event: CustomEvent<{ parentId: string, title: string }>) {
      const { parentId, title } = event.detail;
      const newTask: TodoItem = {
          id: crypto.randomUUID(),
          title,
          isChecked: false,
          priority: 4,
          isRecurring: false,
          kanbanOrder: 0,
          createdDate: new Date(),
          projectId: activeProjectId === 'inbox' || !activeProjectId ? undefined : activeProjectId,
          parentId, // Link to parent
          attachments: [],
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      tasks = [...tasks, newTask];
      await activeAdapter.saveTask(newTask);
  }



  async function handleMoveProjectToGroup(event: CustomEvent<{ projectId: string, parentId?: string }>) {
      const { projectId, parentId } = event.detail;
      const projIndex = projects.findIndex(p => p.id === projectId);
      if (projIndex === -1) return;

      const oldParentId = projects[projIndex].parentId;
      const updatedProject = {
          ...projects[projIndex],
          parentId,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      projects[projIndex] = updatedProject;
      await activeAdapter.saveProject(updatedProject);

      // Record history for undo
      historyManager.record('moveProject', undefined, { parentId: oldParentId }, { parentId }, projectId, undefined, {
          sourceGroupId: oldParentId,
          targetGroupId: parentId
      });

      // Log action for history
      try {
          const oldGroupName = oldParentId ? projectGroups.find(g => g.id === oldParentId)?.name : 'None';
          const newGroupName = parentId ? projectGroups.find(g => g.id === parentId)?.name : 'None';
          await activeAdapter.logAction({
              projectId: projectId,
              projectName: updatedProject.name,
              actionType: 'moved',
              oldValue: oldGroupName,
              newValue: newGroupName,
          });
      } catch(e) { console.warn('logAction failed', e); }
  }

  async function handleReorderProject(event: CustomEvent<{ projectId: string, beforeProjectId: string }>) {
      const { projectId, beforeProjectId } = event.detail;
      const fromIndex = projects.findIndex(p => p.id === projectId);
      const toIndex = projects.findIndex(p => p.id === beforeProjectId);

      if (fromIndex === -1 || toIndex === -1 || fromIndex === toIndex) return;

      // Save previous state for undo
      const previousProjects = projects.map(p => ({ ...p }));

      // Remove from old position
      const [project] = projects.splice(fromIndex, 1);
      // Insert at new position
      projects.splice(toIndex, 0, project);

      // Update all projects with new order
      const updatedProjects = projects.map((p, index) => ({
          ...p,
          kanbanOrder: index,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      }));
      projects = updatedProjects;

      // Save all projects (batch operation)
      await Promise.all(updatedProjects.map(p => activeAdapter.saveProject(p)));

      // Record history for undo
      historyManager.record('reorderProject', undefined, { projects: previousProjects }, { projects: updatedProjects }, projectId);
  }

  async function handleReorderProjectGroup(event: CustomEvent<{ groupId: string, beforeGroupId: string }>) {
      const { groupId, beforeGroupId } = event.detail;
      const fromIndex = projectGroups.findIndex(g => g.id === groupId);
      const toIndex = projectGroups.findIndex(g => g.id === beforeGroupId);

      if (fromIndex === -1 || toIndex === -1 || fromIndex === toIndex) return;

      // Save previous state for undo
      const previousGroups = projectGroups.map(g => ({ ...g }));

      // Remove from old position
      const [group] = projectGroups.splice(fromIndex, 1);
      // Insert at new position
      projectGroups.splice(toIndex, 0, group);

      // Update sortOrder for all groups
      const updatedGroups = projectGroups.map((g, index) => ({
          ...g,
          sortOrder: index,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      }));
      projectGroups = updatedGroups;

      // Save all groups
      await Promise.all(updatedGroups.map(g => activeAdapter.saveProjectGroup(g)));

      // Record history for undo
      historyManager.record('reorderProjectGroup', undefined, { groups: previousGroups }, { groups: updatedGroups }, undefined, undefined, { action: 'reorderProjectGroup' });
  }

  async function handleCreateProject(event: CustomEvent<{ name: string }>) {
      const { name } = event.detail;
      if (!name) return;
      const defaultGroup = projectGroups.find(g => g.name === 'Default' || g.id === '__default__');
      const newProject: Project = {
          id: crypto.randomUUID(),
          name,
          color: '#808080',
          viewStyle: 'list',
          isFavorite: false,
          parentId: defaultGroup?.id,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      projects = [...projects, newProject];
      await activeAdapter.saveProject(newProject);

      // Record history for undo
      historyManager.record('createProject', undefined, null, newProject, newProject.id);

      // Log action for history
      try {
          await activeAdapter.logAction({
              projectId: newProject.id,
              projectName: name,
              actionType: 'created',
          });
      } catch(e) { console.warn('logAction failed', e); }
  }

  async function handleCreateProjectGroup(event: CustomEvent<{ name: string, id?: string }>) {
      const { name, id } = event.detail;
      if (!name) return;

      // Prevent duplicates by name or ID
      if (projectGroups.some(g => g.name === name || (id && g.id === id))) {
          console.warn(`Project group with name "${name}" or ID "${id}" already exists.`);
          return;
      }

      const newGroup: ProjectGroup = {
          id: id || crypto.randomUUID(),
          name,
          isCollapsed: false,
          sortOrder: projectGroups.length,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      projectGroups = [...projectGroups, newGroup];
      await activeAdapter.saveProjectGroup(newGroup);

      // Record history for undo
      historyManager.record('createProjectGroup', undefined, null, newGroup, undefined, undefined, { action: 'createProjectGroup' });

      // Log action for history
      try {
          await activeAdapter.logAction({
              groupId: newGroup.id,
              groupName: name,
              actionType: 'created',
          });
      } catch(e) { console.warn('logAction failed', e); }
  }

  async function handleDeleteProject(event: CustomEvent<{ id: string, name: string }>) {
      const { id, name } = event.detail;
      const projectToDelete = projects.find(p => p.id === id);
      
      showConfirm(
          'Delete Project',
          `Delete project "${name}" and all its tasks?`,
          async () => {
              // Delete all tasks belonging to this project
              const toDelete = tasks.filter(t => t.projectId === id);
              await Promise.all(toDelete.map(t => activeAdapter.deleteTask(t.id)));
              tasks = tasks.filter(t => t.projectId !== id);
              await activeAdapter.deleteProject(id);
              projects = projects.filter(p => p.id !== id);
              // Return to inbox if deleted the active project
              if (activeProjectId === id) activeProjectId = 'inbox';
              confirmData = null;

              // Record history for undo
              if (projectToDelete) {
                  historyManager.record('deleteProject', undefined, projectToDelete, null, id);
              }

              // Log action for history
              try {
                  await activeAdapter.logAction({
                      projectId: id,
                      projectName: name,
                      actionType: 'deleted',
                  });
              } catch(e) { console.warn('logAction failed', e); }
          }
      );
  }

  async function handleDeleteProjectGroup(event: CustomEvent<{ id: string, name: string }>) {
      const { id, name } = event.detail;
      if (id === '__default__') return;

      showConfirm(
          'Delete Group',
          `Delete group "${name}"? Its projects will be moved to the default group.`,
          async () => {
              // Find or create a default group to adopt orphaned projects
              let defaultGroup = projectGroups.find(g => g.id !== id && g.name === 'Default');
              if (!defaultGroup) {
                  // Use first remaining group, or create a new one
                  defaultGroup = projectGroups.find(g => g.id !== id);
              }
              if (!defaultGroup) {
                  // Create a Default group when deleting the last named group
                  defaultGroup = {
                      id: '__default__',
                      name: 'Default',
                      isCollapsed: false,
                      sortOrder: 0,
                      updatedAt: new Date(),
                      hlc_timestamp: hlc.now()
                  };
                  projectGroups = [...projectGroups, defaultGroup];
                  await activeAdapter.saveProjectGroup(defaultGroup);
              }
              // Move all projects in the deleted group to the default group
              const moved = projects
                  .filter(p => p.parentId === id)
                  .map(p => ({ ...p, parentId: defaultGroup!.id, updatedAt: new Date(), hlc_timestamp: hlc.now() }));
              if (moved.length > 0) {
                  projects = projects.map(p => moved.find(m => m.id === p.id) ?? p);
                  await Promise.all(moved.map(p => activeAdapter.saveProject(p)));
              }
              // Delete the group
              await activeAdapter.deleteProjectGroup(id);
              projectGroups = projectGroups.filter(g => g.id !== id);
              confirmData = null;
              
              // Log action for history
              try {
                  await activeAdapter.logAction({
                      groupId: id,
                      groupName: name,
                      actionType: 'deleted',
                  });
              } catch(e) { console.warn('logAction failed', e); }
          }
      );
  }

  async function handleRenameProject(event: CustomEvent<{ id: string, name: string }>) {
      const { id, name } = event.detail;
      const projIndex = projects.findIndex(p => p.id === id);
      if (projIndex === -1) return;

      const oldName = projects[projIndex].name;
      const updatedProject = {
          ...projects[projIndex],
          name,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      projects[projIndex] = updatedProject;
      await activeAdapter.saveProject(updatedProject);
      
      // Log action for history
      try {
          await activeAdapter.logAction({
              projectId: id,
              projectName: name,
              actionType: 'renamed',
              oldValue: oldName,
              newValue: name,
          });
      } catch(e) { console.warn('logAction failed', e); }
  }

  async function handleRenameProjectGroup(event: CustomEvent<{ id: string, name: string }>) {
      const { id, name } = event.detail;
      const groupIndex = projectGroups.findIndex(g => g.id === id);
      if (groupIndex === -1) return;

      const oldName = projectGroups[groupIndex].name;
      const updatedGroup = {
          ...projectGroups[groupIndex],
          name,
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      projectGroups[groupIndex] = updatedGroup;
      await activeAdapter.saveProjectGroup(updatedGroup);
      
      // Log action for history
      try {
          await activeAdapter.logAction({
              groupId: id,
              groupName: name,
              actionType: 'renamed',
              oldValue: oldName,
              newValue: name,
          });
      } catch(e) { console.warn('logAction failed', e); }
  }


  async function handleDeleteSection(event: CustomEvent<{ id: string }>) {
       const { id } = event.detail;
       showConfirm(
           'Remove Section',
           "Are you sure you want to remove this section? Tasks will be moved to 'No Section'.",
           async () => {
               // 1. Migrate tasks
               const affectedTasks = tasks.filter(t => t.sectionId === id);
               const updates = affectedTasks.map(t => ({
                   ...t,
                   sectionId: undefined,
                   updatedAt: new Date(),
                   hlc_timestamp: hlc.now()
               }));

               tasks = tasks.map(t => {
                   const up = updates.find(u => u.id === t.id);
                   return up ? up : t;
               });

               await Promise.all(updates.map(u => activeAdapter.saveTask(u)));
               
               // 2. Delete section
               await activeAdapter.deleteSection(id);
               sections = sections.filter(s => s.id !== id);
               confirmData = null;
           }
       );
  }

  async function handleAddSection(event?: CustomEvent<{ name: string } | Section>) {
       if (!activeProjectId || ['today','upcoming', 'calendar'].includes(activeProjectId)) {
           alert("Cannot add sections to this view.");
           return;
       }

       let name = '';
       let projectId = activeProjectId;
       let sortOrder = sections.length;

       if (event && event.detail) {
           const detail = event.detail;
           // Check if it's a Section object (from GroupedListView)
           if ('id' in detail && 'projectId' in detail) {
               const section = detail as Section;
               name = section.name;
               projectId = section.projectId || activeProjectId;
               sortOrder = section.sortOrder;
           } else if ('name' in detail) {
               name = detail.name;
           }
       }

       if (!name) return;
       // For inbox, use 'inbox' as the projectId
       const targetProjectId = projectId === 'inbox' ? 'inbox' : projectId;
       const newSection: Section = {
           id: crypto.randomUUID(),
           projectId: targetProjectId,
           name,
           sortOrder,
           updatedAt: new Date(),
           hlc_timestamp: hlc.now()
       };
       sections = [...sections, newSection];
       await activeAdapter.saveSection(newSection);
  }

  async function handleAddTaskFromKanban(event: CustomEvent<{ sectionId: string, title: string }>) {
      const { sectionId, title } = event.detail;
      if (!title) return;

      // Auto-assign due date for Today/Upcoming views
      let dueDate: Date | undefined = undefined;
      if (activeProjectId === 'today' || activeProjectId === 'upcoming') {
          const today = new Date();
          today.setHours(23, 59, 59, 999);
          dueDate = today;
      }

      const newTask: TodoItem = {
          id: crypto.randomUUID(),
          title,
          isChecked: false,
          priority: 4,
          isRecurring: false,
          kanbanOrder: 0,
          createdDate: new Date(),
          projectId: activeProjectId === 'inbox' || !activeProjectId ? undefined : activeProjectId,
          sectionId: sectionId === 'undefined' ? undefined : sectionId,
          dueDate,
          attachments: [],
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      tasks = [...tasks, newTask];
      await activeAdapter.saveTask(newTask);
  }

  async function handleMoveTask(event: CustomEvent<{ taskId: string, sectionId?: string }>) {
      const { taskId, sectionId } = event.detail;
      const taskIndex = tasks.findIndex(t => t.id === taskId);
      if (taskIndex === -1) return;

      const updatedTask = { ...tasks[taskIndex], sectionId, updatedAt: new Date() };
      tasks[taskIndex] = updatedTask;
      await activeAdapter.saveTask(updatedTask);
      
      // Update children to same section
      const children = tasks.filter(t => t.parentId === taskId);
      for (const child of children) {
          const idx = tasks.findIndex(t => t.id === child.id);
          if (idx !== -1) {
              tasks[idx] = { ...tasks[idx], sectionId, updatedAt: new Date() };
              await activeAdapter.saveTask(tasks[idx]);
          }
      }
  }

  async function handleMoveTaskToProject(event: CustomEvent<{ taskId: string, projectId: string }>) {
      const { taskId, projectId } = event.detail;
      const taskIndex = tasks.findIndex(t => t.id === taskId);
      if (taskIndex === -1) return;

      const oldProjectId = tasks[taskIndex].projectId;
      const oldSectionId = tasks[taskIndex].sectionId;
      const finalProjectId = projectId === 'inbox' ? undefined : projectId;

      const updatedTask = {
          ...tasks[taskIndex],
          projectId: finalProjectId,
          sectionId: undefined, // Clear section when moving projects
          updatedAt: new Date(),
          hlc_timestamp: hlc.now()
      };
      tasks[taskIndex] = updatedTask;
      await activeAdapter.saveTask(updatedTask);

      // Record history for undo
      historyManager.record('moveTask', taskId, { projectId: oldProjectId, sectionId: oldSectionId }, { projectId: finalProjectId, sectionId: undefined }, undefined, undefined, {
          sourceProjectId: oldProjectId,
          targetProjectId: finalProjectId
      });

      // Move children too
      const children = tasks.filter(t => t.parentId === taskId);
      for (const child of children) {
          const idx = tasks.findIndex(t => t.id === child.id);
          if (idx !== -1) {
              tasks[idx] = {
                  ...tasks[idx],
                  projectId: finalProjectId,
                  sectionId: undefined,
                  updatedAt: new Date()
              };
              await activeAdapter.saveTask(tasks[idx]);
          }
      }
  }

   async function handleReorderTask(event: CustomEvent<{ taskId: string, targetId: string, position: 'before' | 'after' }>) {
       const { taskId, targetId, position } = event.detail;
       const draggedIndex = tasks.findIndex(t => t.id === taskId);
       const targetIndex = tasks.findIndex(t => t.id === targetId);
       
       if (draggedIndex === -1 || targetIndex === -1) return;
       
       const dragged = tasks[draggedIndex];
       const target = tasks[targetIndex];

       // 1. Determine local context (tasks in same list AFTER move)
       const siblings = tasks.filter(t => 
            t.projectId === target.projectId && 
            t.sectionId === target.sectionId &&
            t.id !== dragged.id 
       ).sort((a, b) => a.kanbanOrder - b.kanbanOrder);
       
       const targetSiblingIndex = siblings.findIndex(t => t.id === target.id);
       if (targetSiblingIndex === -1) return; 
       
       let newOrder = 0;
       if (position === 'before') {
           const prev = siblings[targetSiblingIndex - 1];
           newOrder = prev ? (prev.kanbanOrder + target.kanbanOrder) / 2 : target.kanbanOrder - 100;
       } else {
           const next = siblings[targetSiblingIndex + 1];
           newOrder = next ? (target.kanbanOrder + next.kanbanOrder) / 2 : target.kanbanOrder + 100;
       }
       
       // Detect changes for child inheritance
       const projectChanged = dragged.projectId !== target.projectId;
       const sectionChanged = dragged.sectionId !== target.sectionId;
       const priorityChanged = dragged.priority !== target.priority;
       
       // Update dragged task
       const updated = { 
           ...dragged, 
           kanbanOrder: newOrder, 
           sectionId: target.sectionId,
           projectId: target.projectId,
           priority: target.priority, // Adopt priority if grouped by priority
           updatedAt: new Date(),
           hlc_timestamp: hlc.now()
       };
       
       tasks[draggedIndex] = updated;
       await activeAdapter.saveTask(updated);

       // Inherit changes to children
       if (projectChanged || sectionChanged || priorityChanged) {
           const children = tasks.filter(t => t.parentId === taskId);
           for (const child of children) {
               const idx = tasks.findIndex(t => t.id === child.id);
               if (idx !== -1) {
                   tasks[idx] = { 
                       ...tasks[idx], 
                       projectId: target.projectId, 
                       sectionId: target.sectionId, 
                       priority: target.priority,
                       updatedAt: new Date(),
                       hlc_timestamp: hlc.now()
                   };
                   await activeAdapter.saveTask(tasks[idx]);
               }
           }
       }
   }

  async function handleReorderTasksVector(event: CustomEvent<{ sectionId?: string, items: TodoItem[] }>) {
      const { sectionId, items } = event.detail;
      
      const updates = items.map((item, index) => {
          return {
              ...item,
              sectionId, // Assign to target section
              kanbanOrder: index, // Use exact array index
              updatedAt: new Date(),
              hlc_timestamp: hlc.now()
          };
      });

      tasks = tasks.map(t => {
          const updated = updates.find(u => u.id === t.id);
          return updated ? updated : t;
      });

      await Promise.all(updates.map(u => activeAdapter.saveTask(u)));
  }
  
  async function handleNestedReorder(event: CustomEvent<{ parentId: string, items: TodoItem[] }>) {
      const { parentId, items } = event.detail;
      
      // Update each item in the reordered list
      const updates = items.map((item, index) => {
          return {
              ...item,
              parentId, // Assign to new parent (or keep same parent if just reordering)
              kanbanOrder: index, // Use exact array index for strict vertical explicit ordering
              updatedAt: new Date()
          };
      });

      // Merge updates into the main tasks array
      tasks = tasks.map(t => {
          const updated = updates.find(u => u.id === t.id);
          return updated ? updated : t;
      });

      // Persist to DB
      await Promise.all(updates.map(u => activeAdapter.saveTask(u)));
  }

  async function updateTask(event: CustomEvent<TodoItem>) {
      const updated = event.detail;
      const index = tasks.findIndex(t => t.id === updated.id);
      if (index !== -1) {
          tasks[index] = { ...updated, updatedAt: new Date(), hlc_timestamp: hlc.now() };
          await activeAdapter.saveTask(tasks[index]);
      }
  }

  function handleEditTask(event: CustomEvent<TodoItem>) {
      editingTask = event.detail;
  }

  async function saveTaskDetails(event: CustomEvent<TodoItem>) {
      const updated = event.detail;
      await updateTask({ detail: updated } as CustomEvent);
      editingTask = null;
  }

  async function toggleTask(event: CustomEvent<TodoItem>) {
      const task = event.detail;
      const newCheckState = !task.isChecked;
      const now = new Date();

      // Record history for undo
      historyManager.record('toggle', task.id, { isChecked: task.isChecked }, { isChecked: newCheckState });

      // Update the parent task
      const updated = { ...task, isChecked: newCheckState, updatedAt: now, hlc_timestamp: hlc.now() };

      // Update local state first for immediate UI response
      const idx = tasks.findIndex(t => t.id === task.id);
      if (idx !== -1) tasks[idx] = updated;

      await activeAdapter.saveTask(updated);

      // Clear notification tracking for this task so it can be notified again if re-unchecked
      notificationService.removeTaskFromTracking(task.id);

      // If this is a parent task (has subtasks), automatically check/uncheck all subtasks
      const subtasks = tasks.filter(t => t.parentId === task.id);
      if (subtasks.length > 0) {
          const updatedSubtasks = subtasks.map(sub => ({
              ...sub,
              isChecked: newCheckState,
              updatedAt: now,
              hlc_timestamp: hlc.now()
          }));

          // Update local state
          updatedSubtasks.forEach(sub => {
              const subIdx = tasks.findIndex(t => t.id === sub.id);
              if (subIdx !== -1) tasks[subIdx] = sub;
          });

          // Save all subtasks
          await Promise.all(updatedSubtasks.map(sub => activeAdapter.saveTask(sub)));
      }

      // Handle recurring task: create next occurrence when completing
      if (newCheckState && task.isRecurring && task.recurrenceRule && !task.originalTaskId) {
          const nextOccurrence = RecurrenceService.createNextOccurrence(task, new Date());
          if (nextOccurrence) {
              // Add the next occurrence to tasks
              tasks.push(nextOccurrence);
              await activeAdapter.saveTask(nextOccurrence);
              
              // Log the creation of the recurring instance
              await activeAdapter.logAction({
                  taskId: nextOccurrence.id,
                  taskName: nextOccurrence.title,
                  actionType: 'created',
                  projectId: nextOccurrence.projectId,
                  metadata: { isRecurringInstance: true, originalTaskId: task.id }
              });
          }
      }

      if (updated.isChecked) {
           SoundService.playSound('complete');
           
           // Check for first task of the day
           const today = new Date().toISOString().split('T')[0];
           const isFirstTaskToday = lastTaskDate !== today;
           
           // Log for Karma / Activity tracking — only pass the fields the adapter expects
           try {
               await activeAdapter.logAction({
                   taskId: task.id,
                   taskName: task.title,
                   actionType: 'completed',
                   projectId: task.projectId,
               });
               
               // Show karma notifications (only if game mode is enabled)
               if (gameModeEnabled) {
                   // First task notification
                   if (isFirstTaskToday) {
                       karmaNotificationService.showFirstTaskOfDay();
                       lastTaskDate = today;
                   }
                   
                   // Check for level up and streak completion after a delay
                   setTimeout(async () => {
                       try {
                           const logs = await activeAdapter.getActionLogs();
                           const completedLogs = logs.filter(l => l.actionType === 'completed');
                           const karmaPoints = completedLogs.length * 10;
                           
                           // Calculate current level
                           const LEVEL_BASE = 100;
                           const LEVEL_MULTIPLIER = 50;
                           let currentLevel = 1;
                           let expNeededForNext = LEVEL_BASE;
                           while (karmaPoints >= expNeededForNext) {
                               currentLevel++;
                               expNeededForNext = LEVEL_BASE * currentLevel + (LEVEL_MULTIPLIER * currentLevel * (currentLevel - 1)) / 2;
                           }
                           
                           // Level up notification
                           if (currentLevel > previousKarmaLevel) {
                               karmaNotificationService.showLevelUp(currentLevel);
                               previousKarmaLevel = currentLevel;
                           }
                           
                           // Streak completion notification (5 tasks today = streak day complete)
                           const todayStr = new Date().toISOString().split('T')[0];
                           const todayCount = completedLogs.filter(l => {
                               const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                               return logDate === todayStr;
                           }).length;
                           
                           if (todayCount === 5) {
                               // Calculate current streak
                               let streak = 0;
                               for (let i = 0; i < 30; i++) {
                                   const d = new Date();
                                   d.setDate(d.getDate() - i);
                                   const dateStr = d.toISOString().split('T')[0];
                                   const dayCount = completedLogs.filter(l => {
                                       const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                                       return logDate === dateStr;
                                   }).length;
                                   if (dayCount >= 5) {
                                       streak++;
                                   } else if (i > 0) {
                                       break;
                                   }
                               }
                               if (streak > 0) {
                                   karmaNotificationService.showStreakComplete(streak);
                               }
                           }
                       } catch (e) {
                           console.warn('Failed to check karma notifications:', e);
                       }
                   }, 100);
               }
            } catch(e) { console.warn('logAction failed', e); }
            window.dispatchEvent(new Event('taskToggled'));
       } else {
            // Remove karma when unchecking a task - delete the completed action log
            try {
                const logs = await activeAdapter.getActionLogs();
                const completedLog = logs.find(l => l.taskId === task.id && l.actionType === 'completed');
                if (completedLog) {
                    await activeAdapter.deleteActionLog(completedLog.id);
                }
                
                await activeAdapter.logAction({
                    taskId: task.id,
                    taskName: task.title,
                    actionType: 'uncompleted',
                    projectId: task.projectId,
                });
            } catch(e) { console.warn('logAction failed', e); }
            window.dispatchEvent(new Event('taskToggled'));
       }
   }

  /**
   * Undo the last action
   */
  async function handleUndo() {
      const entry = historyManager.undo();
      if (!entry) {
          showNotification('Nothing to undo', 'info');
          return;
      }

      // Log the undo action for history
      try {
          await activeAdapter.logAction({
              taskId: entry.taskId,
              actionType: 'undo',
              metadata: { action: entry.action },
          });
      } catch(e) { console.warn('logAction failed', e); }

      // Handle toggle actions
      if (entry.action === 'toggle') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1 && entry.previousState !== null) {
              const task = tasks[taskIdx];
              const reverted = {
                  ...task,
                  ...entry.previousState,
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              tasks[taskIdx] = reverted;
              await activeAdapter.saveTask(reverted);
              window.dispatchEvent(new Event('taskToggled'));
          }
          showNotification('Undo: Task ' + (entry.previousState?.isChecked ? 'unchecked' : 'checked'), 'info');
      }

      // Handle create task actions
      if (entry.action === 'create') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1) {
              tasks = tasks.filter(t => t.id !== entry.taskId);
              await activeAdapter.deleteTask(entry.taskId);
              showNotification('Undo: Task deleted', 'info');
          }
      }

      // Handle delete task actions
      if (entry.action === 'delete') {
          if (entry.previousState !== null) {
              const restoredTask = { ...entry.previousState } as TodoItem;
              tasks = [...tasks, restoredTask];
              await activeAdapter.saveTask(restoredTask);
              showNotification('Undo: Task restored', 'success');
          }
      }

      // Handle bulk complete actions
      if (entry.action === 'bulkComplete') {
          const taskIds = entry.taskIds || [];
          for (const taskId of taskIds) {
              const taskIdx = tasks.findIndex(t => t.id === taskId);
              if (taskIdx !== -1 && entry.previousState?.tasks?.[taskId]) {
                  const task = tasks[taskIdx];
                  const reverted = {
                      ...task,
                      isChecked: entry.previousState.tasks[taskId].isChecked,
                      updatedAt: new Date(),
                      hlc_timestamp: hlc.now()
                  };
                  tasks[taskIdx] = reverted;
                  await activeAdapter.saveTask(reverted);
              }
          }
          showNotification('Undo: Tasks unchecked', 'info');
      }

      // Handle bulk delete actions
      if (entry.action === 'bulkDelete') {
          const deletedTasks = entry.previousState?.tasks || [];
          for (const task of deletedTasks) {
              tasks = [...tasks, task as TodoItem];
              await activeAdapter.saveTask(task as TodoItem);
          }
          showNotification('Undo: Tasks restored', 'success');
      }

      // Handle bulk move actions
      if (entry.action === 'bulkMove') {
          const taskIds = entry.taskIds || [];
          const sourceProjectId = entry.metadata?.sourceProjectId;
          for (const taskId of taskIds) {
              const taskIdx = tasks.findIndex(t => t.id === taskId);
              if (taskIdx !== -1) {
                  const task = tasks[taskIdx];
                  const reverted = {
                      ...task,
                      projectId: sourceProjectId === 'inbox' ? undefined : sourceProjectId,
                      updatedAt: new Date(),
                      hlc_timestamp: hlc.now()
                  };
                  tasks[taskIdx] = reverted;
                  await activeAdapter.saveTask(reverted);
              }
          }
          showNotification('Undo: Tasks moved back', 'info');
      }

      // Handle move task actions
      if (entry.action === 'moveTask') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1) {
              const task = tasks[taskIdx];
              const sourceProjectId = entry.metadata?.sourceProjectId;
              const previousState = entry.previousState as { projectId?: string; sectionId?: string } || {};
              const reverted = {
                  ...task,
                  projectId: sourceProjectId === 'inbox' ? undefined : sourceProjectId,
                  sectionId: previousState.sectionId, // Restore original section
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              // Create new array to trigger reactivity in Svelte 5
              tasks = tasks.map((t, i) => i === taskIdx ? reverted : t);
              await activeAdapter.saveTask(reverted);
              showNotification('Undo: Task moved back', 'info');
          } else {
              showNotification('Task not found for undo', 'info');
          }
      }

      // Handle create project actions
      if (entry.action === 'createProject') {
          const projectIdx = projects.findIndex(p => p.id === entry.projectId);
          if (projectIdx !== -1) {
              projects = projects.filter(p => p.id !== entry.projectId);
              await activeAdapter.deleteProject(entry.projectId);
              showNotification('Undo: Project deleted', 'info');
          }
      }

      // Handle delete project actions
      if (entry.action === 'deleteProject') {
          if (entry.previousState !== null) {
              const restoredProject = { ...entry.previousState } as Project;
              projects = [...projects, restoredProject];
              await activeAdapter.saveProject(restoredProject);
              showNotification('Undo: Project restored', 'success');
          }
      }

      // Handle move project actions (between groups)
      if (entry.action === 'moveProject') {
          const projectIdx = projects.findIndex(p => p.id === entry.projectId);
          if (projectIdx !== -1) {
              const project = projects[projectIdx];
              const reverted = {
                  ...project,
                  parentId: entry.metadata?.sourceGroupId,
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              projects[projectIdx] = reverted;
              await activeAdapter.saveProject(reverted);
          }
          showNotification('Undo: Project moved back', 'info');
      }

      // Handle create project group actions
      if (entry.action === 'createProjectGroup') {
          const groupIdx = projectGroups.findIndex(g => g.id === entry.projectGroupId);
          if (groupIdx !== -1) {
              projectGroups = projectGroups.filter(g => g.id !== entry.projectGroupId);
              await activeAdapter.deleteProjectGroup(entry.projectGroupId);
              showNotification('Undo: Group deleted', 'info');
          }
      }

      // Handle delete project group actions
      if (entry.action === 'deleteProjectGroup') {
          if (entry.previousState !== null) {
              const restoredGroup = { ...entry.previousState } as ProjectGroup;
              projectGroups = [...projectGroups, restoredGroup];
              await activeAdapter.saveProjectGroup(restoredGroup);
              showNotification('Undo: Group restored', 'success');
          }
      }

      // Handle reorder project group actions
      if (entry.action === 'reorderProjectGroup') {
          projectGroups = entry.previousState?.groups || [];
          showNotification('Undo: Group order restored', 'info');
      }

      // Handle reorder project actions
      if (entry.action === 'reorderProject') {
          projects = entry.previousState?.projects || [];
          showNotification('Undo: Project order restored', 'info');
      }
  }

  /**
   * Redo the last undone action
   */
  async function handleRedo() {
      const entry = historyManager.redo();
      if (!entry) {
          showNotification('Nothing to redo', 'info');
          return;
      }

      // Log the redo action for history
      try {
          await activeAdapter.logAction({
              taskId: entry.taskId,
              actionType: 'redo',
              metadata: { action: entry.action },
          });
      } catch(e) { console.warn('logAction failed', e); }

      // Handle toggle actions
      if (entry.action === 'toggle') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1 && entry.newState !== null) {
              const task = tasks[taskIdx];
              const redone = {
                  ...task,
                  ...entry.newState,
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              tasks[taskIdx] = redone;
              await activeAdapter.saveTask(redone);
              window.dispatchEvent(new Event('taskToggled'));
          }
          showNotification('Redo: Task ' + (entry.newState?.isChecked ? 'checked' : 'unchecked'), 'info');
      }

      // Handle create task actions
      if (entry.action === 'create') {
          if (entry.newState !== null) {
              const existingIdx = tasks.findIndex(t => t.id === entry.taskId);
              if (existingIdx === -1 && entry.newState) {
                  const restoredTask = { ...entry.newState } as TodoItem;
                  tasks = [...tasks, restoredTask];
                  await activeAdapter.saveTask(restoredTask);
                  showNotification('Redo: Task restored', 'success');
              }
          }
      }

      // Handle delete task actions
      if (entry.action === 'delete') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1) {
              tasks = tasks.filter(t => t.id !== entry.taskId);
              await activeAdapter.deleteTask(entry.taskId);
              showNotification('Redo: Task deleted', 'info');
          }
      }

      // Handle bulk complete actions
      if (entry.action === 'bulkComplete') {
          const taskIds = entry.taskIds || [];
          for (const taskId of taskIds) {
              const taskIdx = tasks.findIndex(t => t.id === taskId);
              if (taskIdx !== -1 && entry.newState?.tasks?.[taskId]) {
                  const task = tasks[taskIdx];
                  const redone = {
                      ...task,
                      isChecked: entry.newState.tasks[taskId].isChecked,
                      updatedAt: new Date(),
                      hlc_timestamp: hlc.now()
                  };
                  tasks[taskIdx] = redone;
                  await activeAdapter.saveTask(redone);
              }
          }
          showNotification('Redo: Tasks checked', 'success');
      }

      // Handle bulk delete actions
      if (entry.action === 'bulkDelete') {
          const taskIds = entry.taskIds || [];
          tasks = tasks.filter(t => !taskIds.includes(t.id));
          for (const taskId of taskIds) {
              await activeAdapter.deleteTask(taskId);
          }
          showNotification('Redo: Tasks deleted', 'info');
      }

      // Handle bulk move actions
      if (entry.action === 'bulkMove') {
          const taskIds = entry.taskIds || [];
          const targetProjectId = entry.metadata?.targetProjectId;
          for (const taskId of taskIds) {
              const taskIdx = tasks.findIndex(t => t.id === taskId);
              if (taskIdx !== -1) {
                  const task = tasks[taskIdx];
                  const redone = {
                      ...task,
                      projectId: targetProjectId === 'inbox' ? undefined : targetProjectId,
                      updatedAt: new Date(),
                      hlc_timestamp: hlc.now()
                  };
                  tasks[taskIdx] = redone;
                  await activeAdapter.saveTask(redone);
              }
          }
          showNotification('Redo: Tasks moved', 'success');
      }

      // Handle move task actions
      if (entry.action === 'moveTask') {
          const taskIdx = tasks.findIndex(t => t.id === entry.taskId);
          if (taskIdx !== -1) {
              const task = tasks[taskIdx];
              const targetProjectId = entry.metadata?.targetProjectId;
              const newState = entry.newState as { projectId?: string; sectionId?: string } || {};
              const redone = {
                  ...task,
                  projectId: targetProjectId === 'inbox' ? undefined : targetProjectId,
                  sectionId: newState.sectionId, // Apply new section state
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              // Create new array to trigger reactivity in Svelte 5
              tasks = tasks.map((t, i) => i === taskIdx ? redone : t);
              await activeAdapter.saveTask(redone);
              showNotification('Redo: Task moved', 'success');
          } else {
              showNotification('Task not found for redo', 'info');
          }
      }

      // Handle create project actions
      if (entry.action === 'createProject') {
          if (entry.newState !== null) {
              const existingIdx = projects.findIndex(p => p.id === entry.projectId);
              if (existingIdx === -1 && entry.newState) {
                  const restoredProject = { ...entry.newState } as Project;
                  projects = [...projects, restoredProject];
                  await activeAdapter.saveProject(restoredProject);
                  showNotification('Redo: Project restored', 'success');
              }
          }
      }

      // Handle delete project actions
      if (entry.action === 'deleteProject') {
          const projectIdx = projects.findIndex(p => p.id === entry.projectId);
          if (projectIdx !== -1) {
              projects = projects.filter(p => p.id !== entry.projectId);
              await activeAdapter.deleteProject(entry.projectId);
              showNotification('Redo: Project deleted', 'info');
          }
      }

      // Handle move project actions (between groups)
      if (entry.action === 'moveProject') {
          const projectIdx = projects.findIndex(p => p.id === entry.projectId);
          if (projectIdx !== -1) {
              const project = projects[projectIdx];
              const redone = {
                  ...project,
                  parentId: entry.metadata?.targetGroupId,
                  updatedAt: new Date(),
                  hlc_timestamp: hlc.now()
              };
              projects[projectIdx] = redone;
              await activeAdapter.saveProject(redone);
          }
          showNotification('Redo: Project moved', 'success');
      }

      // Handle create project group actions
      if (entry.action === 'createProjectGroup') {
          if (entry.newState !== null) {
              const existingIdx = projectGroups.findIndex(g => g.id === entry.projectGroupId);
              if (existingIdx === -1 && entry.newState) {
                  const restoredGroup = { ...entry.newState } as ProjectGroup;
                  projectGroups = [...projectGroups, restoredGroup];
                  await activeAdapter.saveProjectGroup(restoredGroup);
                  showNotification('Redo: Group restored', 'success');
              }
          }
      }

      // Handle delete project group actions
      if (entry.action === 'deleteProjectGroup') {
          const groupIdx = projectGroups.findIndex(g => g.id === entry.projectGroupId);
          if (groupIdx !== -1) {
              projectGroups = projectGroups.filter(g => g.id !== entry.projectGroupId);
              await activeAdapter.deleteProjectGroup(entry.projectGroupId);
              showNotification('Redo: Group deleted', 'info');
          }
      }

      // Handle reorder project group actions
      if (entry.action === 'reorderProjectGroup') {
          projectGroups = entry.newState?.groups || [];
          showNotification('Redo: Group order restored', 'info');
      }

      // Handle reorder project actions
      if (entry.action === 'reorderProject') {
          projects = entry.newState?.projects || [];
          showNotification('Redo: Project order restored', 'info');
      }
  }

  /**
   * Handle Tab key to focus task creation input
   * Focuses the main input in list view, or first section input in board/project views
   */
  function handleTabFocus() {
      // In board view or project view with sections, focus the first section's add task input
      if (viewMode === 'board' || (activeProjectId && projects.find(p => p.id === activeProjectId))) {
          // Try to focus the first "Add Task" button in sections
          const addTaskButtons = document.querySelectorAll('.add-task-ghost');
          if (addTaskButtons.length > 0) {
              // Click the button to open the input
              (addTaskButtons[0] as HTMLElement).click();
              // Wait for the input to appear and focus it
              setTimeout(() => {
                  const input = document.querySelector('input.new-task-input') as HTMLInputElement;
                  if (input) {
                      input.focus();
                  }
              }, 50);
              showNotification('Focus: First section task input', 'info');
              return;
          }
      }
      
      // In list view or inbox, focus the main task input at bottom
      const taskInputContainer = document.querySelector('.task-input-container');
      if (taskInputContainer) {
          const taskInput = taskInputContainer.querySelector('input') as HTMLInputElement;
          if (taskInput) {
              taskInput.focus();
              showNotification('Focus: Task creation input', 'info');
              return;
          }
      }
      
      // Fallback: try to find any task input in the DOM (for Kanban/Project views)
      const anyTaskInput = document.querySelector('input.new-task-input') as HTMLInputElement;
      if (anyTaskInput) {
          anyTaskInput.focus();
          showNotification('Focus: Task input', 'info');
          return;
      }
      
      // Last resort: open quick add
      isQuickAddOpen = true;
      showNotification('Focus: Quick Add', 'info');
  }

  function handleContextMenu(event: CustomEvent<{ task: TodoItem, x: number, y: number }>) {
      const { task, x, y } = event.detail;
      contextMenuData = { task, x, y };
  }

  async function handleContextAction(detail: { action: string, value: any, task: TodoItem }) {
      const { action, value, task } = detail;
      const updated = { ...task };
      let changed = false;

      switch (action) {
          case 'edit':
               editingTask = task;
               contextMenuData = null;
               return; 
          case 'duplicate':
               const dup = { 
                   ...task, 
                   id: crypto.randomUUID(), 
                   createdDate: new Date(), 
                   updatedAt: new Date(),
                   title: task.title + ' (copy)'
               };
               tasks = [...tasks, dup];
               await activeAdapter.saveTask(dup);
               contextMenuData = null;
               return;
          case 'setPriority': updated.priority = value; changed = true; break;
          case 'setDueDate': 
               if (value === 'today') {
                   const d = new Date();
                   d.setHours(23, 59, 59, 999);
                   updated.dueDate = d;
               }
               else if (value === 'tomorrow') { 
                   const d = new Date(); 
                   d.setDate(d.getDate()+1); 
                   d.setHours(23, 59, 59, 999);
                   updated.dueDate = d; 
               }
               else if (value === 'next_week') { 
                   const d = new Date(); 
                   d.setDate(d.getDate()+7); 
                   d.setHours(23, 59, 59, 999);
                   updated.dueDate = d; 
               }
               else if (value === null) updated.dueDate = undefined;
               changed = true; 
               break;
          case 'setCustomDate':
               // value is Date object or ISO string from DatePicker
               if (value) {
                   const d = new Date(value);
                   d.setHours(23, 59, 59, 999);
                   updated.dueDate = d;
                   changed = true;
               }
               break;
          case 'moveToProject':
               // value is the target project ID
               if (value) {
                   updated.projectId = value;
                   changed = true;
                   // Log the move action
                   await activeAdapter.logAction({
                       taskId: task.id,
                       taskName: task.title,
                       actionType: 'moved',
                       projectId: value,
                       oldValue: task.projectId || 'Inbox',
                       newValue: projects.find(p => p.id === value)?.name || 'Unknown'
                   });
               }
               break;
          case 'delete':
               showConfirm("Delete Task", `Delete "${task.title}"?`, async () => {
                   await activeAdapter.deleteTask(task.id);
                   tasks = tasks.filter(t => t.id !== task.id);
                    confirmData = null;
                });
                contextMenuData = null;
                return; 
      }
      if (changed) {
          await updateTask({ detail: updated } as CustomEvent);
          contextMenuData = null;
      }
  }

  function setActiveProject(event: CustomEvent<string | null>) {
      activeProjectId = event.detail;
      activeTagId = null; // Clear single tag filter when switching projects
      activeTagIds = []; // Clear multi-tag filter when switching projects
      setSpecialView(null); // Clear special views when navigating
      searchQuery = ''; // Clear search on nav
  }

  function selectTag(tagName: string) {
      activeTagId = tagName;
      activeTagIds = []; // Clear multi-tag filter when using single tag view
      activeProjectId = null; // Clear project filter when viewing tag
      setSpecialView(null);
      searchQuery = '';
  }

  function toggleTagFilter(tagName: string) {
      const index = activeTagIds.indexOf(tagName);
      if (index > -1) {
          // Remove tag from filter
          activeTagIds = activeTagIds.filter(t => t !== tagName);
      } else {
          // Add tag to filter
          activeTagIds = [...activeTagIds, tagName];
      }
      // Clear single tag view and project filter when using multi-tag filter
      activeTagId = null;
      activeProjectId = null;
      setSpecialView(null);
      searchQuery = '';
  }

  function handleToggleTag(event: CustomEvent<string>) {
      toggleTagFilter(event.detail);
  }

  function handleClearTags() {
      clearTagFilters();
  }

  function clearTagFilters() {
      activeTagIds = [];
      activeTagId = null;
  }

  // Multi-select bulk action functions
  function toggleTaskSelection(taskId: string) {
      if (selectedTaskIds.has(taskId)) {
          selectedTaskIds.delete(taskId);
      } else {
          selectedTaskIds.add(taskId);
      }
      selectedTaskIds = new Set(selectedTaskIds); // Trigger reactivity
  }

  function selectAllTasks() {
      sortedTasks.forEach(t => selectedTaskIds.add(t.id));
      selectedTaskIds = new Set(selectedTaskIds);
  }

  function clearSelection() {
      selectedTaskIds.clear();
      selectedTaskIds = new Set();
  }

  async function bulkCompleteTasks() {
      const now = new Date();
      const selectedTasks = tasks.filter(t => selectedTaskIds.has(t.id));

      // Record previous state for undo
      const previousState: Record<string, { isChecked: boolean }> = {};
      selectedTasks.forEach(t => {
          previousState[t.id] = { isChecked: t.isChecked };
      });

      for (const task of selectedTasks) {
          const updated = { ...task, isChecked: true, updatedAt: now, hlc_timestamp: hlc.now() };
          await activeAdapter.saveTask(updated);
          await activeAdapter.logAction({
              taskId: task.id,
              taskName: task.title,
              actionType: 'completed',
              projectId: task.projectId,
          });
      }

      // Refresh tasks array
      tasks = tasks.map(t =>
          selectedTaskIds.has(t.id)
              ? { ...t, isChecked: true, updatedAt: now, hlc_timestamp: hlc.now() }
              : t
      );

      // Record history for undo
      historyManager.record('bulkComplete', undefined, { tasks: previousState }, null, undefined, Array.from(selectedTaskIds));

      clearSelection();
      showNotification('Tasks completed', 'success');
  }

  async function bulkDeleteTasks() {
      const selectedTasks = tasks.filter(t => selectedTaskIds.has(t.id));

      showConfirm(
          'Delete Tasks',
          `Are you sure you want to delete ${selectedTasks.length} task(s)? This action can be undone.`,
          async () => {
              // Record previous state for undo
              const deletedTasks = selectedTasks.map(t => ({ ...t }));

              for (const task of selectedTasks) {
                  await activeAdapter.deleteTask(task.id);
              }

              tasks = tasks.filter(t => !selectedTaskIds.has(t.id));

              // Record history for undo
              historyManager.record('bulkDelete', undefined, { tasks: deletedTasks }, null, undefined, Array.from(selectedTaskIds));

              clearSelection();
              showNotification(`${selectedTasks.length} task(s) deleted`, 'success');
              
              // Close the confirmation modal
              confirmData = null;
          }
      );
  }

  async function bulkMoveTasks(targetProjectId: string) {
      const now = new Date();
      const selectedTasks = tasks.filter(t => selectedTaskIds.has(t.id));

      // Record previous state for undo
      const previousState: Record<string, { projectId?: string }> = {};
      selectedTasks.forEach(t => {
          previousState[t.id] = { projectId: t.projectId };
      });

      for (const task of selectedTasks) {
          const updated = {
              ...task,
              projectId: targetProjectId === 'inbox' ? undefined : targetProjectId,
              updatedAt: now,
              hlc_timestamp: hlc.now()
          };
          await activeAdapter.saveTask(updated);
      }

      tasks = tasks.map(t =>
          selectedTaskIds.has(t.id)
              ? {
                  ...t,
                  projectId: targetProjectId === 'inbox' ? undefined : targetProjectId,
                  updatedAt: now,
                  hlc_timestamp: hlc.now()
                }
              : t
      );

      // Record history for undo
      historyManager.record('bulkMove', undefined, { tasks: previousState }, null, undefined, Array.from(selectedTaskIds), {
          sourceProjectId: previousState[Array.from(selectedTaskIds)[0]]?.projectId,
          targetProjectId
      });

      clearSelection();
      showNotification(`${selectedTasks.length} task(s) moved`, 'success');
  }

  function handleSearch(event: CustomEvent<string>) {
      searchQuery = event.detail;
  }
</script>

<div class="app-container">
  {#if isMatrixTheme}
      <div class="matrix-bg" aria-hidden="true">
          {#each matrixColumns as column}
              <div 
                  class="matrix-column" 
                  style="left: {column.left}%; animation-duration: {column.duration}s; animation-delay: {column.delay}s"
              >
                  {column.code}
              </div>
          {/each}
      </div>
  {/if}
  
  <Sidebar
      {projects}
      {projectGroups}
      {tasks}
      {allTags}
      {activeProjectId}
      {showKarmaView}
      {showHistoryLog}
      {isSettingsOpen}
      isOpen={isSidebarOpen}
      groupBy={groupBy}
      sortBy={sortBy}
      on:select={setActiveProject}
      on:toggleTag={handleToggleTag}
      on:clearTags={handleClearTags}
      on:search={handleSearch}
      on:close={() => isSidebarOpen = false}
      on:changeGroupBy={(e) => groupBy = e.detail}
      on:changeSortBy={(e) => sortBy = e.detail}
      on:settings={() => isSettingsOpen = true}
      on:karma={() => setSpecialView('karma')}
      on:history={() => setSpecialView('history')}
      on:createProject={handleCreateProject}
      on:createProjectGroup={handleCreateProjectGroup}
      on:deleteProject={handleDeleteProject}
      on:deleteProjectGroup={handleDeleteProjectGroup}
      on:renameProject={handleRenameProject}
      on:renameProjectGroup={handleRenameProjectGroup}
      on:moveTaskToProject={handleMoveTaskToProject}
      on:moveProjectToGroup={handleMoveProjectToGroup}
      on:reorderProject={handleReorderProject}
      on:reorderProjectGroup={handleReorderProjectGroup}
  />
  
  {#if isSidebarOpen}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div 
        class="overlay" 
        role="button"
        tabindex="-1"
        aria-label="Close Sidebar"
        onclick={() => isSidebarOpen = false} 
      ></div>
  {/if}

  <MainView title={activeProjectName} showHeader={!showKarmaView && !showActivityLog && !showHistoryLog && !showLabelsFilters}>
      <div slot="title-append">
          {#if projectProgress !== null}
              <CircularProgress progress={projectProgress} size={20} strokeWidth={3} />
          {/if}
      </div>

      <div slot="actions" class="view-actions titlebar-drag-region">
           <!-- No-drag for interactive elements -->
           {#if !showKarmaView && !showActivityLog && !showLabelsFilters}
               <button 
                 class="icon-btn { (activeProjectId ? showCompletedMap[activeProjectId] : showCompletedMap['inbox']) ? 'active' : '' }" 
                 onclick={toggleShowCompleted}
                 title="Toggle Completed Tasks"
               >
                 { (activeProjectId ? showCompletedMap[activeProjectId] : showCompletedMap['inbox']) ? '👁️' : '👁️‍🗨️' }
                 <ShortcutHint key="H" position="bottom" />
               </button>
               <div class="divider"></div>
           {/if}
           {#if !showKarmaView && !showActivityLog && !showLabelsFilters}
               <div class="action-group no-drag">
                    <button 
                      class="icon-btn {viewMode === 'list' ? 'active' : ''}"
                      onclick={() => viewMode = 'list'}
                      title="List View"
                    >📄 <ShortcutHint key="V L" /> </button>
                    <button 
                      class="icon-btn {viewMode === 'board' ? 'active' : ''}" 
                      onclick={() => viewMode = 'board'}
                      title="Board View"
                    >📊 <ShortcutHint key="V B" /> </button>
                    <button 
                      class="icon-btn {viewMode === 'calendar' ? 'active' : ''}"
                      onclick={() => viewMode = 'calendar'}
                      title="Calendar View"
                    >📅 <ShortcutHint key="V C" /> </button>
               </div>
           {/if}
           
           <div class="divider"></div>

           {#if !showKarmaView && !showActivityLog && !showLabelsFilters}
               <select bind:value={groupBy} class="group-select no-drag desktop-only" title="Group By">
                  <option value="none">Group: None</option>
                  <option value="date">Group: Date</option>
                  <option value="priority">Group: Priority</option>
                  <option value="project">Group: Project</option>
                  <option value="section">Group: Section</option>
               </select>

               <select bind:value={sortBy} class="group-select no-drag desktop-only" title="Sort By">
                  <option value="kanban">Sort: Default</option>
                  <option value="date">Sort: Date</option>
                  <option value="priority">Sort: Priority</option>
                  <option value="name">Sort: Name</option>
               </select>

               <div class="divider"></div>
           {/if}
           
           <div class="no-drag">
               <ThemeSwitcher />
           </div>
      </div>

      <div slot="default" class="task-view {(viewMode === 'board' && !showKarmaView && !showActivityLog && !showLabelsFilters) ? 'board-mode' : ''}">
          <button class="hamburger no-drag" onclick={() => isSidebarOpen = !isSidebarOpen} aria-label="Toggle Sidebar">☰</button>
          
          {#if viewMode === 'list' && !searchQuery && activeProjectId !== 'calendar' && !showKarmaView && !showActivityLog && !showHistoryLog && !showLabelsFilters}
              <div class="task-input-container">
                   <TaskInput onsubmit={(d: any) => addTask({ detail: d } as CustomEvent<any>)} />
              </div>
          {/if}
          
          <div class="task-list">
              {#if showKarmaView}
                      <KarmaView {gameModeEnabled} />
                  {:else if showActivityLog}
                       <ActivityLog projects={projects} />
                  {:else if showHistoryLog}
                       <HistoryLog />
                  {:else if showLabelsFilters}
                       <LabelsFiltersView projects={projects} />
                  {:else if viewMode === 'board'}
                      <KanbanView
                          tasks={sortedTasks}
                          sections={activeSections}
                          on:toggle={toggleTask}
                          on:update={updateTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:addTask={handleAddTaskFromKanban}
                          on:addSection={handleAddSection}
                          on:deleteSection={handleDeleteSection}
                          on:moveTask={handleMoveTask}
                          on:reorderTask={handleReorderTask}
                          on:reorderTasksVector={handleReorderTasksVector}
                      />
                  {:else if viewMode === 'calendar'}
                      <CalendarView 
                          tasks={sortedTasks} 
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if activeProjectId === 'upcoming'}
                       <UpcomingView 
                          tasks={sortedTasks} 
                          projects={projects}
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                       />
                  {:else if groupBy !== 'none' && groupBy !== 'date'}
                       <!-- GroupBy overrides project view -->
                       {#key activeProjectId + '-' + groupBy}
                       <GroupedListView
                          groups={groupedTasks}
                          projects={projects}
                          tasks={tasks}
                          sections={activeSections}
                          activeProjectId={activeProjectId}
                          isSelected={(taskId) => selectedTaskIds.has(taskId)}
                          onToggleSelect={toggleTaskSelection}
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                          on:addTask={handleAddTaskFromKanban}
                          on:addSection={(e) => handleAddSection(e)}
                          on:deleteSection={handleDeleteSection}
                          isGroupedBySection={groupBy === 'section'}
                       />
                       {/key}
                  {:else if viewMode === 'list' && groupBy === 'date'}
                      <ListView
                          tasks={sortedTasks}
                          {projects}
                          groupByDate={true}
                          isSelected={(taskId) => selectedTaskIds.has(taskId)}
                          onToggleSelect={toggleTaskSelection}
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                          on:nestedReorder={handleNestedReorder}
                      />
                  {:else if groupBy === 'none'}
                      <!-- Group by none: use flat ListView without section grouping -->
                      <ListView
                          tasks={sortedTasks}
                          {projects}
                          groupByDate={false}
                          isSelected={(taskId) => selectedTaskIds.has(taskId)}
                          onToggleSelect={toggleTaskSelection}
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                          on:nestedReorder={handleNestedReorder}
                      />
                  {:else if !searchQuery && !['inbox', 'today', 'upcoming'].includes(activeProjectId ?? '') && activeProjectId && projects.find(p => p.id === activeProjectId)}
                       <ProjectView 
                          tasks={sortedTasks} 
                          projects={projects}
                          sections={activeSections}
                          activeProject={projects.find(p => p.id === activeProjectId)!}
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask} 
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                          on:moveTask={handleMoveTask}
                          on:addTask={handleAddTaskFromKanban}
                          on:addSection={handleAddSection}
                          on:nestedReorder={handleNestedReorder}
                          on:reorderTasksVector={handleReorderTasksVector}
                       />
                  {:else if filteredTasks.length === 0 && !searchQuery}
                       <div class="empty-state">
                           <p>All clear! Relax and recharge.</p>
                       </div>
                  {:else}
                       <ListView
                          tasks={sortedTasks}
                          {projects}
                          isSelected={(taskId) => selectedTaskIds.has(taskId)}
                          onToggleSelect={toggleTaskSelection}
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                          on:reorderTask={handleReorderTask}
                          on:nestedReorder={handleNestedReorder}
                       />
                  {/if}
          </div>
      </div>
  </MainView>
  
  {#if editingTask}
      {#key editingTask.id}
          <TaskDetailModal 
              task={editingTask} 
              subtasks={tasks.filter(t => t.parentId === editingTask!.id)}
              projects={projects}
              onsave={(updatedTask: TodoItem) => saveTaskDetails({ detail: updatedTask } as CustomEvent<TodoItem>)}
              onclose={() => editingTask = null}
              oncreateSubtask={(detail: {parentId: string, title: string}) => handleCreateSubtask({ detail } as CustomEvent<{parentId: string, title: string}>)}
              ontoggleSubtask={(sub: TodoItem) => toggleTask({ detail: sub } as CustomEvent<TodoItem>)}
          />
      {/key}
  {/if}
  
  {#if isSettingsOpen}
      <SettingsView onclose={() => isSettingsOpen = false} />
  {/if}

  {#if contextMenuData}
      <ContextMenu 
          x={contextMenuData.x} 
          y={contextMenuData.y} 
          task={contextMenuData.task}
          projects={projects}
          onaction={handleContextAction}
          onclose={() => contextMenuData = null}
      />
  {/if}

  {#if isMultiSelectMode}
      <BulkActionBar
          selectedCount={selectedTaskIds.size}
          {projects}
          showMoveDropdown={true}
          on:action={(e: CustomEvent<{ action: string, value?: any }>) => {
              const { action, value } = e.detail;
              if (action === 'clear') clearSelection();
              else if (action === 'complete') bulkCompleteTasks();
              else if (action === 'delete') bulkDeleteTasks();
              else if (action === 'move') bulkMoveTasks(value);
          }}
      />
  {/if}

  <GlobalQuickAdd 
      isOpen={isQuickAddOpen} 
      onclose={() => isQuickAddOpen = false} 
      onsubmit={(detail) => addTask({ detail } as CustomEvent)}
  />
  {#if isCheatsheetOpen}
      <KeyboardCheatsheet onclose={() => isCheatsheetOpen = false} />
  {/if}
  {#if confirmData}
      <ConfirmationModal
          title={confirmData.title}
          message={confirmData.message}
          type={confirmData.type}
          onconfirm={confirmData.onConfirm}
          oncancel={() => confirmData = null}
      />
  {/if}

  {#if notification}
      <div class="notification-banner" class:info={notification.type === 'info'} class:success={notification.type === 'success'}>
          <span class="notification-icon">{notification.type === 'success' ? '✓' : '↶'}</span>
          <span class="notification-message">{notification.message}</span>
      </div>
  {/if}

  <!-- Mobile FAB: only shown on narrow screens -->
  <!-- svelte-ignore a11y_consider_explicit_label -->
  <button 
      class="fab no-drag" 
      onclick={() => isQuickAddOpen = true}
      title="Add Task (Q)"
      aria-label="Add Task"
  >
      +
      <ShortcutHint key="Q" position="bottom" />
  </button>

</div>

<style>
  .app-container {
      display: flex;
      height: 100vh;
      width: 100vw;
      overflow: hidden;
      position: relative;
      background-color: var(--color-bg-base);
      color: var(--color-text-primary);
  }
  
  /* Mobile Overlay */
  .overlay {
      position: fixed;
      top: 0; left: 0; right: 0; bottom: 0;
      background: rgba(0,0,0,0.5);
      z-index: 1050;
  }
  @media (min-width: 768px) { .overlay { display: none; } }

  .hamburger {
      display: none;
      position: absolute;
      top: calc(var(--safe-area-top) + 12px);
      left: 12px;
      z-index: 1200;
      background: var(--button-bg);
      border: var(--button-border);
      color: var(--button-text);
      font-size: 18px;
      padding: 6px 10px;
      border-radius: var(--button-radius);
      box-shadow: var(--card-shadow);
  }
  
  :root[data-theme="retro98"] .hamburger {
      border: var(--border-outset);
  }
  .hamburger:hover { background: var(--color-bg-hover); }
  @media (max-width: 768px) { .hamburger { display: flex; } }
  
  .task-view {
      padding-top: 0;
  }

  @media (max-width: 768px) {
      .task-view { padding-top: 48px; }
  }
  
  /* Task input fixed at top - fixed under header */
  .task-input-container {
      position: fixed;
      top: var(--header-height, 48px);
      right: 0;
      left: var(--sidebar-width, 280px);
      background: var(--color-bg-base);
      border-bottom: 1px solid var(--color-divider);
      z-index: 100;
      padding: 0;
  }
  
  @media (max-width: 768px) {
      .task-input-container {
          left: 0;
      }
  }
  
  .input-container {
      padding: 3px 12px;
  }

  .task-list {
      margin-top: 48px;
      height: 100%;
      display: flex;
      flex-direction: column;
  }
  
  .loading, .empty-state {
      padding: var(--spacing-xl);
      text-align: center;
      color: var(--color-text-secondary);
  }
  
  .view-actions {
      display: flex;
      gap: 4px;
      align-items: center;
  }
  
  .action-group {
      display: flex;
      gap: 2px;
  }
  
  .divider {
      width: 1px;
      height: 16px;
      background: var(--color-divider);
      margin: 0 4px;
  }
    .icon-btn {
       opacity: 0.8;
       border-radius: var(--button-radius);
       border: var(--button-border);
       padding: 0px 6px;
       background: transparent;
       color: var(--color-text-secondary);
   }
   .icon-btn.active {
       opacity: 1;
       background-color: var(--button-bg);
       color: var(--button-text);
       border: var(--button-border);
   }
   :root[data-theme="retro98"] .icon-btn.active {
       border: var(--border-inset);
   }
   :root[data-theme="retro98"] .icon-btn:not(.active) {
       border: 1px solid transparent;
   }
  .icon-btn:hover {
      opacity: 1;
      background-color: var(--color-bg-hover);
  }
  
  .task-view.board-mode {
      height: 100%;
      padding: 0;
  }
    .group-select {
       background: var(--button-bg);
       border: var(--button-border);
       border-radius: var(--button-radius);
       font-size: var(--font-size-sm);
       color: var(--button-text);
       cursor: pointer;
       padding: 4px 8px;
       transition: all 0.2s;
   }
   .group-select:hover {
       opacity: 0.9;
   }
   :root[data-theme="retro98"] .group-select {
       border: var(--border-outset);
       background: var(--color-bg-base);
       color: black;
   }
  .group-select:focus {
      outline: 2px solid var(--color-primary);
      outline-offset: 0;
      background-color: var(--color-bg-base);
  }

  /* MacOS Drag */
  .titlebar-drag-region {
      -webkit-app-region: drag;
  }
  .no-drag {
      -webkit-app-region: no-drag;
  }
  
  /* Mobile FAB */
  .fab {
      display: none;
      position: fixed;
      bottom: calc(var(--safe-area-bottom) + 24px);
      right: 24px;
      width: 56px;
      height: 56px;
      background: var(--button-bg);
      color: var(--button-text);
      border: var(--button-border);
      border-radius: var(--button-radius);
      font-size: 24px;
      box-shadow: var(--card-shadow);
      z-index: 1000;
      cursor: pointer;
      align-items: center;
      justify-content: center;
      flex-direction: column;
      line-height: 1;
      padding: 0;
      -webkit-app-region: no-drag;
      transition: all 0.2s;
  }
  
  :root[data-theme="retro98"] .fab {
      border: var(--border-outset);
      border-radius: 0;
      background: #c0c0c0;
      color: black;
      width: 48px;
      height: 48px;
  }
  :root[data-theme="retro98"] .fab:active {
      border: var(--border-inset);
  }
  
  .fab .shortcut-hint {
      font-size: 9px;
      margin-top: -2px;
      opacity: 0.8;
  }

  @media (max-width: 768px) {
      .fab { display: flex; }
  }

  /* Hide desktop-only elements on mobile */
  .desktop-only {
      display: block;
  }

  @media (max-width: 768px) {
      .desktop-only { display: none; }
      .fab { display: flex; }
  }

  /* Mobile responsive */
  @media (max-width: 768px) {
      .view-actions .divider:not(:first-child) { display: none; }
      .action-group { gap: 0; }
  }

  /* Undo/Redo notification banner */
  .notification-banner {
      position: fixed;
      bottom: 80px;
      left: 50%;
      transform: translateX(-50%) translateY(20px);
      background: var(--color-bg-base);
      border: 1px solid var(--color-border);
      border-radius: 8px;
      padding: 10px 16px;
      display: flex;
      align-items: center;
      gap: 8px;
      box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
      z-index: 10000;
      animation: slideUpFade 0.3s ease-out forwards;
      max-width: 90%;
      width: auto;
  }

  @keyframes slideUpFade {
      to {
          transform: translateX(-50%) translateY(0);
          opacity: 1;
      }
      from {
          transform: translateX(-50%) translateY(20px);
          opacity: 0;
      }
  }

  .notification-banner.info {
      background: var(--color-bg-base);
      border-color: var(--color-primary);
  }

  .notification-banner.success {
      background: var(--color-bg-base);
      border-color: var(--color-priority-4);
  }

  .notification-icon {
      font-size: 16px;
      font-weight: 600;
      flex-shrink: 0;
  }

  .notification-banner.info .notification-icon {
      color: var(--color-primary);
  }

  .notification-banner.success .notification-icon {
      color: var(--color-priority-4);
  }

  .notification-message {
      font-size: 13px;
      color: var(--color-text-primary);
      font-weight: 500;
      white-space: nowrap;
  }

  @media (max-width: 768px) {
      .notification-banner {
          bottom: 70px;
          padding: 3px 12px;
      }

      .notification-message {
          font-size: 12px;
      }
  }
</style>
