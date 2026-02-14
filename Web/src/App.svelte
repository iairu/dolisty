<script lang="ts">
  import { onMount } from 'svelte';
  import { activeAdapter } from './services/Adapter';
  import type { TodoItem, Project } from './lib/types';
  
  // Components
  import Sidebar from './components/Layout/Sidebar.svelte';
  import MainView from './components/Layout/MainView.svelte';
  import TaskItem from './components/Task/TaskItem.svelte';
  import TaskInput from './components/Task/TaskInput.svelte';

  // State
  let tasks: TodoItem[] = [];
  let projects: Project[] = [];
  let sections: Section[] = [];
  let activeProjectId: string | null = null;
  let viewMode: 'list' | 'board' | 'calendar' = 'list';
  let isSidebarOpen = window.innerWidth > 768; // Default open on desktop
  let loading = true;
  let searchQuery = '';
  let editingTask: TodoItem | null = null;

  $: filteredTasks = tasks.filter(t => {
      if (searchQuery) {
          const q = searchQuery.toLowerCase();
          return t.title.toLowerCase().includes(q) || (t.notes && t.notes.toLowerCase().includes(q));
      }
      if (activeProjectId === null) return !t.isChecked; // Inbox/Active
      return t.projectId === activeProjectId && !t.isChecked;
  });
  
  $: activeProjectName = searchQuery 
      ? "Search Results" 
      : (activeProjectId 
          ? projects.find(p => p.id === activeProjectId)?.name ?? "Unknown" 
          : "Inbox");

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
  import TaskDetailModal from './components/Task/TaskDetailModal.svelte';
  import ThemeSwitcher from './components/Layout/ThemeSwitcher.svelte';
  import type { ParsedInput } from './lib/SmartInput/InputParser';
  import type { Section } from './lib/types';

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
    tasks = tasks; // Trigger reactivity
    await activeAdapter.saveTask(task);
  }
  
  function toggleSidebar() {
      isSidebarOpen = !isSidebarOpen;
  }
  
  function setActiveProject(event: CustomEvent<string | null>) {
      activeProjectId = event.detail;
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
                  {#if viewMode === 'list'}
                      <ListView tasks={filteredTasks} on:toggle={toggleTask} on:edit={handleEditTask} />
                  {:else if viewMode === 'board'}
                      <KanbanView 
                          tasks={filteredTasks} 
                          {sections} 
                          on:toggle={toggleTask} 
                          on:update={updateTask}
                          on:edit={handleEditTask}
                      />
                  {:else}
                      <CalendarView 
                          tasks={filteredTasks} 
                          on:toggle={toggleTask}
                          on:edit={handleEditTask}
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
</style>
