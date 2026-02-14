<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { InputParser, type ParsedInput } from '../../lib/SmartInput/InputParser';

  export let placeholder = "Add a task (e.g., 'Buy milk tmrw p1 #Personal')";
  
  let value = "";
  let isFocused = false;
  let parsed: ParsedInput | null = null;

  const dispatch = createEventDispatcher();

  $: parsed = value ? InputParser.parse(value) : null;

  function handleSubmit() {
      if (parsed && parsed.title) {
          dispatch('submit', parsed);
          value = "";
      } else if (value.trim()) {
           // Fallback if parser returns empty title but value exists? 
           // Parser keeps title as is if no match.
           // Should be covered by parsed check.
           dispatch('submit', { title: value });
           value = "";
      }
  }
  
  function handleKeydown(e: KeyboardEvent) {
      if (e.key === 'Enter') {
          handleSubmit();
      }
  }
</script>

<div class="input-wrapper">
    <div class="input-container" class:focused={isFocused}>
      <div class="icon">+</div>
      <input 
          type="text" 
          bind:value 
          {placeholder} 
          on:focus={() => isFocused = true}
          on:blur={() => isFocused = false}
          on:keydown={handleKeydown}
      />
      {#if value.trim()}
          <button class="add-btn" on:click={handleSubmit}>Add</button>
      {/if}
    </div>

    <!-- Smart Input Preview -->
    {#if parsed && isFocused}
        <div class="smart-preview">
            {#if parsed.priority}
                <span class="pill priority-p{parsed.priority}">
                    P{parsed.priority}
                </span>
            {/if}
            {#if parsed.dueDate}
                <span class="pill date">
                    📅 {parsed.dueDate.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' })}
                </span>
            {/if}
            {#if parsed.projectId}
                <span class="pill project"># {parsed.projectId}</span>
            {/if}
            {#each parsed.tags || [] as tag}
                <span class="pill tag">@ {tag}</span>
            {/each}
        </div>
    {/if}
</div>

<style>
  .input-wrapper {
      display: flex;
      flex-direction: column;
  }

  .input-container {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
      padding: var(--spacing-sm) 0;
      border-bottom: 1px solid transparent; /* Placeholder for layout stability */
      cursor: text;
  }
  
  .input-container:hover .icon {
      background-color: var(--color-primary);
      color: white;
  }
  
  .input-container.focused {
      border-bottom: 1px solid var(--color-border);
  }

  .icon {
      width: 24px;
      height: 24px;
      border-radius: 50%;
      color: var(--color-primary);
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: 18px;
      transition: all 0.2s;
  }
  
  input {
      border: none;
      outline: none;
      font-size: var(--font-size-base);
      flex: 1;
      background: transparent;
      color: var(--color-text-primary);
  }
  
  .add-btn {
      background-color: var(--color-priority-1);
      color: white;
      border: none;
      padding: 4px 12px;
      border-radius: 4px;
      font-weight: 600;
      font-size: 13px;
  }
  
  .add-btn:hover {
      background-color: var(--color-primary-hover);
  }

  .smart-preview {
      display: flex;
      gap: 8px;
      padding-left: 32px; /* Align with text */
      margin-top: -4px;
      margin-bottom: 8px;
      font-size: 12px;
  }

  .pill {
      background: var(--color-bg-hover);
      color: var(--color-text-secondary);
      padding: 2px 8px;
      border-radius: 12px;
      display: inline-flex;
      align-items: center;
  }
  
  .priority-p1 { color: var(--color-priority-1); background: rgba(209, 69, 59, 0.1); }
  .priority-p2 { color: var(--color-priority-2); background: rgba(235, 137, 9, 0.1); }
  .priority-p3 { color: var(--color-priority-3); background: rgba(36, 111, 224, 0.1); }
  
  .date { color: var(--color-text-primary); }
  .project { color: var(--color-text-secondary); }
</style>
