<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  
  export let value: string | undefined = undefined; // YYYY-MM-DD
  
  const dispatch = createEventDispatcher();
  
  let currentMonth = new Date();
  if (value) {
      const d = new Date(value);
      if (!isNaN(d.getTime())) currentMonth = new Date(d);
  }
  currentMonth.setDate(1); // normalized
  
  $: year = currentMonth.getFullYear();
  $: month = currentMonth.getMonth(); // 0-11
  
  $: daysInMonth = new Date(year, month + 1, 0).getDate();
  $: firstDayOfWeek = new Date(year, month, 1).getDay(); // 0(Sun) - 6(Sat)
  
  const monthNames = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
  
  function prevMonth() {
      currentMonth = new Date(year, month - 1, 1);
  }
  
  function nextMonth() {
      currentMonth = new Date(year, month + 1, 1);
  }
  
  function selectDate(day: number) {
      // YYYY-MM-DD local format
      const picked = new Date(year, month, day);
      // Adjusted so toISOString format doesn't skew timezone.
      // A safe way is to pad manually
      const yStr = picked.getFullYear();
      const mStr = String(picked.getMonth() + 1).padStart(2, '0');
      const dStr = String(picked.getDate()).padStart(2, '0');
      
      const dateStr = `${yStr}-${mStr}-${dStr}`;
      dispatch('select', { date: dateStr });
  }
  
  function isSelected(day: number) {
      if (!value) return false;
      const d = new Date(value);
      return d.getFullYear() === year && d.getMonth() === month && d.getDate() === day;
  }
  
  function isToday(day: number) {
      const today = new Date();
      return today.getFullYear() === year && today.getMonth() === month && today.getDate() === day;
  }
</script>

<div class="calendar-picker" on:click|stopPropagation>
  <div class="header">
      <button class="nav-btn" on:click={prevMonth}>&lt;</button>
      <span class="month-label">{monthNames[month]} {year}</span>
      <button class="nav-btn" on:click={nextMonth}>&gt;</button>
  </div>
  
  <div class="weekdays">
      <span>Su</span><span>Mo</span><span>Tu</span><span>We</span><span>Th</span><span>Fr</span><span>Sa</span>
  </div>
  
  <div class="days">
      {#each Array(firstDayOfWeek) as _}
          <span class="day empty"></span>
      {/each}
      
      {#each Array(daysInMonth) as _, i}
          <button 
              class="day {isSelected(i + 1) ? 'selected' : ''} {isToday(i + 1) ? 'today' : ''}"
              on:click={() => selectDate(i + 1)}
          >
              {i + 1}
          </button>
      {/each}
  </div>
</div>

<style>
  .calendar-picker {
      background: var(--color-bg-elevated);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-md);
      padding: var(--spacing-sm);
      width: 260px;
      box-shadow: var(--shadow-lg);
  }

  .header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: var(--spacing-sm);
  }

  .nav-btn {
      background: transparent;
      border: none;
      color: var(--color-text-secondary);
      cursor: pointer;
      padding: 4px 8px;
      border-radius: var(--radius-sm);
  }
  
  .nav-btn:hover {
      background: var(--color-bg-hover);
      color: var(--color-text-primary);
  }

  .month-label {
      font-weight: 600;
      font-size: var(--font-size-sm);
      color: var(--color-text-primary);
  }

  .weekdays {
      display: grid;
      grid-template-columns: repeat(7, 1fr);
      text-align: center;
      font-size: 11px;
      color: var(--color-text-secondary);
      margin-bottom: 4px;
      font-weight: 500;
  }

  .days {
      display: grid;
      grid-template-columns: repeat(7, 1fr);
      gap: 2px;
  }

  .day {
      aspect-ratio: 1;
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: var(--font-size-sm);
      color: var(--color-text-primary);
      background: transparent;
      border: none;
      border-radius: 50%;
      cursor: pointer;
  }
  
  .day.empty {
      cursor: default;
  }

  .day:hover:not(.empty) {
      background: var(--color-bg-hover);
  }

  .day.today {
      color: var(--color-primary);
      font-weight: bold;
  }

  .day.selected {
      background: var(--color-primary);
      color: white;
  }
</style>
