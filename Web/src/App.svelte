<script lang="ts">
  import { onMount } from 'svelte';
  import { activeAdapter } from './services/Adapter';
  import type { TodoItem, Project, Section, ChangeLog } from './lib/types';
  
  // Components
  import Sidebar from './components/Layout/Sidebar.svelte';
  import MainView from './components/Layout/MainView.svelte';
  import TaskItem from './components/Task/TaskItem.svelte';
  import TaskInput from './components/Task/TaskInput.svelte';

  // State
  let tasks: TodoItem[] = [];
  let projects: Project[] = [];
  let sections: Section[] = [];
  let activeProjectId: string | null = 'inbox';
  let viewMode: 'list' | 'board' | 'calendar' = 'list';
  let isSidebarOpen = window.innerWidth > 768; // Default open on desktop
  let loading = true;
  let searchQuery = '';
  let editingTask: TodoItem | null = null;
  let isSettingsOpen = false;
  let editingTask: TodoItem | null = null;
  let isSettingsOpen = false;
  let contextMenuData: { x: number, y: number, task: TodoItem } | null = null;
  let groupBy: 'none' | 'priority' | 'project' = 'none';
  let groupBy: 'none' | 'priority' | 'project' = 'none';

  $: filteredTasks = tasks.filter(t => {
      // ... existing filter logic ...
      // I will copy existing logic in next step or use multi_replace if context matches.
      // But here I'm replacing lines 21-25. wait lines 21-25 is state declaration?
      // "let editingTask... contextMenuData..." is my previous edit.
      // I will append groupBy state.
  // Actually, I should use insert/replace carefully.
  // I will replace "let contextMenuData..." and add groupBy.
  
  // And I need groupedTasks derived store.
  
  }); 
  // Wait, I can't put `$: groupedTasks` inside `$: filteredTasks` block.
  // I need separate block.


  $: filteredTasks = tasks.filter(t => {
      if (searchQuery) {
          const q = searchQuery.toLowerCase();
          return t.title.toLowerCase().includes(q) || (t.notes && t.notes.toLowerCase().includes(q));
      }
      
      // Smart Views
      if (activeProjectId === 'today') {
          if (!t.dueDate) return false;
          const today = new Date();
          const d = new Date(t.dueDate);
          return d.getDate() === today.getDate() && 
                 d.getMonth() === today.getMonth() && 
                 d.getFullYear() === today.getFullYear() && 
                 !t.isChecked;
      }
      
      if (activeProjectId === 'upcoming') {
          if (!t.dueDate) return false;
          const today = new Date();
          today.setHours(0,0,0,0);
          const d = new Date(t.dueDate);
          return d >= today && !t.isChecked; // Future dates
      }
      
      if (activeProjectId === 'inbox' || activeProjectId === null) {
           // Inbox logic: Items with no project? OR items in filtered 'Inbox' project?
           // Current logic was "null means Inbox/Active". 
           // Let's assume Inbox is "no project" OR the project named "Inbox".
           // Getting cleaner: Inbox = tasks with no projectId.
           return !t.projectId && !t.isChecked;
      }
      
      return t.projectId === activeProjectId && !t.isChecked;
  });

  $: groupedTasks = ((): { name: string, tasks: TodoItem[] }[] => {
      if (groupBy === 'none') return [];
      
      const groups: { name: string, tasks: TodoItem[] }[] = [];
      const map = new Map<string, TodoItem[]>();
      
      if (groupBy === 'priority') {
          filteredTasks.forEach(t => {
              const p = t.priority;
              const key = `Priority ${p}`; // Or name them High, Medium, etc.
              // P1 = High/Red
              const name = p === 1 ? 'Priority 1' : p === 2 ? 'Priority 2' : p === 3 ? 'Priority 3' : 'Priority 4';
              if (!map.has(name)) map.set(name, []);
              map.get(name)!.push(t);
          });
          // Sort keys: P1 first
          ['Priority 1', 'Priority 2', 'Priority 3', 'Priority 4'].forEach(name => {
              if (map.has(name)) groups.push({ name, tasks: map.get(name)! });
          });
      } else if (groupBy === 'project') {
          filteredTasks.forEach(t => {
              const pid = t.projectId || 'inbox';
              const name = pid === 'inbox' ? 'Inbox' : (projects.find(p => p.id === pid)?.name || 'Unknown');
              if (!map.has(name)) map.set(name, []);
              map.get(name)!.push(t);
          });
          map.forEach((tasks, name) => groups.push({ name, tasks }));
          groups.sort((a,b) => a.name.localeCompare(b.name));
      }
      
      return groups;
  })();
  
  $: activeProjectName = searchQuery 
      ? "Search Results" 
      : (activeProjectId === 'today' ? "Today"
      : (activeProjectId === 'upcoming' ? "Upcoming"
      : (activeProjectId === 'inbox' || activeProjectId === null ? "Inbox"
      : projects.find(p => p.id === activeProjectId)?.name ?? "Unknown")));

  onMount(async () => {
    await loadData();
    window.addEventListener('resize', handleResize);
  });
  
  function handleResize() {
      if (window.innerWidth > 768) isSidebarOpen = true;
  }

  async function loadData() {
    loading = true;
    try {
      const [fetchedTasks, fetchedProjects, fetchedSections] = await Promise.all([
          activeAdapter.getTasks(),
          activeAdapter.getProjects(),
          activeAdapter.getSections()
      ]);
      tasks = fetchedTasks;
      projects = fetchedProjects;
      sections = fetchedSections;
    } catch (e) {
      console.error("Failed to load data", e);
    } finally {
      loading = false;
    }
  }

  import ListView from './components/Views/ListView.svelte';
  import KanbanView from './components/Views/KanbanView.svelte';
  import CalendarView from './components/Views/CalendarView.svelte';
  import UpcomingView from './components/Views/UpcomingView.svelte';
  import GroupedListView from './components/Views/GroupedListView.svelte';
  import TaskDetailModal from './components/Task/TaskDetailModal.svelte';
  import ThemeSwitcher from './components/Layout/ThemeSwitcher.svelte';
  import SettingsView from './components/Layout/SettingsView.svelte';
  import ContextMenu from './components/Task/ContextMenu.svelte';
  import { SoundService } from './services/SoundService';
  import type { ParsedInput } from './lib/SmartInput/InputParser';
  import type { Section } from './lib/types';

  async function addTask(event: CustomEvent<ParsedInput>) {
    // ... existing addTask logic ...
    // Since I'm replacing a huge chunk, I should be careful. 
    // Actually, I should use multiple chunks or smaller replace.
    // I will split this into imports and handlers.
    // This tool call is "Integrating ContextMenu and Sound in App.svelte"
    // I will just add imports here, and do handlers in next call to be safe?
    // "Instruction: Add imports, state, and handlers." -> I can try to find a safe insertion point.
    // I'll assume I can replace the imports block first.
  }
  // WAIT, I shouldn't replace existing code if I can avoid it.
  // I'll stick to replacing lines 66-73.
  // And then add state/handlers in another call.

  async function addTask(event: CustomEvent<ParsedInput>) {
    const parsed = event.detail;
    
    // Find project ID if parsed.projectId (name slug) is provided
    let targetProjectId = activeProjectId;
    if (parsed.projectId) {
        const found = projects.find(p => p.name.toLowerCase() === parsed.projectId?.toLowerCase());
        if (found) targetProjectId = found.id;
    }

    const newTask: TodoItem = {
      id: crypto.randomUUID(),
      title: parsed.title,
      isChecked: false,
      priority: parsed.priority ?? 4, // Default to 4 (Grey)
      isRecurring: !!parsed.recurrence,
      recurrenceRule: parsed.recurrence,
      dueDate: parsed.dueDate,
      kanbanOrder: 0,
      createdDate: new Date(),
      projectId: targetProjectId || undefined,
      attachments: []
    };

    tasks = [...tasks, newTask];
    await activeAdapter.saveTask(newTask);
  }

  async function updateTask(event: CustomEvent<TodoItem>) {
      const updated = event.detail;
      const index = tasks.findIndex(t => t.id === updated.id);
      if (index >= 0) {
          const original = tasks[index];
          
          // Generate History
          const history: ChangeLog[] = original.history ? [...original.history] : [];
          let changed = false;
          
          // Helper to check fields
          const checkField = (field: keyof TodoItem) => {
              if (JSON.stringify(original[field]) !== JSON.stringify(updated[field])) {
                  // Ignore history array itself to avoid recursion/noise?
                  // And ignore createdDate
                  if (field === 'history' || field === 'createdDate' || field === 'comments') return;
                  
                  history.push({
                      id: crypto.randomUUID(),
                      field: String(field),
                      oldValue: original[field],
                      newValue: updated[field],
                      timestamp: new Date(),
                      author: "User"
                  });
                  changed = true;
              }
          };
          
          Object.keys(updated).forEach(k => checkField(k as keyof TodoItem));
          
          if (changed) {
              updated.history = history;
          }

          tasks[index] = updated;
          tasks = [...tasks]; // reactivity
          await activeAdapter.saveTask(updated);
      }
  }

  function handleEditTask(event: CustomEvent<TodoItem>) {
      editingTask = event.detail;
  }
  
  async function saveTaskDetails(event: CustomEvent<TodoItem>) {
      await updateTask(event);
      editingTask = null;
  }

  async function toggleTask(event: CustomEvent<TodoItem>) {
    const task = event.detail;
    task.isChecked = !task.isChecked;
    if (task.isChecked) SoundService.playCompletion();
    tasks = tasks; // Trigger reactivity
    await activeAdapter.saveTask(task);
  }
  
  function handleContextMenu(event: CustomEvent<{ task: TodoItem, x: number, y: number }>) {
      contextMenuData = event.detail;
  }

  async function handleContextAction(event: CustomEvent<{ action: string, value: any, task: TodoItem }>) {
      const { action, value, task } = event.detail;
      
      const updated = { ...task };
      let changed = false;

      switch (action) {
          case 'setPriority':
              updated.priority = value;
              changed = true;
              break;
          case 'setDueDate':
              if (value === 'today') updated.dueDate = new Date();
              else if (value === 'tomorrow') {
                  const d = new Date(); d.setDate(d.getDate() + 1); updated.dueDate = d;
              } else if (value === 'next_week') {
                   const d = new Date(); d.setDate(d.getDate() + 7); updated.dueDate = d;
              } else if (value === null) updated.dueDate = undefined;
              changed = true;
              break;
          case 'delete':
              if (confirm(`Delete "${task.title}"?`)) {
                  await activeAdapter.deleteTask(task.id);
                  tasks = tasks.filter(t => t.id !== task.id);
                  return; // Don't save task
              }
              break;
      }
      
      if (changed) {
          await updateTask({ detail: updated } as CustomEvent);
      }
  }
  
  function toggleSidebar() {
      isSidebarOpen = !isSidebarOpen;
  }
  
  function setActiveProject(event: CustomEvent<string | null>) {
      activeProjectId = event.detail;
      if (activeProjectId === null) activeProjectId = 'inbox'; // Normalize
      searchQuery = ''; // Clear search when switching projects
      if (window.innerWidth <= 768) isSidebarOpen = false; // Close on mobile selection
  }

  function handleSearch(event: CustomEvent<string>) {
      searchQuery = event.detail;
      if (searchQuery) activeProjectId = null; // Optional: Deselect project to show "Search Results" context?
      // Actually, let's keep activeProjectId but filter overrides it.
      // But clearing activeProjectId might be better UI feedback if we had a "Search" header.
  }
</script>

<div class="app-container">
  <Sidebar 
      {projects} 
      {activeProjectId} 
      isOpen={isSidebarOpen} 
      on:select={setActiveProject}
      on:search={handleSearch}
      on:settings={() => isSettingsOpen = true}
  />
  
  <!-- Overlay for mobile when sidebar is open -->
  {#if isSidebarOpen}
      <div 
        class="overlay" 
        on:click={() => isSidebarOpen = false}
        on:keydown={(e) => e.key === 'Escape' && (isSidebarOpen = false)}
        tabindex="-1"
        role="button"
        aria-label="Close Sidebar"
      ></div>
  {/if}

  <MainView title={activeProjectName}>
      <div slot="actions" class="view-actions">
          <button 
              class="icon-btn" 
              class:active={viewMode === 'list'} 
              on:click={() => viewMode = 'list'}
              title="List View"
          >
              📄
          </button>
          <button 
              class="icon-btn" 
              class:active={viewMode === 'board'} 
              on:click={() => viewMode = 'board'}
              title="Board View"
          >
              📊
          </button>
          <button 
              class="icon-btn" 
              class:active={viewMode === 'calendar'} 
              on:click={() => viewMode = 'calendar'}
              title="Calendar View"
          >
              📅
          </button>
          
          
          <div class="divider"></div>

          <select bind:value={groupBy} class="group-select" title="Group By">
              <option value="none">Group: None</option>
              <option value="priority">Group: Priority</option>
              <option value="project">Group: Project</option>
          </select>
          
          <div class="divider"></div>
          
          <ThemeSwitcher />
      </div>

      <div slot="default" class="task-view" class:board-mode={viewMode === 'board'}>
          <button class="hamburger" on:click={toggleSidebar} aria-label="Toggle Sidebar">
              ☰
          </button>
      
          <div class="task-list">
              {#if loading}
                  <div class="loading">Loading tasks...</div>
              {:else if filteredTasks.length === 0}
                  <div class="empty-state">
                      <p>All clear! Relax and recharge.</p>
                      <img src="https://todoist.b-cdn.net/assets/images/4424eb281c3a697669ac.png" alt="Relaxing" width="200" style="opacity: 0.5">
                  </div>
              {:else}
                  {#if activeProjectId === 'upcoming'}
                      <UpcomingView 
                          tasks={filteredTasks} 
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if groupBy !== 'none' && viewMode === 'list'}
                      <GroupedListView 
                          groups={groupedTasks} 
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if viewMode === 'list'}
                      <ListView 
                          tasks={filteredTasks} 
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask} 
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if viewMode === 'board'}
                      <KanbanView 
                          tasks={filteredTasks} 
                          {sections} 
                          on:toggle={toggleTask} 
                          on:update={updateTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else}
                      <CalendarView 
                          tasks={filteredTasks} 
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {/if}
              {/if}
              
              {#if viewMode === 'list'}
                  <TaskInput on:submit={addTask} />
              {/if}
          </div>
      </div>
  </MainView>
  
  {#if editingTask}
      <TaskDetailModal 
          task={editingTask} 
          on:save={saveTaskDetails} 
          on:close={() => editingTask = null} 
      />
  {/if}
  
  {#if isSettingsOpen}
      <SettingsView on:close={() => isSettingsOpen = false} />
  {/if}

  {#if contextMenuData}
      <ContextMenu 
          x={contextMenuData.x} 
          y={contextMenuData.y} 
          task={contextMenuData.task}
          on:action={handleContextAction}
          on:close={() => contextMenuData = null}
      />
  {/if}
</div>

<style>
  .app-container {
      display: flex;
      height: 100vh;
      width: 100vw;
      overflow: hidden;
      position: relative;
  }
  
  /* Mobile Overlay */
  .overlay {
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      background: rgba(0,0,0,0.5);
      z-index: 5;
      animation: fadein 0.2s;
  }
  
  @media (min-width: 768px) {
      .overlay { display: none; }
  }
  
  @keyframes fadein {
      from { opacity: 0; }
      to { opacity: 1; }
  }
  
  .hamburger {
      position: absolute;
      top: calc(var(--safe-area-top) + 12px);
      left: 16px;
      z-index: 20;
      background: none;
      border: none;
      font-size: 24px;
      cursor: pointer;
  }
  
  @media (min-width: 768px) {
      .hamburger { display: none; }
  }
  
  .task-list {
      margin-top: var(--spacing-md);
  }
  
  .empty-state {
      text-align: center;
      padding: var(--spacing-xl);
      color: var(--color-text-secondary);
  }
  
  .loading {
      padding: var(--spacing-md);
      color: var(--color-text-secondary);
  }

  .view-actions {
      display: flex;
      gap: 8px;
      align-items: center;
  }
  
  @media print {
      .view-actions, .hamburger, .task-input-container, .fab-add, .view-actions, .icon-btn, .theme-btn { display: none !important; }
      .app-container { height: auto; overflow: visible; }
      .task-view { overflow: visible; padding: 0 !important; }
      .task-list { overflow: visible; margin: 0 !important; }
      :global(body) { overflow: visible !important; position: static !important; }
      :global(#app) { height: auto !important; overflow: visible !important; }
  }
  
  .divider {
      width: 1px;
      height: 24px;
      background: var(--color-divider);
      margin: 0 4px;
  }
  
  .icon-btn {
      background: none;
      border: none;
      font-size: 18px;
      cursor: pointer;
      opacity: 0.5;
      padding: 4px;
      border-radius: 4px;
  }
  
  .icon-btn:hover {
      background-color: var(--color-bg-hover);
      opacity: 0.8;
  }
  
  .icon-btn.active {
      opacity: 1;
      background-color: var(--color-bg-hover);
      color: var(--color-primary);
  }

  .task-view.board-mode {
      height: 100%;
      display: flex;
      flex-direction: column;
      padding: 0;
      max-width: 100%;
  }

  /* Override MainView content padding if needed */
  :global(main .content:has(.board-mode)) {
      padding: 0;
      max-width: none;
  }

  .task-view.board-mode .task-list {
      flex: 1;
      height: 100%;
      overflow: hidden; /* handled by KanbanView */
      margin-top: 0;
  }
  .group-select {
      background: none;
      border: none;
      font-size: 13px;
      color: var(--color-text-secondary);
      cursor: pointer;
      padding: 4px;
      border-radius: 4px;
  }
  .group-select:hover {
      background-color: var(--color-bg-hover);
      color: var(--color-text-primary);
  }
</style>
