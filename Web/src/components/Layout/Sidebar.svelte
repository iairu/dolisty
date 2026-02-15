<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { Project, TodoItem } from '../../lib/types';
  
  const dispatch = createEventDispatcher();

  let { 
      projects = [], 
      tasks = [], 
      activeProjectId = null, 
      isOpen = true 
  } = $props<{
      projects: Project[],
      tasks: TodoItem[],
      activeProjectId: string | null,
      isOpen: boolean
  }>();

  let inboxCount = $derived(tasks.filter(t => (!t.projectId || t.projectId === 'inbox') && !t.isChecked).length);
  
  let todayCount = $derived(tasks.filter(t => {
      if (!t.dueDate || t.isChecked) return false;
      const today = new Date();
      const d = new Date(t.dueDate);
      return d.getDate() === today.getDate() && 
             d.getMonth() === today.getMonth() && 
             d.getFullYear() === today.getFullYear();
  }).length);

  function selectProject(id: string | null) {
      dispatch('select', id);
  }

  let isAddingProject = $state(false);
  let newProjectName = $state('');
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
              aria-label="Search tasks"
              oninput={(e) => dispatch('search', e.currentTarget.value)}
          />
      </div>
  </div>

  <nav>
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
      <ul class="section">
          <li 
            class:active={activeProjectId === null || activeProjectId === 'inbox'} 
            onclick={() => selectProject('inbox')}
            role="button" tabindex="0"
          >
              <span class="icon">📥</span>
              <span class="label">Inbox</span>
              {#if inboxCount > 0}
                  <span class="count">{inboxCount}</span>
              {/if}
          </li>
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
          <li 
            class:active={activeProjectId === 'today'} 
            onclick={() => selectProject('today')}
            role="button" tabindex="0"
          >
              <span class="icon">☀️</span>
              <span class="label">Today</span>
              {#if todayCount > 0}
                  <span class="count">{todayCount}</span>
              {/if}
          </li>
          
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
          <li 
            class:active={activeProjectId === 'upcoming'} 
            onclick={() => selectProject('upcoming')}
            role="button" tabindex="0"
          >
              <span class="icon">📅</span>
              <span class="label">Upcoming</span>
          </li>

          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
          <li
            class:active={activeProjectId === 'calendar'}
            onclick={() => dispatch('select', 'calendar')} 
            role="button" tabindex="0"
          >
               <span class="icon">🗓️</span>
               <span class="label">Calendar</span>
          </li>
      </ul>
      
      <div class="divider"></div>
      
      <div class="projects-header">
          <span>Projects</span>
          <button class="add-btn" aria-label="Add Project" onclick={() => { isAddingProject = true; setTimeout(() => document.getElementById('new-project-input')?.focus(), 0); }}>+</button>
      </div>
      
      <ul class="projects-list">
          {#each projects as project (project.id)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
              <li 
                class:active={activeProjectId === project.id} 
                onclick={() => selectProject(project.id)}
                role="button" tabindex="0"
              >
                  <span class="project-dot" style="background-color: {project.color}"></span>
                  <span class="label">{project.name}</span>
              </li>
          {/each}
          {#if isAddingProject}
              <li>
                  <span class="project-dot" style="background-color: #808080"></span>
                  <input 
                      id="new-project-input"
                      type="text" 
                      bind:value={newProjectName} 
                      placeholder="Project Name"
                      onkeydown={(e) => {
                          if (e.key === 'Enter') {
                              if (newProjectName.trim()) dispatch('createProject', { name: newProjectName });
                              isAddingProject = false;
                              newProjectName = '';
                          } else if (e.key === 'Escape') {
                              isAddingProject = false;
                              newProjectName = '';
                          }
                      }}
                      onblur={() => {
                          if (newProjectName.trim()) dispatch('createProject', { name: newProjectName });
                          isAddingProject = false;
                          newProjectName = '';
                      }}
                  />
              </li>
          {/if}
      </ul>
      
      <div class="footer-actions">
          <button class="settings-btn" onclick={() => dispatch('settings')}>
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
      transition: transform 0.3s cubic-bezier(0.4, 0, 0.2, 1);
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
      box-shadow: 0 0 0 2px hsla(var(--color-primary-hsl), 0.2);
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
      font-weight: bold;
  }
  
  .name {
      font-size: 14px;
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
      padding: 6px 8px;
      border-radius: 4px;
      cursor: pointer;
      color: var(--color-text-primary);
      gap: 10px;
      font-size: 14px;
      margin-bottom: 2px;
      transition: background-color 0.1s;
  }

  li:hover {
      background-color: var(--color-bg-hover);
  }

  li.active {
      background-color: hsla(var(--color-primary-hsl), 0.1);
      color: var(--color-primary);
      font-weight: 500;
  }

  .icon {
      width: 20px;
      text-align: center;
      font-size: 16px;
      opacity: 0.8;
  }

  .count {
      margin-left: auto;
      font-size: 11px;
      color: var(--color-text-secondary);
      background: rgba(0,0,0,0.05); /* very light pill */
      padding: 1px 6px;
      border-radius: 10px;
  }
  li:hover .count {
      background: rgba(0,0,0,0.1);
  }

  .projects-header {
      padding: 16px 8px 8px;
      display: flex;
      justify-content: space-between;
      color: var(--color-text-secondary);
      font-size: 11px;
      text-transform: uppercase;
      letter-spacing: 0.5px;
      font-weight: 600;
  }

  .add-btn {
      background: none;
      border: none;
      color: inherit;
      padding: 0;
      cursor: pointer;
      font-size: 16px;
      line-height: 1;
  }
  .add-btn:hover { color: var(--color-primary); }

  .project-dot {
      width: 8px;
      height: 8px;
      border-radius: 50%;
      margin: 0 6px; 
  }
  
  .projects-list {
      margin-bottom: 20px;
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
      font-size: 14px;
  }
  
  .settings-btn:hover {
      background-color: var(--color-bg-hover);
      color: var(--color-text-primary);
  }
  
  @media print {
      aside { display: none !important; }
  }
</style>
