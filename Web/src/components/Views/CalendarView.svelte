<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  const dispatch = createEventDispatcher();
  
  let { tasks = [] } = $props<{ tasks: TodoItem[] }>();
  
  let currentDate = $state(new Date());
  let viewMode = $state<'month' | 'week'>('month');
  let firstDayOfWeek = $state<'monday' | 'sunday'>('monday');
  
  onMount(() => {
      // Load saved first day of week preference
      const stored = localStorage.getItem('firstDayOfWeek');
      if (stored === 'sunday' || stored === 'monday') {
          firstDayOfWeek = stored;
      }
      
      // Listen for setting changes (no refresh needed)
      const handleSettingChanged = (e: any) => {
          if (e.detail.key === 'firstDayOfWeek') {
              firstDayOfWeek = e.detail.value;
          }
      };
      
      window.addEventListener('settingChanged', handleSettingChanged);
      
      return () => {
          window.removeEventListener('settingChanged', handleSettingChanged);
      };
  });

  // Derived: Calendar Grid for Month View
  let calendarGrid = $derived.by(() => {
      const year = currentDate.getFullYear();
      const month = currentDate.getMonth();
      
      const firstDayOfMonth = new Date(year, month, 1);
      const lastDayOfMonth = new Date(year, month + 1, 0);
      
      let startDay = firstDayOfMonth.getDay(); // 0=Sunday
      
      // Adjust for first day of week preference
      if (firstDayOfWeek === 'monday') {
          // Monday start: Sunday(0) becomes 6, Monday(1) becomes 0, etc.
          startDay = (startDay + 6) % 7;
      }
      
      const endDay = lastDayOfMonth.getDate();
      
      const days: { date: Date | null, tasks: TodoItem[], isToday: boolean }[] = [];
      
      // Padding for previous month
      for (let i = 0; i < startDay; i++) {
          days.push({ date: null, tasks: [], isToday: false });
      }
      
      for (let i = 1; i <= endDay; i++) {
          const d = new Date(year, month, i);
          const dayTasks = tasks.filter(t => {
              if (!t.dueDate) return false;
              const td = new Date(t.dueDate);
              return td.getDate() === i && td.getMonth() === month && td.getFullYear() === year;
          });
          const isToday = new Date().toDateString() === d.toDateString();
          days.push({ date: d, tasks: dayTasks, isToday });
      }
      
      return days;
  });
  
  // Derived: Week View
  let weekGrid = $derived.by(() => {
      const year = currentDate.getFullYear();
      const month = currentDate.getMonth();
      const date = currentDate.getDate();
      
      // Get the start of the week (Sunday or Monday)
      const currentDay = new Date(year, month, date);
      let dayOfWeek = currentDay.getDay();
      
      if (firstDayOfWeek === 'monday') {
          // Monday start: Sunday(0) becomes 6
          dayOfWeek = (dayOfWeek + 6) % 7;
      }
      
      const weekStart = new Date(currentDay);
      weekStart.setDate(currentDay.getDate() - dayOfWeek);
      
      const days: { date: Date, tasks: TodoItem[], isToday: boolean }[] = [];
      
      for (let i = 0; i < 7; i++) {
          const d = new Date(weekStart);
          d.setDate(weekStart.getDate() + i);
          
          const dayTasks = tasks.filter(t => {
              if (!t.dueDate) return false;
              const td = new Date(t.dueDate);
              return td.getDate() === d.getDate() && 
                     td.getMonth() === d.getMonth() && 
                     td.getFullYear() === d.getFullYear();
          });
          
          const isToday = new Date().toDateString() === d.toDateString();
          days.push({ date: d, tasks: dayTasks, isToday });
      }
      
      return days;
  });
  
  function prevPeriod() {
      if (viewMode === 'week') {
          currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth(), currentDate.getDate() - 7);
      } else {
          currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() - 1, 1);
      }
  }
  
  function nextPeriod() {
      if (viewMode === 'week') {
          currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth(), currentDate.getDate() + 7);
      } else {
          currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() + 1, 1);
      }
  }
  
  function goToday() {
      currentDate = new Date();
  }
  
  function toggleView() {
      viewMode = viewMode === 'month' ? 'week' : 'month';
  }
  
  const monthNames = ["January","February","March","April","May","June","July","August","September","October","November","December"];
  
  let weekDays = $derived(firstDayOfWeek === 'monday' 
      ? ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
      : ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]);
</script>

<div class="calendar-view">
    <div class="cal-header">
        <div class="nav-group">
            <button class="nav-btn" onclick={prevPeriod}>&lt;</button>
            <span class="month-label">
                {#if viewMode === 'month'}
                    {monthNames[currentDate.getMonth()]} {currentDate.getFullYear()}
                {:else}
                    Week of {weekGrid[0].date.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}
                {/if}
            </span>
            <button class="nav-btn" onclick={nextPeriod}>&gt;</button>
        </div>
        <div class="action-group">
            <button class="view-toggle" onclick={toggleView}>
                {viewMode === 'month' ? '📅 Week' : '📆 Month'}
            </button>
            <button class="today-btn" onclick={goToday}>Today</button>
        </div>
    </div>
    
    <div class="cal-grid">
        {#each weekDays as day}
            <div class="day-header">{day}</div>
        {/each}
        
        {#if viewMode === 'week'}
            {#each weekGrid as cell}
                <div class="day-cell" class:today={cell.isToday}>
                    <div class="day-number">{cell.date.getDate()}</div>
                    <div class="day-tasks">
                        {#each cell.tasks as task}
                            <!-- svelte-ignore a11y_click_events_have_key_events -->
                            <div 
                                class="cal-task priority-{task.priority}" 
                                role="button"
                                tabindex="0"
                                onclick={(e) => { e.stopPropagation(); dispatch('edit', task); }}
                                oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
                                class:completed={task.isChecked}
                            >
                                {task.title}
                            </div>
                        {/each}
                    </div>
                </div>
            {/each}
        {:else}
            {#each calendarGrid as cell}
                <div class="day-cell" class:today={cell.isToday} class:empty={!cell.date}>
                    {#if cell.date}
                        <div class="day-number">{cell.date.getDate()}</div>
                        <div class="day-tasks">
                            {#each cell.tasks as task}
                                <!-- svelte-ignore a11y_click_events_have_key_events -->
                                <div 
                                    class="cal-task priority-{task.priority}" 
                                    role="button"
                                    tabindex="0"
                                    onclick={(e) => { e.stopPropagation(); dispatch('edit', task); }}
                                    oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
                                    class:completed={task.isChecked}
                                >
                                    {task.title}
                                </div>
                            {/each}
                        </div>
                    {/if}
                </div>
            {/each}
        {/if}
    </div>
</div>

<style>
    .calendar-view {
        flex: 1;
        display: flex;
        flex-direction: column;
        padding: 0 var(--spacing-md);
        height: 100%;
        overflow: hidden;
    }
    
    .cal-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: var(--spacing-sm) 0;
    }
    
    .nav-group {
        display: flex;
        align-items: center;
        gap: var(--spacing-md);
    }
    
    .month-label {
        font-weight: 600;
        font-size: 16px;
        min-width: 140px;
        text-align: center;
    }
    
    .action-group {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
    }
    
    .view-toggle {
        background: var(--button-bg);
        border: var(--button-border);
        border-radius: var(--button-radius);
        padding: 4px 12px;
        cursor: pointer;
        color: var(--button-text);
        transition: all 0.2s;
        font-weight: 500;
        font-size: var(--font-size-sm);
    }
    .view-toggle:hover {
        opacity: 0.9;
        background: var(--color-bg-hover);
    }
    
    .nav-btn, .today-btn {
        background: var(--button-bg);
        border: var(--button-border);
        border-radius: var(--button-radius);
        padding: 4px 12px;
        cursor: pointer;
        color: var(--button-text);
        transition: all 0.2s;
        font-weight: 500;
        font-size: var(--font-size-sm);
    }
    .nav-btn:hover, .today-btn:hover {
        opacity: 0.9;
        background: var(--color-bg-hover);
    }
    :root[data-theme="retro98"] .nav-btn,
    :root[data-theme="retro98"] .today-btn {
        border: var(--border-outset);
        background: #c0c0c0;
        color: black;
        border-radius: 0;
    }
    :root[data-theme="retro98"] .nav-btn:active,
    :root[data-theme="retro98"] .today-btn:active {
        border: var(--border-inset);
    }
    
    .cal-grid {
        flex: 1;
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        grid-template-rows: auto repeat(auto-fill, 1fr); /* Header + days */
        gap: 1px;
        background: var(--color-divider);
        overflow-y: auto;
        border: 1px solid var(--color-divider);
        box-shadow: var(--card-shadow);
    }
    
    :root[data-theme="retro98"] .cal-grid {
        background: #808080;
        border: var(--border-inset);
    }
    
    .day-header {
        background: var(--color-bg-base);
        padding: 4px;
        text-align: center;
        font-weight: 600;
        font-size: 12px;
        color: var(--color-text-secondary);
    }
    
    .day-cell {
        background: var(--color-bg-base);
        min-height: 80px;
        padding: 4px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }
    
    .day-cell.empty {
        background: var(--color-bg-sidebar);
    }
    
    .day-cell.today {
        background: var(--color-bg-hover);
    }
    
    :root[data-theme="retro98"] .day-cell.today {
        background: white;
    }
    :root[data-theme="retro98"] .day-cell.today .day-number {
        background: #000080;
        color: white;
        padding: 0 4px;
        width: fit-content;
    }
    
    .day-number {
        font-size: 12px;
        color: var(--color-text-secondary);
        margin-bottom: 4px;
    }
    .day-cell.today .day-number {
        color: var(--color-primary);
        font-weight: bold;
    }
    
    .day-tasks {
        display: flex;
        flex-direction: column;
        gap: 2px;
        overflow-y: auto;
    }
    
    .cal-task {
        font-size: 10px;
        padding: 2px 4px;
        border-radius: var(--button-radius);
        background: var(--color-bg-sidebar);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        cursor: pointer;
        border: var(--button-border);
        border-left-width: 3px;
        min-height: 10px;
    }
    .cal-task:hover {
        background: var(--color-bg-hover);
    }
    
    :root[data-theme="retro98"] .cal-task {
        border: 1px solid #808080;
        border-radius: 0;
        background: white;
        color: black;
    }
    
    .cal-task.priority-1 { border-left-color: var(--color-priority-1); background: rgba(209, 69, 59, 0.1); }
    .cal-task.priority-2 { border-left-color: var(--color-priority-2); background: rgba(235, 137, 9, 0.1); }
    .cal-task.priority-3 { border-left-color: var(--color-priority-3); background: rgba(36, 111, 224, 0.1); }
    
    .cal-task.completed {
        text-decoration: line-through;
        opacity: 0.5;
    }
</style>
