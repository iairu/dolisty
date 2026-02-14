<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { Project, TodoItem } from '../../lib/types';
  
  export let projects: Project[] = [];
  export let tasks: TodoItem[] = []; // Receive all tasks for counting
  export let activeProjectId: string | null = null;
  export let isOpen = true;

  $: inboxCount = tasks.filter(t => !t.projectId && !t.isChecked).length;
  $: todayCount = tasks.filter(t => {
      if (!t.dueDate || t.isChecked) return false;
      const today = new Date();
      const d = new Date(t.dueDate);
      return d.getDate() === today.getDate() && 
             d.getMonth() === today.getMonth() && 
             d.getFullYear() === today.getFullYear();
  }).length;

  const dispatch = createEventDispatcher();

  function selectProject(id: string | null) {
      dispatch('select', id);
  }
</script>

<aside class:open={isOpen}>
  <div class="header">
      <div class="user-profile">
          <span class="avatar">IA</span>
          <span class="name">My TodoList</span>
      </div>
      <div class="search-box">
          <input 
              type="text" 
              placeholder="Search" 
              on:input={(e) => dispatch('search', e.currentTarget.value)}
          />
      </div>
  </div>

  <nav>
      <ul class="section">
          <li class:active={activeProjectId === null || activeProjectId === 'inbox'} on:click={() => selectProject('inbox')}>
              <span class="icon">📥</span>
              <span class="label">Inbox</span>
              <span class="count">{inboxCount}</span>
          </li>
          <li class:active={activeProjectId === 'today'} on:click={() => selectProject('today')}>
              <span class="icon">📅</span>
              <span class="label">Today</span>
              <span class="count">{todayCount}</span>
          </li>
          <li class:active={activeProjectId === 'upcoming'} on:click={() => selectProject('upcoming')}>
              <span class="icon">🗓️</span>
              <span class="label">Upcoming</span>
          </li>
      </ul>

      <div class="projects-header">
          <span>Projects</span>
          <button class="add-btn">+</button>
      </div>

      <ul class="projects-list">
          {#each projects as project (project.id)}
              <li class:active={activeProjectId === project.id} on:click={() => selectProject(project.id)}>
                  <span class="project-dot" style="background-color: {project.color}"></span>
                  <span class="label">{project.name}</span>
              </li>
          {/each}
      </ul>
      
      <div class="footer-actions">
          <button class="settings-btn" on:click={() => dispatch('settings')}>
              ⚙️ Settings
          </button>
      </div>
  </nav>
</aside>

<style>
  aside {
      width: var(--sidebar-width);
      background-color: var(--color-bg-sidebar);
      height: 100vh;
      display: flex;
      flex-direction: column;
      border-right: 1px solid var(--color-border);
      transition: transform 0.3s ease;
      position: absolute;
      left: 0;
      top: 0;
      z-index: 10;
      padding-top: var(--safe-area-top);
      padding-bottom: var(--safe-area-bottom);
  }

  aside:not(.open) {
      transform: translateX(-100%);
  }

  @media (min-width: 768px) {
      aside {
          position: relative;
          transform: none !important;
      }
  }

  .header {
      padding: var(--spacing-md);
      display: flex;
      flex-direction: column;
      gap: var(--spacing-md);
  }

  .search-box {
      width: 100%;
  }

  .search-box input {
      width: 100%;
      padding: 6px 12px;
      border-radius: 4px;
      border: 1px solid var(--color-border);
      background: var(--color-bg-base);
      color: var(--color-text-primary);
      font-size: 13px;
  }
  
  .search-box input:focus {
      outline: none;
      border-color: var(--color-primary);
  }

  .user-profile {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
      font-weight: 600;
  }
  
  .avatar {
      width: 24px;
      height: 24px;
      background: var(--color-priority-1);
      color: white;
      border-radius: 50%;
      font-size: 10px;
      display: flex;
      align-items: center;
      justify-content: center;
  }

  nav {
      flex: 1;
      overflow-y: auto;
      padding: 0 var(--spacing-sm);
  }

  ul {
      list-style: none;
      padding: 0;
      margin: 0;
  }

  li {
      display: flex;
      align-items: center;
      padding: var(--spacing-sm) var(--spacing-sm);
      border-radius: 4px;
      cursor: pointer;
      color: var(--color-text-primary);
      gap: var(--spacing-sm);
  }

  li:hover {
      background-color: var(--color-bg-hover);
  }

  li.active {
      background-color: #ffeef0; /* Light Red tint */
      color: var(--color-primary);
  }

  :global(body.dark-mode) li.active {
       background-color: #2c1a1a;
  }

  .icon {
      width: 24px;
      text-align: center;
      font-size: 18px;
  }

  .count {
      margin-left: auto;
      font-size: 12px;
      color: var(--color-text-secondary);
  }

  .projects-header {
      padding: var(--spacing-md) var(--spacing-sm) var(--spacing-sm);
      display: flex;
      justify-content: space-between;
      color: var(--color-text-secondary);
      font-size: 12px;
      font-weight: 600;
  }

  .add-btn {
      background: none;
      border: none;
      color: inherit;
      padding: 0;
  }

  .project-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      margin-left: 7px; /* Align with icons */
      margin-right: 7px;
  }
  
  .footer-actions {
      margin-top: auto;
      padding: var(--spacing-md) var(--spacing-sm);
      border-top: 1px solid var(--color-border);
  }
  
  .settings-btn {
      width: 100%;
      background: none;
      border: none;
      text-align: left;
      padding: 8px;
      cursor: pointer;
      color: var(--color-text-secondary);
      display: flex;
      align-items: center;
      gap: 8px;
      border-radius: 4px;
  }
  
  .settings-btn:hover {
      background-color: var(--color-bg-hover);
      color: var(--color-text-primary);
  }
  
  @media print {
      aside { display: none !important; }
  }
</style>
