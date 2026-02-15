<script lang="ts">
  import { onMount } from 'svelte';
  import { activeAdapter } from './services/Adapter';
  import { SearchIndex } from './services/SearchIndex';
  import { SoundService } from './services/SoundService';
  import type { TodoItem, Project, Section } from './lib/types';
  import type { ParsedInput } from './lib/SmartInput/InputParser';
  
  // Components
  import Sidebar from './components/Layout/Sidebar.svelte';
  import MainView from './components/Layout/MainView.svelte';
  import TaskInput from './components/Task/TaskInput.svelte';
  import ListView from './components/Views/ListView.svelte';
  import KanbanView from './components/Views/KanbanView.svelte';
  import CalendarView from './components/Views/CalendarView.svelte';
  import UpcomingView from './components/Views/UpcomingView.svelte';
  import GroupedListView from './components/Views/GroupedListView.svelte';
  import TaskDetailModal from './components/Task/TaskDetailModal.svelte';
  import ThemeSwitcher from './components/Layout/ThemeSwitcher.svelte';
  import SettingsView from './components/Layout/SettingsView.svelte';
  import ContextMenu from './components/Task/ContextMenu.svelte';

  // Svelte 5 Runes State
  let tasks = $state<TodoItem[]>([]);
  let projects = $state<Project[]>([]);
  let sections = $state<Section[]>([]);
  let activeProjectId = $state<string | null>('inbox');
  let viewMode = $state<'list' | 'board' | 'calendar'>('list');
  let isSidebarOpen = $state(window.innerWidth > 768);
  let loading = $state(true);
  let searchQuery = $state('');
  let editingTask = $state<TodoItem | null>(null);
  let isSettingsOpen = $state(false);
  let contextMenuData = $state<{ x: number, y: number, task: TodoItem } | null>(null);
  let groupBy = $state<'none' | 'priority' | 'project'>('none');
  let sortBy = $state<'kanban' | 'date' | 'priority' | 'name'>('kanban');

  // Derived State (Performance Critical)
  let filteredTasks = $derived.by(() => {
    // 1. Search Query
    if (searchQuery.trim()) {
        const foundTasks = SearchIndex.getInstance().search(searchQuery);
        return foundTasks.filter(t => !t.isChecked);
    }

    // 2. Project/View Filtering
    if (activeProjectId === 'today') {
        const today = new Date();
        return tasks.filter(t => {
            if (!t.dueDate || t.isChecked) return false;
            const d = new Date(t.dueDate);
            return d.getDate() === today.getDate() && 
                   d.getMonth() === today.getMonth() && 
                   d.getFullYear() === today.getFullYear();
        });
    }

    if (activeProjectId === 'upcoming') {
        const today = new Date();
        today.setHours(0,0,0,0);
        return tasks.filter(t => t.dueDate && new Date(t.dueDate) >= today && !t.isChecked);
    }

    if (activeProjectId === 'inbox' || !activeProjectId) {
         // Inbox = No Project
         return tasks.filter(t => (!t.projectId || t.projectId === 'inbox') && !t.isChecked);
    }

    return tasks.filter(t => t.projectId === activeProjectId && !t.isChecked);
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

  // Grouping
  let groupedTasks = $derived.by(() => {
      if (groupBy === 'none') return [];
      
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
      }
      return groups;
  });

  let activeProjectName = $derived.by(() => {
       if (searchQuery) return "Search Results";
       if (activeProjectId === 'today') return "Today";
       if (activeProjectId === 'upcoming') return "Upcoming";
       if (activeProjectId === 'inbox' || !activeProjectId) return "Inbox";
       return projects.find(p => p.id === activeProjectId)?.name ?? "Unknown";
  });

  // Side Effects
  $effect(() => {
      // Keep Search Index in sync
      SearchIndex.getInstance().updateIndex(tasks);
  });

  onMount(async () => {
    await loadData();
    window.addEventListener('resize', handleResize);
    window.addEventListener('keydown', handleGlobalKeydown);
    return () => {
        window.removeEventListener('resize', handleResize);
        window.removeEventListener('keydown', handleGlobalKeydown);
    };
  });
  
  function handleResize() {
      if (window.innerWidth > 768) isSidebarOpen = true;
  }
  
  function handleGlobalKeydown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key === 'p') {
          e.preventDefault();
      }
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

  async function addTask(event: CustomEvent<ParsedInput>) {
    const parsed = event.detail;
    let targetProjectId = activeProjectId;
    
    if (parsed.projectId) {
         const found = projects.find(p => p.name.toLowerCase() === parsed.projectId?.toLowerCase());
         if (found) targetProjectId = found.id;
    }

    const startProject = (targetProjectId === 'inbox' || targetProjectId === null || targetProjectId === 'today' || targetProjectId === 'upcoming') ? undefined : targetProjectId;

    const newTask: TodoItem = {
      id: crypto.randomUUID(),
      title: parsed.title,
      isChecked: false,
      priority: parsed.priority ?? 4,
      isRecurring: !!parsed.recurrence,
      recurrenceRule: parsed.recurrence,
      dueDate: parsed.dueDate,
      kanbanOrder: 0,
      createdDate: new Date(),
      projectId: startProject,
      attachments: [],
      updatedAt: new Date()
    };
    
    tasks = [...tasks, newTask];
    await activeAdapter.saveTask(newTask);
  }

  async function updateTask(event: CustomEvent<TodoItem>) {
      const updated = event.detail;
      const index = tasks.findIndex(t => t.id === updated.id);
      if (index >= 0) {
          tasks[index] = updated; 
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

    const idx = tasks.findIndex(t => t.id === task.id);
    if (idx !== -1) {
        tasks[idx] = task; 
        // Force reactivity for $derived if strict? 
        // Svelte 5 fine-grained reactivity should detect property change if it is a state object? 
        // tasks is $state array. Objects inside are proxies?
        // Yes, if `tasks` created via $state(), access yields proxies.
    }
    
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
          case 'setPriority': updated.priority = value; changed = true; break;
          case 'setDueDate': 
               if (value === 'today') updated.dueDate = new Date();
               else if (value === 'tomorrow') { const d = new Date(); d.setDate(d.getDate()+1); updated.dueDate = d; }
               else if (value === 'next_week') { const d = new Date(); d.setDate(d.getDate()+7); updated.dueDate = d; }
               else if (value === null) updated.dueDate = undefined;
               changed = true; 
               break;
          case 'delete':
               if (confirm(`Delete "${task.title}"?`)) {
                   await activeAdapter.deleteTask(task.id);
                   tasks = tasks.filter(t => t.id !== task.id);
                   contextMenuData = null; // Close menu
                   return;
               }
               break;
      }
      if (changed) {
          await updateTask({ detail: updated } as CustomEvent);
          contextMenuData = null; // Close menu
      }
  }

  function setActiveProject(event: CustomEvent<string | null>) {
      activeProjectId = event.detail || 'inbox';
      searchQuery = ''; 
      if (window.innerWidth <= 768) isSidebarOpen = false;
  }

  function handleSearch(event: CustomEvent<string>) {
      searchQuery = event.detail;
  }
</script>

<div class="app-container">
  <Sidebar 
      {projects} 
      {tasks}
      {activeProjectId} 
      isOpen={isSidebarOpen} 
      on:select={setActiveProject}
      on:search={handleSearch}
      on:settings={() => isSettingsOpen = true}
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

  <MainView title={activeProjectName}>
      <div slot="actions" class="view-actions titlebar-drag-region">
           <!-- No-drag for interactive elements -->
           <div class="action-group no-drag">
                <button 
                  class="icon-btn {viewMode === 'list' ? 'active' : ''}"
                  onclick={() => viewMode = 'list'}
                  title="List View"
                >📄</button>
                <button 
                  class="icon-btn {viewMode === 'board' ? 'active' : ''}" 
                  onclick={() => viewMode = 'board'}
                  title="Board View"
                >📊</button>
                <button 
                  class="icon-btn {viewMode === 'calendar' ? 'active' : ''}"
                  onclick={() => viewMode = 'calendar'}
                  title="Calendar View"
                >📅</button>
           </div>
           
           <div class="divider"></div>

           <select bind:value={groupBy} class="group-select no-drag" title="Group By">
              <option value="none">Group: None</option>
              <option value="priority">Group: Priority</option>
              <option value="project">Group: Project</option>
           </select>

           <select bind:value={sortBy} class="group-select no-drag" title="Sort By">
              <option value="kanban">Sort: Default</option>
              <option value="date">Sort: Date</option>
              <option value="priority">Sort: Priority</option>
              <option value="name">Sort: Name</option>
           </select>
           
           <div class="divider"></div>
           
           <div class="no-drag">
               <ThemeSwitcher />
           </div>
      </div>

      <div slot="default" class="task-view {viewMode === 'board' ? 'board-mode' : ''}">
          <button class="hamburger no-drag" onclick={() => isSidebarOpen = !isSidebarOpen} aria-label="Toggle Sidebar">
              ☰
          </button>
      
          <div class="task-list">
              {#if loading}
                  <div class="loading">Loading tasks...</div>
              {:else}
                  {#if viewMode === 'board'}
                      <KanbanView 
                          tasks={sortedTasks} 
                          {sections} 
                          on:toggle={toggleTask} 
                          on:update={updateTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if viewMode === 'calendar'}
                      <CalendarView 
                          tasks={sortedTasks} 
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                      />
                  {:else if filteredTasks.length === 0 && !searchQuery}
                       <div class="empty-state">
                           <p>All clear! Relax and recharge.</p>
                       </div>
                  {:else if activeProjectId === 'upcoming'}
                       <UpcomingView 
                          tasks={sortedTasks} 
                          projects={projects}
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                       />
                  {:else if groupBy !== 'none'}
                       <GroupedListView 
                          groups={groupedTasks} 
                          projects={projects}
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask}
                          on:contextmenu={handleContextMenu}
                       />
                  {:else}
                       <ListView 
                          tasks={sortedTasks} 
                          projects={projects}
                          on:toggle={toggleTask} 
                          on:edit={handleEditTask} 
                          on:contextmenu={handleContextMenu}
                       />
                  {/if}
              {/if}
              
              {#if viewMode === 'list' && !searchQuery && activeProjectId !== 'calendar'}
                  <div class="task-input-container">
                       <TaskInput on:submit={addTask} />
                  </div>
              {/if}
          </div>
      </div>
  </MainView>
  
  {#if editingTask}
      <TaskDetailModal 
          task={editingTask} 
          projects={projects}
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
          projects={projects}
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
      background-color: var(--color-bg-base);
      color: var(--color-text-primary);
  }
  
  /* Mobile Overlay */
  .overlay {
      position: fixed;
      top: 0; left: 0; right: 0; bottom: 0;
      background: rgba(0,0,0,0.5);
      z-index: 5;
  }
  @media (min-width: 768px) { .overlay { display: none; } }
  
  .hamburger {
      position: absolute;
      top: calc(var(--safe-area-top) + 8px);
      left: 16px;
      z-index: 20;
      background: none;
      border: none;
      font-size: 20px;
  }
  @media (min-width: 768px) { .hamburger { display: none; } }
  
  .task-list {
      margin-top: var(--spacing-sm);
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
      opacity: 0.6;
      border-radius: 4px;
      padding: 2px 6px;
  }
  .icon-btn.active {
      opacity: 1;
      background-color: var(--color-bg-hover);
      color: var(--color-primary);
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
      background: none;
      border: none;
      font-size: var(--font-size-sm);
      color: var(--color-text-secondary);
      cursor: pointer;
      padding: 2px;
  }
  .group-select:hover {
      color: var(--color-text-primary);
  }

  /* MacOS Drag */
  .titlebar-drag-region {
      -webkit-app-region: drag;
  }
  .no-drag {
      -webkit-app-region: no-drag;
  }
</style>
