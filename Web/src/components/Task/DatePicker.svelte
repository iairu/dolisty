<script lang="ts">
  import { fly } from 'svelte/transition';
  let { 
      value = '', 
      isOpen = false,
      onclose,
      onselect
  } = $props<{ 
      value?: string, 
      isOpen: boolean,
      onclose: () => void,
      onselect?: (event: { detail: { date: string } }) => void
  }>();

  let currentDate = $state(new Date());
  let currentMonth = $state(new Date().getMonth());
  let currentYear = $state(new Date().getFullYear());

  $effect(() => {
      if (isOpen) {
          const d = value ? new Date(value) : new Date();
          currentDate = d;
          currentMonth = d.getMonth();
          currentYear = d.getFullYear();
      }
  });

  const weekdays = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];
  const monthNames = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

  let calendarDays = $derived.by(() => {
      const days = [];
      const firstDay = new Date(currentYear, currentMonth, 1).getDay();
      const daysInMonth = new Date(currentYear, currentMonth + 1, 0).getDate();
      
      // Pad beginning
      for (let i = 0; i < firstDay; i++) {
          days.push(null);
      }
      
      // Actual days
      for (let i = 1; i <= daysInMonth; i++) {
          days.push(new Date(currentYear, currentMonth, i));
      }
      
      return days;
  });

  function selectDate(d: Date | null) {
      if (!d) return;
      // Adjust to local timezone string format YYYY-MM-DD
      const offset = d.getTimezoneOffset();
      const localDate = new Date(d.getTime() - (offset*60*1000));
      const str = localDate.toISOString().split('T')[0];
      onselect?.({ detail: { date: str } });
      console.log("onclose called"); onclose();
  }

  function selectShortcut(type: 'today' | 'tomorrow' | 'next_week' | 'clear') {
      if (type === 'clear') {
          onselect?.({ detail: { date: '' } });
          console.log("onclose called"); onclose();
          return;
      }
      
      const d = new Date();
      if (type === 'tomorrow') d.setDate(d.getDate() + 1);
      if (type === 'next_week') d.setDate(d.getDate() + 7);
      
      const offset = d.getTimezoneOffset();
      const localDate = new Date(d.getTime() - (offset*60*1000));
      const str = localDate.toISOString().split('T')[0];
      
      onselect?.({ detail: { date: str } });
      console.log("onclose called"); onclose();
  }

  function prevMonth() {
      if (currentMonth === 0) {
          currentMonth = 11;
          currentYear--;
      } else {
          currentMonth--;
      }
  }

  function nextMonth() {
      if (currentMonth === 11) {
          currentMonth = 0;
          currentYear++;
      } else {
          currentMonth++;
      }
  }

  function isSameDate(d1: Date | null, d2Str: string) {
      if (!d1 || !d2Str) return false;
      const offset = d1.getTimezoneOffset();
      const localDate1 = new Date(d1.getTime() - (offset*60*1000)).toISOString().split('T')[0];
      return localDate1 === d2Str;
  }

  function isToday(d: Date | null) {
      if (!d) return false;
      const today = new Date();
      return d.getDate() === today.getDate() && 
             d.getMonth() === today.getMonth() && 
             d.getFullYear() === today.getFullYear();
  }
</script>

{#if isOpen}
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="popover-overlay" onclick={() => onclose()} aria-label="Close date picker" role="button" tabindex="-1"></div>

<div 
    class="datepicker-popover"
    transition:fly={{y: 10, duration: 150}}
>
    <!-- Shortcuts -->
    <div class="shortcuts">
        <button class="shortcut-btn" onclick={() => selectShortcut('today')}>
            <span class="icon today-icon">📅</span> Today
        </button>
        <button class="shortcut-btn" onclick={() => selectShortcut('tomorrow')}>
            <span class="icon tmrw-icon">☀️</span> Tomorrow
        </button>
        <button class="shortcut-btn" onclick={() => selectShortcut('next_week')}>
            <span class="icon next-icon">➡️</span> Next Week
        </button>
        <button class="shortcut-btn" onclick={() => selectShortcut('clear')}>
            <span class="icon clear-icon">🚫</span> No Date
        </button>
    </div>

    <!-- Calendar -->
    <div class="calendar">
        <div class="cal-header">
            <button class="nav-btn" onclick={prevMonth}>&lt;</button>
            <span class="month-label">{monthNames[currentMonth]} {currentYear}</span>
            <button class="nav-btn" onclick={nextMonth}>&gt;</button>
        </div>
        
        <div class="weekdays">
            {#each weekdays as wd}
                <span>{wd}</span>
            {/each}
        </div>
        
        <div class="days-grid">
            {#each calendarDays as day}
                <button 
                    class="day-btn" 
                    class:empty={!day}
                    class:selected={isSameDate(day, value)}
                    class:today={isToday(day)}
                    disabled={!day}
                    onclick={() => selectDate(day)}
                >
                    {day ? day.getDate() : ''}
                </button>
            {/each}
        </div>
    </div>
</div>
{/if}

<style>
    .popover-overlay {
        position: fixed;
        top: 0; left: 0; right: 0; bottom: 0;
        z-index: 1000;
        /* Invisible, just catches clicks outside */
    }

    .datepicker-popover {
        position: absolute;
        top: calc(100% + 4px);
        left: 0;
        z-index: 1001;
        width: 260px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        box-shadow: var(--shadow-floating);
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .shortcuts {
        display: flex;
        flex-direction: column;
        padding: 8px 0;
        border-bottom: 1px solid var(--color-divider);
    }

    .shortcut-btn {
        display: flex;
        align-items: center;
        width: 100%;
        padding: 8px 16px;
        background: none;
        border: none;
        color: var(--color-text-primary);
        font-size: 13px;
        text-align: left;
        cursor: pointer;
    }

    .shortcut-btn:hover {
        background: var(--color-bg-hover);
    }

    .icon {
        margin-right: 12px;
        font-size: 14px;
    }
    .today-icon { color: var(--color-priority-2); }
    .tmrw-icon { color: var(--color-priority-3); }
    .next-icon { color: var(--color-priority-4); }

    .calendar {
        padding: 12px;
    }

    .cal-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 12px;
    }

    .month-label {
        font-weight: 600;
        font-size: 14px;
        color: var(--color-text-primary);
    }

    .nav-btn {
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 4px 8px;
        border-radius: 4px;
    }
    .nav-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .weekdays {
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        text-align: center;
        font-size: 11px;
        color: var(--color-text-secondary);
        margin-bottom: 8px;
        font-weight: 600;
    }

    .days-grid {
        display: grid;
        grid-template-columns: repeat(7, 1fr);
        gap: 2px;
    }

    .day-btn {
        background: none;
        border: none;
        color: var(--color-text-primary);
        font-size: 13px;
        border-radius: 4px;
        padding: 6px 0;
        cursor: pointer;
        transition: background 0.2s;
    }

    .day-btn:hover:not(.empty) {
        background: var(--color-bg-hover);
    }

    .day-btn.empty {
        cursor: default;
    }

    .day-btn.today {
        color: var(--color-primary);
        font-weight: 700;
    }

    .day-btn.selected {
        background: var(--color-primary);
        color: white;
        font-weight: 600;
    }
</style>
