<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { TodoItem } from '../../lib/types';
  import { RecurrenceService } from '../../lib/RecurrenceService';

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

      let expandedTasks = [...tasks];
      for (const t of tasks) {
          if (t.isRecurring && !t.isChecked) {
              const occurrences = RecurrenceService.generateOccurrences(t, firstDayOfMonth, lastDayOfMonth);
              expandedTasks = [...expandedTasks, ...occurrences];
          }
      }

      const days: { date: Date | null, tasks: TodoItem[], isToday: boolean }[] = [];

      // Padding for previous month
      for (let i = 0; i < startDay; i++) {
          days.push({ date: null, tasks: [], isToday: false });
      }

      for (let i = 1; i <= endDay; i++) {
          const d = new Date(year, month, i);
          d.setHours(0, 0, 0, 0); // Normalize to midnight
          const dayTasks = expandedTasks.filter(t => {
              if (!t.dueDate) return false;
              const td = new Date(t.dueDate);
              td.setHours(0, 0, 0, 0); // Normalize to midnight
              return td.getDate() === i && td.getMonth() === month && td.getFullYear() === year;
          });
          const isToday = new Date().toDateString() === d.toDateString();
          days.push({ date: d, tasks: dayTasks, isToday });
      }

      return days;
  });
  
  // Derived: Week View with hours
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
      weekStart.setHours(0, 0, 0, 0);

      const weekEnd = new Date(weekStart);
      weekEnd.setDate(weekStart.getDate() + 6);
      weekEnd.setHours(23, 59, 59, 999);

      let expandedTasks = [...tasks];
      for (const t of tasks) {
          if (t.isRecurring && !t.isChecked) {
              const occurrences = RecurrenceService.generateOccurrences(t, weekStart, weekEnd);
              expandedTasks = [...expandedTasks, ...occurrences];
          }
      }

      const days: { date: Date, tasks: TodoItem[], allDayTasks: TodoItem[], timedTasks: TodoItem[], isToday: boolean }[] = [];

      for (let i = 0; i < 7; i++) {
          const d = new Date(weekStart);
          d.setDate(weekStart.getDate() + i);
          // Normalize to midnight for consistent comparison
          d.setHours(0, 0, 0, 0);

          const dayTasks = expandedTasks.filter(t => {
              if (!t.dueDate) return false;
              // Handle both Date objects and string dates
              const td = new Date(t.dueDate);
              // Normalize to midnight for consistent comparison
              td.setHours(0, 0, 0, 0);
              return td.getDate() === d.getDate() &&
                     td.getMonth() === d.getMonth() &&
                     td.getFullYear() === d.getFullYear();
          });

          // Separate all-day tasks (no dueTime) from timed tasks (has dueTime)
          const allDayTasks = dayTasks.filter(t => !t.dueTime || t.dueTime === '');
          const timedTasks = dayTasks.filter(t => t.dueTime && t.dueTime !== '');

          const isToday = new Date().toDateString() === d.toDateString();
          days.push({ date: d, tasks: dayTasks, allDayTasks, timedTasks, isToday });
      }

      return days;
  });

  // Hours for week view (24 hours)
  let hours = $derived(Array.from({ length: 24 }, (_, i) => i));
  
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

    {#if viewMode === 'week'}
        <!-- Week View with Hours -->
        <div class="week-view-container">
            <div class="week-grid">
                <!-- Header row -->
                <div class="week-header-spacer"></div>
                {#each weekDays as day}
                    <div class="week-day-header">{day}</div>
                {/each}

                <!-- All-day tasks row (pinned at top, right after headers) -->
                <div class="all-day-label">All day</div>
                {#each weekGrid as cell, dayIndex}
                    <div class="all-day-cell" data-date="{cell.date.toISOString()}">
                        {#each cell.allDayTasks as task}
                            <div
                                class="all-day-task priority-{task.priority}"
                                role="button"
                                tabindex="0"
                                onclick={(e) => { e.stopPropagation(); dispatch('edit', task); }}
                                oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
                                class:completed={task.isChecked}
                            >
                                <span class="all-day-task-title">{task.title}</span>
                            </div>
                        {/each}
                    </div>
                {/each}

                <!-- Hour rows with day columns -->
                {#each hours as hour}
                    <!-- Hour label -->
                    <div class="hour-label">{hour.toString().padStart(2, '0')}:00</div>
                    <!-- Hour slots for each day -->
                    {#each weekGrid as cell}
                        <div class="hour-cell" data-hour="{hour}" data-date="{cell.date.toISOString()}"></div>
                    {/each}
                {/each}
            </div>
            <!-- Timed tasks positioned absolutely over the grid -->
            <div class="week-tasks-overlay">
                {#each weekGrid as cell, dayIndex}
                    {#each cell.timedTasks as task}
                        {@const hour = parseInt(task.dueTime.split(':')[0])}
                        {@const minute = parseInt(task.dueTime.split(':')[1])}
                        {@const topOffset = 40 + 30 + (hour * 60) + minute}
                        <div
                            class="week-task priority-{task.priority}"
                            role="button"
                            tabindex="0"
                            style="--day-index: {dayIndex}; --top-pos: {topOffset};"
                            onclick={(e) => { e.stopPropagation(); dispatch('edit', task); }}
                            oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
                            class:completed={task.isChecked}
                        >
                            <span class="week-task-time">{task.dueTime}</span>
                            <span class="week-task-title">{task.title}</span>
                        </div>
                    {/each}
                {/each}
            </div>
        </div>
    {:else}
        <!-- Month View (unchanged) -->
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
    {/if}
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

    .view-toggle, .nav-btn, .today-btn {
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
    .view-toggle:hover, .nav-btn:hover, .today-btn:hover {
        opacity: 0.9;
        background: var(--color-bg-hover);
    }

    /* Week View Styles */
    .week-view-container {
        flex: 1;
        position: relative;
        overflow: auto;
        background: var(--color-bg-base);
        border: 1px solid var(--color-divider);
        border-radius: var(--button-radius);
    }

    .week-grid {
        display: grid;
        grid-template-columns: 60px repeat(7, 1fr);
        grid-template-rows: 40px 30px repeat(24, 60px);
        min-width: 800px;
    }

    .week-header-spacer {
        position: sticky;
        top: 0;
        left: 0;
        z-index: 30;
        background: var(--color-bg-base);
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
    }

    .week-day-header {
        background: var(--color-bg-base);
        padding: 8px 4px;
        text-align: center;
        font-weight: 600;
        font-size: 12px;
        color: var(--color-text-secondary);
        position: sticky;
        top: 0;
        z-index: 20;
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
    }

    .all-day-label {
        background: var(--color-bg-sidebar);
        height: 30px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 10px;
        color: var(--color-text-secondary);
        font-weight: 600;
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
        position: sticky;
        left: 0;
        z-index: 10;
    }

    .all-day-cell {
        min-height: 30px;
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
        padding: 2px;
        display: flex;
        flex-direction: column;
        gap: 2px;
        overflow: hidden;
    }

    .all-day-task {
        padding: 4px 6px;
        border-radius: var(--button-radius);
        background: rgba(36, 111, 224, 0.1);
        border: 1px solid;
        border-left-width: 3px;
        cursor: pointer;
        font-size: 11px;
        display: flex;
        flex-direction: column;
        gap: 2px;
        min-height: 20px;
        transition: all 0.15s;
        overflow: hidden;
        box-sizing: border-box;
    }

    .all-day-task:hover {
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
    }

    .all-day-task-title {
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        font-weight: 500;
    }

    .all-day-task.priority-1 {
        border-left-color: var(--color-priority-1);
        background: rgba(209, 69, 59, 0.15);
    }
    .all-day-task.priority-2 {
        border-left-color: var(--color-priority-2);
        background: rgba(235, 137, 9, 0.15);
    }
    .all-day-task.priority-3 {
        border-left-color: var(--color-priority-3);
        background: rgba(36, 111, 224, 0.15);
    }
    .all-day-task.priority-4 {
        border-left-color: var(--color-border);
        background: rgba(128, 128, 128, 0.1);
    }

    .all-day-task.completed {
        text-decoration: line-through;
        opacity: 0.5;
    }

    .hour-label {
        background: var(--color-bg-sidebar);
        height: 60px;
        display: flex;
        align-items: flex-start;
        justify-content: center;
        font-size: 10px;
        color: var(--color-text-secondary);
        padding-top: 2px;
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
        position: sticky;
        left: 0;
        z-index: 10;
    }

    .hour-cell {
        height: 60px;
        border-right: 1px solid var(--color-divider);
        border-bottom: 1px solid var(--color-divider);
        position: relative;
    }

    .hour-cell:hover {
        background: var(--color-bg-hover);
    }

    .week-tasks-overlay {
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        pointer-events: none;
        overflow: visible;
    }

    .week-task {
        position: absolute;
        padding: 4px 6px;
        border-radius: var(--button-radius);
        background: rgba(36, 111, 224, 0.1);
        border: 1px solid;
        border-left-width: 3px;
        cursor: pointer;
        font-size: 11px;
        display: flex;
        flex-direction: column;
        gap: 2px;
        min-height: 20px;
        z-index: 5;
        transition: all 0.15s;
        overflow: hidden;
        pointer-events: auto;
        box-sizing: border-box;
        top: calc(var(--top-pos, 0px));
        left: calc(60px + var(--day-index, 0) * ((100% - 60px) / 7));
        width: calc((100% - 60px) / 7 - 4px);
    }

    .week-task:hover {
        transform: translateX(2px);
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
        z-index: 10;
    }

    .week-task-time {
        font-size: 9px;
        color: var(--color-text-secondary);
        font-weight: 600;
        flex-shrink: 0;
    }

    .week-task-title {
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        font-weight: 500;
    }

    .week-task.priority-1 { 
        border-left-color: var(--color-priority-1); 
        background: rgba(209, 69, 59, 0.15); 
    }
    .week-task.priority-2 { 
        border-left-color: var(--color-priority-2); 
        background: rgba(235, 137, 9, 0.15); 
    }
    .week-task.priority-3 { 
        border-left-color: var(--color-priority-3); 
        background: rgba(36, 111, 224, 0.15); 
    }
    .week-task.priority-4 { 
        border-left-color: var(--color-border); 
        background: rgba(128, 128, 128, 0.1); 
    }

    .week-task.completed {
        text-decoration: line-through;
        opacity: 0.5;
    }

    /* Month View Styles (unchanged from original) */
    .cal-grid {
        flex: 1;
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        grid-template-rows: auto repeat(auto-fill, 1fr);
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
