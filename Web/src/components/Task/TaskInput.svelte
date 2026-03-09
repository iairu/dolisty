<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { InputParser, type ParsedInput } from '../../lib/SmartInput/InputParser';
  import { RecurrenceService } from '../../lib/RecurrenceService';
  import type { RecurrenceRule } from '../../lib/types';

  let {
      placeholder = "Add a task (e.g., 'Buy milk tmrw p1 #Personal')",
      autofocus = false,
      onsubmit
  } = $props<{
      placeholder?: string;
      autofocus?: boolean;
      onsubmit?: (detail: ParsedInput | { title: string }) => void;
  }>();

  let value = $state("");
  let isFocused = $state(false);

  // Derived parsed input logic for preview pills
  let parsed = $derived(value.trim() ? InputParser.parse(value) : null);

  function getRecurrenceDisplay(rule: RecurrenceRule): string {
      return RecurrenceService.getRecurrenceDescription(rule);
  }

  function formatTimeDisplay(time: string): string {
      return RecurrenceService.formatTimeForDisplay(time);
  }

  // Live Syntax Highlighting string
  let highlightedHTML = $derived(
    value
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/(^|\s)(#[a-zA-Z0-9_\-]+)/g, '$1<span class="hl-project">$2</span>')
      .replace(/(^|\s)(@[a-zA-Z0-9_\-]+)/g, '$1<span class="hl-tag">$2</span>')
      .replace(/\b(p[1-4])\b/gi, (m) => `<span class="hl-${m.toLowerCase()}">${m}</span>`)
  );

  function handleSubmit() {
      if (parsed && parsed.title) {
          onsubmit?.(parsed);
          value = "";
      } else if (value.trim()) {
           onsubmit?.({ title: value });
           value = "";
      }
  }
    let inputEl: HTMLInputElement;

    onMount(() => {
        if (autofocus) {
            inputEl?.focus();
        }
    });

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Enter') {
            handleSubmit();
        } else if (e.key === 'Escape') {
            (e.target as HTMLElement).blur();
        }
    }
</script>

<svelte:window onkeydown={(e) => {
    // Global shortcut to focus THIS input if 'I' is pressed and not in another input
    if (e.key.toLowerCase() === 'i' && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) {
        e.preventDefault();
        inputEl?.focus();
    }
}} />

<div class="input-wrapper">
    <div class="input-container" class:focused={isFocused}>
      <div class="icon">+</div>
      <div class="input-stack">
          {#if value}
              <div class="highlights">{@html highlightedHTML}</div>
          {/if}
          <input 
              bind:this={inputEl}
              type="text" 
              bind:value={value} 
              {placeholder} 
              onfocus={() => isFocused = true}
              onblur={() => isFocused = false}
              onkeydown={handleKeydown}
          />
      </div>
      {#if value.trim()}
          <button class="add-btn" onclick={handleSubmit}>
              Add <span class="shortcut-hint" style="color: white; border-color: rgba(255,255,255,0.3); opacity: 0.8; margin-left: 2px;">↵</span>
          </button>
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
            {#if parsed.dueTime}
                <span class="pill time">
                    🕐 {formatTimeDisplay(parsed.dueTime)}
                </span>
            {/if}
            {#if parsed.projectId}
                <span class="pill project"># {parsed.projectId}</span>
            {/if}
            {#each parsed.tags || [] as tag}
                <span class="pill tag">@ {tag}</span>
            {/each}
            {#if parsed.isRecurring && parsed.recurrenceRule}
                <span class="pill recurring">
                    🔁 {getRecurrenceDisplay(parsed.recurrenceRule)}
                </span>
            {/if}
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
      padding: 3px 12px;
      background-color: var(--color-bg-sidebar);
      border: var(--button-border);
      border-radius: var(--button-radius);
      cursor: text;
      transition: border-color 0.2s, box-shadow 0.2s;
  }
  :root[data-theme="retro98"] .input-container {
      border: var(--border-inset);
      background: white;
  }
  
  .input-container:hover .icon {
      background-color: var(--color-primary);
      color: white;
  }
  
  .input-container.focused {
      border-color: var(--color-primary);
      background-color: var(--color-bg-base);
  }

  .icon {
      width: 24px;
      height: 24px;
      border-radius: var(--button-radius);
      color: var(--color-primary);
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: 18px;
      transition: all 0.2s;
  }
  :root[data-theme="retro98"] .icon {
      border: var(--button-border);
      background: #c0c0c0;
      color: black;
  }
  
  .input-stack {
      position: relative;
      flex: 1;
      display: flex;
      align-items: center;
  }

  /* Must perfectly match input font properties */
  .highlights {
      position: absolute;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      display: flex;
      align-items: center;
      pointer-events: none;
      white-space: pre;
      color: var(--color-text-primary);
      font-size: var(--font-size-base);
      font-family: var(--font-family-system);
      z-index: 1;
      overflow: hidden;
  }
  
  input {
      border: none;
      outline: none;
      font-size: var(--font-size-base);
      font-family: var(--font-family-system);
      width: 100%;
      background: transparent;
      color: transparent;
      caret-color: var(--color-text-primary);
      z-index: 2;
  }

  /* When empty, we need the placeholder to show up in normal color. Input handles this inherently but since color is transparent, the placeholder becomes transparent too! */
  input::placeholder {
      color: var(--color-text-secondary);
  }

  /* Highlight token styling */
  :global(.hl-project) { font-weight: 500; color: var(--color-priority-3); }
  :global(.hl-tag) { font-weight: 500; color: var(--color-priority-2); }
  :global(.hl-p1) { font-weight: 600; color: var(--color-priority-1); }
  :global(.hl-p2) { font-weight: 600; color: var(--color-priority-2); }
  :global(.hl-p3) { font-weight: 600; color: var(--color-priority-3); }
  :global(.hl-p4) { font-weight: 600; color: var(--color-text-secondary); }

  .add-btn {
      background-color: var(--button-bg);
      color: var(--button-text);
      border: var(--button-border);
      padding: 4px 12px;
      border-radius: var(--button-radius);
      font-weight: 600;
      font-size: 13px;
      cursor: pointer;
  }
  
  .add-btn:hover {
      opacity: 0.9;
  }
  :root[data-theme="retro98"] .add-btn:active {
      border: var(--border-inset);
  }

  .smart-preview {
      display: flex;
      gap: 8px;
      padding-left: 32px; 
      margin-top: 4px;
      margin-bottom: 8px;
      font-size: 12px;
  }

  .pill {
      background: var(--color-bg-hover);
      color: var(--color-text-secondary);
      padding: 2px 8px;
      border-radius: var(--button-radius);
      display: inline-flex;
      align-items: center;
      border: var(--button-border);
  }
  :root[data-theme="retro98"] .pill {
      border: var(--border-outset);
  }
  
  .priority-p1 { color: var(--color-priority-1); background: rgba(209, 69, 59, 0.1); }
  .priority-p2 { color: var(--color-priority-2); background: rgba(235, 137, 9, 0.1); }
  .priority-p3 { color: var(--color-priority-3); background: rgba(36, 111, 224, 0.1); }

  .date { color: var(--color-text-primary); }
  .project { color: var(--color-text-secondary); }
  .recurring { color: var(--color-priority-3); background: rgba(36, 111, 224, 0.1); }
  .time { color: var(--color-priority-2); background: rgba(235, 137, 9, 0.1); }

  .shortcut-hint {
      font-size: 10px;
      color: rgba(255, 255, 255, 0.7);
      background: rgba(0, 0, 0, 0.2);
      padding: 1px 4px;
      border-radius: 3px;
      margin-left: 4px;
      font-family: inherit;
  }
</style>
