<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { Project, TodoItem, ProjectGroup } from '../../lib/types';
  import CircularProgress from '../UI/CircularProgress.svelte';
  import ShortcutHint from '../UI/ShortcutHint.svelte';
  import SidebarContextMenu from './SidebarContextMenu.svelte';

  const dispatch = createEventDispatcher();

  let {
      projects = [],
      projectGroups = [],
      tasks = [],
      activeProjectId = null,
      showKarmaView = false,
      showHistoryLog = false,
      isSettingsOpen = false,
      isOpen = true
  } = $props<{
      projects: Project[],
      tasks: TodoItem[],
      projectGroups?: ProjectGroup[],
      activeProjectId: string | null,
      showKarmaView?: boolean,
      showHistoryLog?: boolean,
      isSettingsOpen?: boolean,
      isOpen: boolean
  }>();

  let inboxCount = $derived.by(() => (Array.isArray(tasks) ? tasks : []).filter(t => (!t.projectId || t.projectId === 'inbox') && !t.isChecked && !t.parentId).length);

  let todayCount = $derived.by(() => (Array.isArray(tasks) ? tasks : []).filter(t => {
      if (!t.dueDate || t.isChecked || t.parentId) return false;
      const todayEnd = new Date();
      todayEnd.setHours(23, 59, 59, 999);
      return new Date(t.dueDate) <= todayEnd;
  }).length);

  function selectProject(id: string | null) {
      dispatch('select', id);
  }

  let isAddingProject = $state(false);
  let newProjectName = $state('');

  let isAddingGroup = $state(false);
  let newGroupName = $state('');

  /** Which group ID is currently being dragged over (for visual feedback) */
  let dragOverGroupId = $state<string | null>(null);

  /** Which project ID is currently being dragged over (for visual feedback) */
  let dragOverProjectId = $state<string | null>(null);

  // Fixed sidebar width - no resizing
  const sidebarWidth = 280;

  // Context Menu and Renaming State
  let contextMenu = $state<{ x: number, y: number, type: 'project' | 'group', id: string, name: string } | null>(null);
  let renamingId = $state<string | null>(null);
  let renamingValue = $state('');

  /** The implicit default group — created on first load if none exists */
  const DEFAULT_GROUP_ID = '__default__';

  onMount(() => {
      const handleAddProject = () => { isAddingProject = true; setTimeout(() => document.getElementById('new-project-input')?.focus(), 0); };
      const handleAddGroup = () => { isAddingGroup = true; setTimeout(() => document.getElementById('new-group-input')?.focus(), 0); };

      window.addEventListener('triggerAddProject', handleAddProject);
      window.addEventListener('triggerAddGroup', handleAddGroup);

      return () => {
          window.removeEventListener('triggerAddProject', handleAddProject);
          window.removeEventListener('triggerAddGroup', handleAddGroup);
      };
  });

  // Derived groups
  let groups = $derived.by(() => {
      const gList = Array.isArray(projectGroups) ? [...projectGroups] : [];

      // Deduplicate by ID and Name as a safeguard
      const unique = gList.reduce((acc, current) => {
          const isDuplicate = acc.find(g => g.id === current.id || g.name === current.name);
          if (!isDuplicate) acc.push(current);
          return acc;
      }, [] as ProjectGroup[]);

      return unique.sort((a,b) => a.sortOrder - b.sortOrder);
  });

  // Projects in a specific group — ungrouped projects show under the first/default group
  function projectsInGroup(groupId: string): Project[] {
      const projList = Array.isArray(projects) ? projects : [];
      const inGroup = projList.filter(p => p.parentId === groupId && p.id !== 'inbox' && p.name.toLowerCase() !== 'inbox');
      // If this is the first group, also include ungrouped projects
      if (groups.length > 0 && groups[0].id === groupId) {
          const ungrouped = projList.filter(p => !p.parentId && p.id !== 'inbox' && p.name.toLowerCase() !== 'inbox');
          return [...inGroup, ...ungrouped];
      }
      return inGroup;
  }

  // Project progress helpers
  function projectProgress(projectId: string): number {
      const taskList = Array.isArray(tasks) ? tasks : [];
      const projectTasks = taskList.filter(t => t.projectId === projectId && !t.parentId);
      if (projectTasks.length === 0) return 0;
      return (projectTasks.filter(t => t.isChecked).length / projectTasks.length) * 100;
  }

  function groupProgress(groupId: string): number {
      const projList = Array.isArray(projects) ? projects : [];
      const taskList = Array.isArray(tasks) ? tasks : [];
      const groupProjectIds = projList.filter(p => p.parentId === groupId).map(p => p.id);
      const groupTasks = taskList.filter(t => t.projectId && groupProjectIds.includes(t.projectId) && !t.parentId);
      if (groupTasks.length === 0) return 0;
      return (groupTasks.filter(t => t.isChecked).length / groupTasks.length) * 100;
  }

  function handleProjectDragOver(e: DragEvent, groupId: string) {
      e.preventDefault();
      e.stopPropagation();
      // Set drop effect for better Safari/WebKit compatibility
      if (e.dataTransfer) {
          e.dataTransfer.dropEffect = 'move';
      }
      dragOverGroupId = groupId;
  }

  function handleProjectDrop(e: DragEvent, targetGroupId?: string) {
      e.preventDefault();
      e.stopPropagation();
      dragOverGroupId = null;
      // Try multiple data types for better compatibility
      const dataTransfer = e.dataTransfer;
      let projectId: string | null = null;
      
      if (dataTransfer) {
          // Try standard type first
          projectId = dataTransfer.getData('text/project-id');
          // Fallback to plain text if standard type doesn't work
          if (!projectId) {
              projectId = dataTransfer.getData('text/plain');
          }
          // Clear drag data
          dataTransfer.clearData();
      }
      
      if (projectId) {
          dispatch('moveProjectToGroup', { projectId, parentId: targetGroupId });
      }
  }

  function handleTaskDrop(e: DragEvent, targetProjectId: string) {
      e.preventDefault();
      e.stopPropagation();
      const dataTransfer = e.dataTransfer;
      let taskId: string | null = null;
      
      if (dataTransfer) {
          // Try multiple data types for compatibility
          taskId = dataTransfer.getData('text/plain');
          if (!taskId) {
              taskId = dataTransfer.getData('application/task-id');
          }
          dataTransfer.clearData();
      }
      
      if (taskId) {
          dispatch('moveTaskToProject', { taskId, projectId: targetProjectId });
      }
  }

  function handleContextMenu(e: MouseEvent, type: 'project' | 'group', item: Project | ProjectGroup) {
      e.preventDefault();
      e.stopPropagation();
      contextMenu = {
          x: e.clientX,
          y: e.clientY,
          type,
          id: item.id,
          name: item.name
      };
  }

  function handleContextAction(detail: { action: 'rename' | 'delete', type: 'project' | 'group', id: string, name: string }) {
      if (detail.action === 'rename') {
          renamingId = detail.id;
          renamingValue = detail.name;
          setTimeout(() => document.getElementById('rename-input')?.focus(), 0);
      } else if (detail.action === 'delete') {
          if (detail.type === 'project') {
              dispatch('deleteProject', { id: detail.id, name: detail.name });
          } else {
              dispatch('deleteProjectGroup', { id: detail.id, name: detail.name });
          }
      }
  }

  function submitRename() {
      if (!renamingId) return;
      const newName = renamingValue.trim();
      if (newName) {
          const isGroup = projectGroups.some(g => g.id === renamingId);
          const isProject = projects.some(p => p.id === renamingId);
          
          if (isGroup) {
              dispatch('renameProjectGroup', { id: renamingId, name: newName });
          } else if (isProject) {
              dispatch('renameProject', { id: renamingId, name: newName });
          }
      }
      renamingId = null;
      renamingValue = '';
  }

</script>

<aside class:open={isOpen} style="width: {sidebarWidth}px">
  <div class="header">
      <div class="user-profile">
          <img src="assets/logo.png" alt="2dolisty Logo" class="avatar-img" />
          <span class="name">2dolisty</span>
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
            class:active={!showKarmaView && !showHistoryLog && !isSettingsOpen && (activeProjectId === null || activeProjectId === 'inbox')}
            class:drag-over={dragOverProjectId === 'inbox'}
            onclick={() => selectProject('inbox')}
            ondragover={(e) => {
                e.preventDefault();
                if (e.dataTransfer) {
                    e.dataTransfer.dropEffect = 'move';
                    dragOverProjectId = 'inbox';
                }
            }}
            ondragleave={() => dragOverProjectId = null}
            ondrop={(e) => {
                dragOverProjectId = null;
                handleTaskDrop(e, 'inbox');
            }}
            role="button" tabindex="0"
          >
              <span class="icon" style="color: var(--color-priority-3)">📥</span>
              <span class="label">Inbox</span>
              <ShortcutHint key="G I" />
              {#if inboxCount > 0}
                  <span class="count">{inboxCount}</span>
              {/if}
          </li>
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
          <li
            class:active={!showKarmaView && !showHistoryLog && !isSettingsOpen && activeProjectId === 'today'}
            class:drag-over={dragOverProjectId === 'today'}
            onclick={() => selectProject('today')}
            ondragover={(e) => {
                e.preventDefault();
                if (e.dataTransfer) {
                    e.dataTransfer.dropEffect = 'move';
                    dragOverProjectId = 'today';
                }
            }}
            ondragleave={() => dragOverProjectId = null}
            ondrop={(e) => {
                dragOverProjectId = null;
                handleTaskDrop(e, 'today');
            }}
            role="button" tabindex="0"
          >
              <span class="icon" style="color: var(--color-priority-2)">☀️</span>
              <span class="label">Today</span>
              <ShortcutHint key="G T" />
              {#if todayCount > 0}
                  <span class="count">{todayCount}</span>
              {/if}
          </li>

          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
          <li
            class:active={!showKarmaView && !showHistoryLog && !isSettingsOpen && activeProjectId === 'upcoming'}
            class:drag-over={dragOverProjectId === 'upcoming'}
            onclick={() => selectProject('upcoming')}
            ondragover={(e) => {
                e.preventDefault();
                if (e.dataTransfer) {
                    e.dataTransfer.dropEffect = 'move';
                    dragOverProjectId = 'upcoming';
                }
            }}
            ondragleave={() => dragOverProjectId = null}
            ondrop={(e) => {
                dragOverProjectId = null;
                handleTaskDrop(e, 'upcoming');
            }}
            role="button" tabindex="0"
          >
              <span class="icon" style="color: var(--color-priority-1)">📅</span>
              <span class="label">Upcoming</span>
              <ShortcutHint key="G U" />
          </li>

      </ul>
      
      <div class="divider"></div>
      
      <div
          class="projects-header"
          ondragover={(e) => {
              e.preventDefault();
              if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
          }}
          ondrop={(e) => handleProjectDrop(e, undefined)}
      >
          <span>Projects</span>
          <div class="header-actions">
              <button class="add-btn" aria-label="Add Group" title="Add Project Group" onclick={() => { isAddingGroup = true; setTimeout(() => document.getElementById('new-group-input')?.focus(), 0); }}>📁+ <ShortcutHint key="C G" /></button>
              <button class="add-btn" aria-label="Add Project" title="Add Project" onclick={() => { isAddingProject = true; setTimeout(() => document.getElementById('new-project-input')?.focus(), 0); }}>+ <ShortcutHint key="C P" /></button>
          </div>
      </div>
      
      <ul class="projects-list">
          {#each groups as group}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <li
                class="group-header"
                class:drag-over={dragOverGroupId === group.id}
                ondragover={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
                }}
                ondragleave={() => dragOverGroupId = null}
                ondrop={(e) => handleProjectDrop(e, group.id)}
                oncontextmenu={(e) => handleContextMenu(e, 'group', group)}
                role="group"
                aria-label={group.name}
              >
                  <span class="group-drop-hint">↓</span>
                  {#if renamingId === group.id}
                      <input 
                          id="rename-input"
                          type="text" 
                          bind:value={renamingValue} 
                          class="inline-input"
                          onkeydown={(e) => {
                              if (e.key === 'Enter') submitRename();
                              else if (e.key === 'Escape') renamingId = null;
                          }}
                          onblur={submitRename}
                      />
                  {:else}
                      <span class="label" style="flex:1">{group.name}</span>
                  {/if}
                  <CircularProgress progress={groupProgress(group.id)} size={14} strokeWidth={2} />
                  {#if group.id !== '__default__'}
                      <!-- svelte-ignore a11y_click_events_have_key_events -->
                      <button 
                          class="plain-btn delete-btn"
                          title="Delete group"
                          onclick={(e) => { e.stopPropagation(); dispatch('deleteProjectGroup', { id: group.id, name: group.name }); }}
                      >×</button>
                  {/if}
              </li>
              {#each projectsInGroup(group.id) as project (project.id)}
                  <!-- svelte-ignore a11y_click_events_have_key_events -->
                  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
                  <!-- svelte-ignore a11y_no_static_element_interactions -->
                  <li
                    class="nested {!showKarmaView && !isSettingsOpen && activeProjectId === project.id ? 'active' : ''}"
                    onclick={() => selectProject(project.id)}
                    ondragover={(e) => {
                        e.preventDefault();
                        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
                    }}
                    ondrop={(e) => handleTaskDrop(e, project.id)}
                    draggable="true"
                    ondragstart={(e) => {
                        const dt = e.dataTransfer;
                        if (dt) {
                            // Set multiple data types for better compatibility
                            dt.setData('text/project-id', project.id);
                            dt.setData('text/plain', project.id);
                            // Set drag effect
                            dt.effectAllowed = 'move';
                            // Set drag image for better visual feedback
                            const dragEl = e.currentTarget as HTMLElement;
                            const rect = dragEl.getBoundingClientRect();
                            const canvas = document.createElement('canvas');
                            canvas.width = rect.width;
                            canvas.height = rect.height;
                            const ctx = canvas.getContext('2d');
                            if (ctx) {
                                ctx.fillStyle = getComputedStyle(dragEl).backgroundColor;
                                ctx.fillRect(0, 0, canvas.width, canvas.height);
                                ctx.fillStyle = getComputedStyle(dragEl).color;
                                ctx.font = '12px sans-serif';
                                ctx.fillText(project.name.substring(0, 20), 8, 18);
                            }
                            dt.setDragImage(canvas, 10, 10);
                        }
                    }}
                    oncontextmenu={(e) => handleContextMenu(e, 'project', project)}
                    role="button" tabindex="0"
                  >
                      <span class="project-dot" style="background-color: {project.color}"></span>
                      {#if renamingId === project.id}
                          <input 
                              id="rename-input"
                              type="text" 
                              bind:value={renamingValue} 
                              class="inline-input"
                              onkeydown={(e) => {
                                  if (e.key === 'Enter') submitRename();
                                  else if (e.key === 'Escape') renamingId = null;
                              }}
                              onblur={submitRename}
                          />
                      {:else}
                          <span class="label" style="flex: 1">{project.name}</span>
                      {/if}
                      <CircularProgress progress={projectProgress(project.id)} size={14} strokeWidth={2} />
                      {#if project.id !== 'inbox'}
                          <!-- svelte-ignore a11y_click_events_have_key_events -->
                          <button
                              class="plain-btn delete-btn"
                              title="Delete project"
                              onclick={(e) => { e.stopPropagation(); dispatch('deleteProject', { id: project.id, name: project.name }); }}
                          >×</button>
                      {/if}
                  </li>
              {/each}
          {/each}

          {#if isAddingProject}
              <li>
                  <span class="project-dot" style="background-color: #808080"></span>
                  <input 
                      id="new-project-input"
                      type="text" 
                      bind:value={newProjectName} 
                      placeholder="Name"
                      class="inline-input"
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
          {#if isAddingGroup}
              <li class="group-header-input">
                  <input 
                      id="new-group-input"
                      type="text" 
                      bind:value={newGroupName} 
                      placeholder="Group Name"
                      class="inline-input"
                      onkeydown={(e) => {
                          if (e.key === 'Enter') {
                              if (newGroupName.trim()) dispatch('createProjectGroup', { name: newGroupName });
                              isAddingGroup = false;
                              newGroupName = '';
                          } else if (e.key === 'Escape') {
                              isAddingGroup = false;
                              newGroupName = '';
                          }
                      }}
                      onblur={() => {
                          if (newGroupName.trim()) dispatch('createProjectGroup', { name: newGroupName });
                          isAddingGroup = false;
                          newGroupName = '';
                      }}
                  />
              </li>
          {/if}
      </ul>
      
      <div class="footer-actions">
          <button class="settings-btn" class:active={showKarmaView} onclick={() => dispatch('karma')}>
              ✨ Karma & Activity <ShortcutHint key="G K" />
          </button>
          <button class="settings-btn" class:active={showHistoryLog} onclick={() => dispatch('history')}>
              📜 History Log <ShortcutHint key="G H" />
          </button>
          <button class="settings-btn" class:active={isSettingsOpen} onclick={() => dispatch('settings')}>
              ⚙️ Settings <ShortcutHint key="," />
          </button>
      </div>
  </nav>

</aside>

{#if contextMenu}
    <SidebarContextMenu 
        x={contextMenu.x} 
        y={contextMenu.y} 
        type={contextMenu.type}
        id={contextMenu.id}
        name={contextMenu.name}
        onaction={(e) => handleContextAction(e)}
        onclose={() => contextMenu = null}
    />
{/if}

<style>
  aside {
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
      flex-shrink: 0;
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
      padding: 3px 12px;
      border-radius: 6px;
      border: 1px solid var(--color-border);
      background: var(--color-bg-base);
      color: var(--color-text-primary);
      font-size: var(--font-size-base);
      transition: border-color 0.2s, background-color 0.2s;
  }
  
  :root[data-compact="true"] .search-box input {
      padding: 4px;
  }
  
  .search-box input:focus {
      outline: 2px solid var(--color-primary);
      outline-offset: 0;
      background-color: var(--color-bg-base);
  }

  .user-profile {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
      font-weight: 600;
  }
  
  .avatar-img {
      width: 24px;
      height: 24px;
      border-radius: 4px; /* match the new squarer UI */
      object-fit: contain;
  }
  
  .name {
      font-size: var(--font-size-base);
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
      padding: 3px 8px;
      border-radius: 4px;
      cursor: pointer;
      color: var(--color-text-primary);
      gap: 10px;
      font-size: var(--font-size-base);
      margin-bottom: 2px;
      border: 1px solid transparent;
      transition: background-color 0.15s, box-shadow 0.15s, border-color 0.15s, border-width 0.15s;
  }

  :root[data-theme="retro98"] li {
      border-width: 2px;
  }

  li:hover {
      background-color: var(--color-bg-hover);
  }

  :root[data-theme="retro98"] li:hover {
      border-style: dotted;
      border-color: #808080;
      background-color: transparent;
  }

  :root[data-theme="retro98"] li.active {
      background: linear-gradient(90deg, #000080, #1084d0);
      border: 2px outset #ffffff;
  }

  :root[data-theme="retro98"] li.active .shortcut-hint,
  :root[data-theme="retro98"] li.active .count {
      color: white !important;
  }

  .shortcut-hint {
      font-size: 10px;
      color: var(--color-text-secondary);
      background: var(--color-bg-hover);
      padding: 1px 4px;
      border-radius: 3px;
      border: 1px solid var(--color-border);
      opacity: 0.6;
      margin-left: 4px;
      font-family: var(--font-family-system);
      font-weight: 500;
      white-space: nowrap;
  }

  li:hover .shortcut-hint, .settings-btn:hover .shortcut-hint {
      opacity: 1;
  }

  li.active {
      background-color: var(--color-bg-active);
      color: var(--color-text-active);
      font-weight: 500;
      border-color: transparent;
  }

  li.group-header {
      font-size: var(--font-size-xs);
      color: var(--color-text-secondary);
      text-transform: uppercase;
      letter-spacing: 0.5px;
      font-weight: 600;
      padding-top: 12px;
      padding-bottom: 4px;
      cursor: default;
      border-radius: 6px;
      border: 1px dashed transparent;
      border-top: 1px solid var(--color-border);
      transition: border-color 0.15s, background-color 0.15s;
      display: flex;
      align-items: center;
      gap: 6px;
  }
  
  li.group-header:hover { background-color: transparent; }

  li.group-header.drag-over {
      border-color: var(--color-primary);
      background-color: color-mix(in srgb, var(--color-primary) 8%, transparent);
      color: var(--color-primary);
  }

  .group-drop-hint {
      font-size: 10px;
      opacity: 0;
      transition: opacity 0.15s;
      color: var(--color-primary);
  }

  li.group-header.drag-over .group-drop-hint {
      opacity: 1;
  }

  /* Drag over state for special items (inbox, today, upcoming) */
  li.drag-over {
      background-color: color-mix(in srgb, var(--color-primary) 8%, transparent);
      border-left: 3px solid var(--color-primary);
      padding-left: 9px; /* Adjust for border */
  }

  li.nested {
      padding-left: 20px;
  }

  .icon {
      width: 20px;
      text-align: center;
      font-size: 16px;
      opacity: 0.9;
  }

  .count {
      margin-left: auto;
      font-size: 11px;
      color: var(--color-text-secondary);
  }

  .projects-header {
      padding: 16px 8px 8px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      color: var(--color-text-secondary);
      font-size: var(--font-size-xs);
      text-transform: uppercase;
      letter-spacing: 0.5px;
      font-weight: 600;
  }

  .header-actions {
      display: flex;
      gap: 12px;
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
  .add-btn:hover { color: var(--color-text-primary); }

  /* Delete (×) button — hidden until row hovered */
  .delete-btn {
      opacity: 0;
      font-size: 14px;
      line-height: 1;
      width: 18px;
      height: 18px;
      display: flex;
      align-items: center;
      justify-content: center;
      color: var(--color-text-secondary);
      border-radius: 3px;
      flex-shrink: 0;
      transition: opacity 0.15s, color 0.15s, background-color 0.15s;
  }
  li:hover .delete-btn,
  li.group-header:hover .delete-btn { opacity: 1; }
  .delete-btn:hover { color: var(--color-priority-1) !important; background: color-mix(in srgb, var(--color-priority-1) 12%, transparent) !important; }

  .project-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      margin: 0 4px; 
  }
  
  .inline-input {
       border: var(--button-border);
       border-radius: var(--button-radius);
       background: var(--color-bg-base);
       outline: none;
       font-size: var(--font-size-base);
       color: var(--color-text-primary);
       width: 100%;
       padding: 4px 8px;
       transition: border-color 0.2s;
   }
   .inline-input:focus {
       border-color: var(--color-primary);
   }
   :root[data-theme="retro98"] .inline-input {
       border: var(--border-inset);
       background: white;
   }

  .projects-list {
      margin-bottom: 20px;
  }
  
  .footer-actions {
      margin-top: auto;
      padding: var(--spacing-md) var(--spacing-xs);
      border-top: 1px solid var(--color-border);
  }
  
  .settings-btn {
       width: 100%;
       background: none;
       border: 1px solid transparent;
       text-align: left;
       padding: 8px;
       cursor: pointer;
       color: var(--color-text-secondary);
       display: flex;
       align-items: center;
       gap: 8px;
       border-radius: var(--button-radius);
       font-size: var(--font-size-base);
       transition: background-color 0.15s, color 0.15s, border-color 0.15s, border-width 0.15s;
   }

   :root[data-theme="retro98"] .settings-btn {
       border-width: 2px;
   }
   
   .settings-btn:hover {
       background-color: var(--color-bg-hover);
       color: var(--color-text-primary);
   }
   :root[data-theme="retro98"] .settings-btn:hover {
       border: var(--border-inset);
       background-color: var(--color-bg-sidebar);
   }
   
   .settings-btn.active {
       background-color: var(--color-bg-active);
       color: var(--color-text-active);
       font-weight: 500;
   }
   :root[data-theme="retro98"] .settings-btn.active {
       background: linear-gradient(90deg, #000080, #1084d0);
       border: 2px outset #ffffff;
       color: white;
   }
  
  @media print {
      aside { display: none !important; }
  }
</style>
