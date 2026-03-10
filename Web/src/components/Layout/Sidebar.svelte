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
      allTags = [],
      activeProjectId = null,
      showKarmaView = false,
      showHistoryLog = false,
      isSettingsOpen = false,
      isOpen = true,
      groupBy = 'date',
      sortBy = 'kanban'
  } = $props<{
      projects: Project[],
      tasks: TodoItem[],
      projectGroups?: ProjectGroup[],
      allTags?: { tag: string, count: number }[],
      activeProjectId: string | null,
      showKarmaView?: boolean,
      showHistoryLog?: boolean,
      isSettingsOpen?: boolean,
      isOpen: boolean,
      groupBy?: 'none' | 'date' | 'priority' | 'project' | 'section',
      sortBy?: 'kanban' | 'date' | 'priority' | 'name'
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
      // Auto-close sidebar on mobile when navigating
      if (window.innerWidth <= 768) {
          dispatch('close');
      }
  }

  function toggleTagFilter(tagName: string) {
      dispatch('toggleTag', tagName);
  }

  function clearTagFilters() {
      dispatch('clearTags');
  }

  let isAddingProject = $state(false);
  let newProjectName = $state('');

  let isAddingGroup = $state(false);
  let newGroupName = $state('');

  /** Which group ID is currently being dragged over (for visual feedback) */
  let dragOverGroupId = $state<string | null>(null);

  /** Which project ID is currently being dragged over (for visual feedback) */
  let dragOverProjectId = $state<string | null>(null);

  /** Track which item is being dragged (for reordering) */
  let draggedProjectId = $state<string | null>(null);
  let draggedGroupId = $state<string | null>(null);
  let draggedTaskId = $state<string | null>(null);
  
  /** Track active tag filters */
  let activeTagIds = $state<string[]>([]);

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

  function projectTaskCount(projectId: string): number {
      const taskList = Array.isArray(tasks) ? tasks : [];
      return taskList.filter(t => t.projectId === projectId && !t.parentId && !t.isChecked).length;
  }

  function groupProgress(groupId: string): number {
      const projList = Array.isArray(projects) ? projects : [];
      const taskList = Array.isArray(tasks) ? tasks : [];
      const groupProjectIds = projList.filter(p => p.parentId === groupId).map(p => p.id);
      const groupTasks = taskList.filter(t => t.projectId && groupProjectIds.includes(t.projectId) && !t.parentId);
      if (groupTasks.length === 0) return 0;
      return (groupTasks.filter(t => t.isChecked).length / groupTasks.length) * 100;
  }

  function groupTaskCount(groupId: string): number {
      const projList = Array.isArray(projects) ? projects : [];
      const taskList = Array.isArray(tasks) ? tasks : [];
      const groupProjectIds = projList.filter(p => p.parentId === groupId).map(p => p.id);
      return taskList.filter(t => t.projectId && groupProjectIds.includes(t.projectId) && !t.parentId && !t.isChecked).length;
  }

  function handleTaskDrop(e: DragEvent, targetProjectId: string) {
      e.preventDefault();
      e.stopPropagation();
      const dataTransfer = e.dataTransfer;
      if (!dataTransfer) return;
      
      let taskId: string | null = null;

      // Try application/task-id first (tasks set this)
      taskId = dataTransfer.getData('application/task-id');
      // Fallback to text/plain
      if (!taskId) {
          taskId = dataTransfer.getData('text/plain');
      }

      console.log('[Sidebar] Task drop:', { taskId, targetProjectId });

      if (taskId) {
          dispatch('moveTaskToProject', { taskId, projectId: targetProjectId });
      }
  }

  function handleDragEnd() {
      draggedProjectId = null;
      draggedGroupId = null;
      draggedTaskId = null;
      dragOverProjectId = null;
      dragOverGroupId = null;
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

  function handleContextAction(detail: { action: 'rename' | 'delete' | 'move', type: 'project' | 'group', id: string, name: string, targetId?: string }) {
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
      } else if (detail.action === 'move' && detail.type === 'project' && detail.targetId) {
          // Move project to group
          dispatch('moveProjectToGroup', { projectId: detail.id, parentId: detail.targetId });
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
              onkeydown={(e) => {
                  if (e.key === 'Enter' && window.innerWidth <= 768) {
                      dispatch('close');
                  }
              }}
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

      {#if allTags && allTags.length > 0}
          <div class="divider"></div>

          <div class="tags-header">
              <span>Tags</span>
              {#if activeTagIds.length > 0}
                  <button class="clear-tags-btn" onclick={clearTagFilters} title="Clear tag filters">
                      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <line x1="18" y1="6" x2="6" y2="18"></line>
                          <line x1="6" y1="6" x2="18" y2="18"></line>
                      </svg>
                  </button>
              {/if}
          </div>

          <ul class="tags-list">
              {#each allTags as { tag, count }}
                  <!-- svelte-ignore a11y_click_events_have_key_events -->
                  <li
                    class:active={activeTagIds.includes(tag)}
                    onclick={() => toggleTagFilter(tag)}
                    role="button"
                    tabindex="0"
                  >
                      <span class="tag-icon">#</span>
                      <span class="label">{tag}</span>
                      <span class="count">{count}</span>
                  </li>
              {/each}
          </ul>
      {/if}

      <div class="divider"></div>
      
      <div
          class="projects-header"
          ondragover={(e) => {
              e.preventDefault();
              if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
          }}
          ondrop={(e) => handleProjectDrop(e, undefined, undefined)}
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
                draggable={group.id !== '__default__'}
                ondragstart={(e) => {
                    if (group.id !== '__default__') {
                        draggedGroupId = group.id;
                        e.dataTransfer?.setData('text/plain', group.id);
                        e.dataTransfer?.setData('application/x-group-id', group.id);
                        e.dataTransfer!.effectAllowed = 'move';
                        console.log('[Sidebar] Group drag start:', group.id);
                    }
                }}
                ondragend={() => {
                    draggedGroupId = null;
                    dragOverGroupId = null;
                }}
                ondragover={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
                    dragOverGroupId = group.id;
                    return false;
                }}
                ondragleave={() => { dragOverGroupId = null; }}
                ondrop={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    const pid = e.dataTransfer?.getData('text/plain');
                    const projId = e.dataTransfer?.getData('application/x-project-id');
                    const gid = e.dataTransfer?.getData('application/x-group-id');
                    const taskData = e.dataTransfer?.getData('application/task-id');
                    dragOverGroupId = null;
                    
                    console.log('[Sidebar] Group drop:', { pid, projId, gid, taskData, targetGroupId: group.id });
                    
                    // Ignore task drops on groups
                    if (taskData) {
                        console.log('[Sidebar] Ignoring task drop on group');
                        return;
                    }
                    
                    // Handle group reordering
                    if (gid && gid !== group.id && gid !== '__default__') {
                        console.log('[Sidebar] Dispatching reorderProjectGroup:', gid, 'before', group.id);
                        dispatch('reorderProjectGroup', { groupId: gid, beforeGroupId: group.id });
                        draggedGroupId = null;
                        return;
                    }
                    
                    // Handle project being dropped on group (move project to this group)
                    const sourceProjectId = projId || pid;
                    if (sourceProjectId) {
                        const src = projects.find(p => p.id === sourceProjectId);
                        console.log('[Sidebar] Project dropped on group:', { sourceProject: src, targetGroupId: group.id });
                        if (src && src.parentId !== group.id) {
                            console.log('[Sidebar] Dispatching moveProjectToGroup:', sourceProjectId, 'to', group.id);
                            dispatch('moveProjectToGroup', { projectId: sourceProjectId, parentId: group.id });
                        }
                        draggedProjectId = null;
                    }
                }}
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
                  {#if groupTaskCount(group.id) > 0}
                      <span class="group-count">{groupTaskCount(group.id)}</span>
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
                    class:drag-over={dragOverProjectId === project.id}
                    onclick={() => selectProject(project.id)}
                    draggable="true"
                    ondragstart={(e) => {
                        draggedProjectId = project.id;
                        e.dataTransfer?.setData('text/plain', project.id);
                        e.dataTransfer?.setData('application/x-project-id', project.id);
                        e.dataTransfer!.effectAllowed = 'move';
                        console.log('[Sidebar] Project drag start:', project.id);
                    }}
                    ondragend={() => {
                        draggedProjectId = null;
                        dragOverProjectId = null;
                    }}
                    ondragover={(e) => {
                        e.preventDefault();
                        e.stopPropagation();
                        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
                        dragOverProjectId = project.id;
                        return false;
                    }}
                    ondragleave={() => { dragOverProjectId = null; }}
                    ondrop={(e) => {
                        e.preventDefault();
                        e.stopPropagation();
                        const data = e.dataTransfer?.getData('text/plain');
                        const taskData = e.dataTransfer?.getData('application/task-id');
                        console.log('[Sidebar] Project drop:', { data, taskData, targetProjectId: project.id, targetGroupId: group.id });
                        dragOverProjectId = null;

                        // Check if this is a task being dropped
                        if (taskData) {
                            console.log('[Sidebar] Moving task to project:', taskData, project.id);
                            dispatch('moveTaskToProject', { taskId: taskData, projectId: project.id });
                        } else if (data && data !== project.id) {
                            // Project being dropped
                            const src = projects.find(p => p.id === data);
                            console.log('[Sidebar] Moving project:', { sourceProject: src, srcParentId: src?.parentId, targetGroupId: group.id });
                            if (src && src.parentId !== group.id) {
                                console.log('[Sidebar] Dispatching moveProjectToGroup');
                                dispatch('moveProjectToGroup', { projectId: data, parentId: group.id });
                            } else if (src) {
                                console.log('[Sidebar] Dispatching reorderProject');
                                dispatch('reorderProject', { projectId: data, beforeProjectId: project.id });
                            }
                        }
                        draggedProjectId = null;
                        draggedTaskId = null;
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
                      {#if projectTaskCount(project.id) > 0}
                          <span class="project-count">{projectTaskCount(project.id)}</span>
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

      <div class="sidebar-divider"></div>

      <!-- Group By & Sort By (Mobile only - shown in sidebar) -->
      <div class="mobile-group-sort">
          <select class="group-select" title="Group By" 
              value={groupBy}
              onchange={(e) => {
                  const value = (e.target as HTMLSelectElement).value as 'none' | 'date' | 'priority' | 'project' | 'section';
                  dispatch('changeGroupBy', value);
                  if (window.innerWidth <= 768) dispatch('close');
              }}>
              <option value="none">Group: None</option>
              <option value="date">Group: Date</option>
              <option value="priority">Group: Priority</option>
              <option value="project">Group: Project</option>
              <option value="section">Group: Section</option>
          </select>

          <select class="group-select" title="Sort By"
              value={sortBy}
              onchange={(e) => {
                  const value = (e.target as HTMLSelectElement).value as 'kanban' | 'date' | 'priority' | 'name';
                  dispatch('changeSortBy', value);
                  if (window.innerWidth <= 768) dispatch('close');
              }}>
              <option value="kanban">Sort: Default</option>
              <option value="date">Sort: Date</option>
              <option value="priority">Sort: Priority</option>
              <option value="name">Sort: Name</option>
          </select>
      </div>

      <div class="footer-actions">
          <button class="settings-btn" class:active={showKarmaView} onclick={() => {
              dispatch('karma');
              if (window.innerWidth <= 768) dispatch('close');
          }}>
              ✨ Karma & Activity <ShortcutHint key="G K" />
          </button>
          <button class="settings-btn" class:active={showHistoryLog} onclick={() => {
              dispatch('history');
              if (window.innerWidth <= 768) dispatch('close');
          }}>
              📜 History Log <ShortcutHint key="G H" />
          </button>
          <button class="settings-btn" class:active={isSettingsOpen} onclick={() => {
              dispatch('settings');
              if (window.innerWidth <= 768) dispatch('close');
          }}>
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
        projects={projects}
        projectGroups={projectGroups}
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
      z-index: 1100;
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

  @media (max-width: 768px) {
      .header {
          padding-left: calc(var(--spacing-md) + 48px); /* Space for hamburger button */
      }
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
      -webkit-user-select: none;
      user-select: none;
      min-height: 28px;
  }
  
  /* Safari drag support */
  li.group-header[draggable="true"],
  li.nested[draggable="true"] {
      -webkit-user-drag: element;
      cursor: grab;
  }
  
  li.group-header[draggable="true"]:active,
  li.nested[draggable="true"]:active {
      cursor: grabbing;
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

  /* Drag over state for projects */
  li.nested.drag-over {
      background-color: color-mix(in srgb, var(--color-primary) 10%, transparent);
      border-left: 3px solid var(--color-primary);
      padding-left: 17px; /* Adjust for border */
  }

  li.nested {
      padding-left: 20px;
      display: flex;
      align-items: center;
      gap: 6px;
      min-height: 28px;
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

  .project-count, .group-count {
      font-size: 11px;
      color: var(--color-text-secondary);
      background: var(--color-bg-hover);
      padding: 2px 8px;
      border-radius: 10px;
      margin-left: 6px;
      font-weight: 500;
      min-width: 20px;
      text-align: center;
      transition: all 0.15s ease;
      flex-shrink: 0;
  }

  .nested:hover .project-count,
  .group-header:hover .group-count {
      background: color-mix(in srgb, var(--color-text-secondary) 15%, transparent);
  }

  /* Ensure progress wheel is aligned */
  .group-header .circular-progress,
  .nested .circular-progress {
      flex-shrink: 0;
  }

  /* Tags section */
  .tags-header {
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

  .clear-tags-btn {
      background: none;
      border: none;
      color: var(--color-text-secondary);
      padding: 2px;
      cursor: pointer;
      display: flex;
      align-items: center;
      justify-content: center;
      border-radius: 4px;
      transition: all 0.15s;
  }

  .clear-tags-btn:hover {
      background: var(--color-bg-hover);
      color: var(--color-priority-1);
  }

  .tags-list {
      list-style: none;
      padding: 0;
      margin: 0;
  }

  .tags-list li {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 6px 8px;
      margin: 2px 0;
      border-radius: 6px;
      cursor: pointer;
      transition: all 0.15s ease;
      font-size: var(--font-size-sm);
      color: var(--color-text-primary);
      border: 1px solid transparent;
  }

  .tags-list li:hover {
      background-color: var(--color-bg-hover);
  }

  .tags-list li.active {
      background-color: color-mix(in srgb, var(--color-priority-2) 20%, transparent);
      color: var(--color-priority-2);
      border-color: color-mix(in srgb, var(--color-priority-2) 40%, transparent);
      font-weight: 500;
      box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  }

  .tag-icon {
      color: var(--color-text-secondary);
      font-size: 12px;
      font-weight: 600;
      width: 12px;
      transition: color 0.15s;
  }

  .tags-list li.active .tag-icon {
      color: var(--color-priority-2);
      font-weight: 700;
  }

  .tags-list li .label {
      flex: 1;
  }

  .tags-list li .count {
      font-size: 11px;
      color: var(--color-text-secondary);
      background: var(--color-bg-hover);
      padding: 2px 6px;
      border-radius: 10px;
      transition: all 0.15s;
      font-weight: 500;
  }

  .tags-list li.active .count {
      background: var(--color-priority-2);
      color: white;
      font-weight: 600;
      box-shadow: 0 1px 2px rgba(0, 0, 0, 0.15);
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

  .sidebar-divider {
      border-top: 1px solid var(--color-border);
      margin: var(--spacing-md) var(--spacing-sm);
  }

  .mobile-group-sort {
      display: none;
      flex-direction: column;
      gap: var(--spacing-sm);
      padding: var(--spacing-sm);
  }

  @media (max-width: 768px) {
      .mobile-group-sort {
          display: flex;
      }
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
