<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  const dispatch = createEventDispatcher();
  
  let { tasks = [] } = $props<{ tasks: TodoItem[] }>();
  
  let currentDate = $state(new Date());

  // Derived: Calendar Grid
  let calendarGrid = $derived.by(() => {
      const year = currentDate.getFullYear();
      const month = currentDate.getMonth();
      
      const firstDayOfMonth = new Date(year, month, 1);
      const lastDayOfMonth = new Date(year, month + 1, 0);
      
      const startDay = firstDayOfMonth.getDay(); // 0=Sunday
      const endDay = lastDayOfMonth.getDate();
      
      const days: { date: Date | null, tasks: TodoItem[], isToday: boolean }[] = [];
      
      // Padding for previous month
      // Monday start? Let's assume Sunday start for simplicity or locale? 
      // 2dolisty uses Monday usually. Let's stick to Sunday start (standard JS 0). 
      // If Monday start (1), need offset adjustment.
      // Let's do Monday start for "Productivity" feels.
      // Sunday=0. Monday=1.
      // Offset = (startDay + 6) % 7? 
      // If start is Sun(0), we need 6 empty slots? NO.
      // If start is Mon(1), 0 empty slots.
      const mondayOffset = (startDay + 6) % 7;
      
      for (let i = 0; i < mondayOffset; i++) {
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
      
      // Padding end? Not strictly needed for grid flow but looks nicer.
      return days;
  });
  
  function prevMonth() {
      currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() - 1, 1);
  }
  
  function nextMonth() {
      currentDate = new Date(currentDate.getFullYear(), currentDate.getMonth() + 1, 1);
  }
  
  function goToday() {
      currentDate = new Date();
  }
  
  const monthNames = ["January","February","March","April","May","June","July","August","September","October","November","December"];
  const weekDays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
</script>

<div class="calendar-view">
    <div class="cal-header">
        <div class="nav-group">
            <button class="nav-btn" onclick={prevMonth}>&lt;</button>
            <span class="month-label">{monthNames[currentDate.getMonth()]} {currentDate.getFullYear()}</span>
            <button class="nav-btn" onclick={nextMonth}>&gt;</button>
        </div>
        <button class="today-btn" onclick={goToday}>Today</button>
    </div>
    
    <div class="cal-grid">
        {#each weekDays as day}
            <div class="day-header">{day}</div>
        {/each}
        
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
