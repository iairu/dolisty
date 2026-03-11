<script lang="ts">
  import { onMount, createEventDispatcher } from 'svelte';

  export interface NotificationData {
    id: string;
    title: string;
    body: string;
    icon?: string;
    timestamp?: number;
  }

  interface Props {
    notification: NotificationData;
    position?: { x: number; y: number };
  }

  let { notification, position = { x: 0, y: 0 } }: Props = $props();
  const dispatch = createEventDispatcher<{
    close: { id: string };
    snooze: { id: string; snoozeMinutes: number };
  }>();

  let visible = false;
  let snoozeMenuOpen = false;

  const snoozeOptions = [
    { label: '5 min', minutes: 5 },
    { label: '10 min', minutes: 10 },
    { label: '30 min', minutes: 30 },
    { label: '1 hour', minutes: 60 },
  ];

  onMount(() => {
    // Trigger enter animation
    requestAnimationFrame(() => {
      visible = true;
    });

    // Auto-close after 8 seconds
    const timeout = setTimeout(() => {
      handleClose();
    }, 8000);

    return () => clearTimeout(timeout);
  });

  function handleClose() {
    visible = false;
    setTimeout(() => {
      dispatch('close', { id: notification.id });
    }, 300); // Wait for exit animation
  }

  function handleSnooze(minutes: number) {
    dispatch('snooze', { id: notification.id, snoozeMinutes: minutes });
    snoozeMenuOpen = false;
    handleClose();
  }

  function toggleSnoozeMenu() {
    snoozeMenuOpen = !snoozeMenuOpen;
  }

  function formatTime(timestamp?: number) {
    if (!timestamp) return '';
    const date = new Date(timestamp);
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
</script>

<div
  class="notification-banner"
  class:visible
  style="transform: translate({position.x}px, {position.y}px)"
  role="alert"
  aria-live="polite"
>
  <div class="notification-content">
    <div class="notification-header">
      <div class="notification-icon">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
          <path d="M13.73 21a2 2 0 0 1-3.46 0" />
        </svg>
      </div>
      <div class="notification-title">{notification.title}</div>
      <button class="notification-close" onclick={handleClose} aria-label="Close notification">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <line x1="18" y1="6" x2="6" y2="18" />
          <line x1="6" y1="6" x2="18" y2="18" />
        </svg>
      </button>
    </div>
    
    <div class="notification-body">{notification.body}</div>
    
    <div class="notification-footer">
      <span class="notification-time">{formatTime(notification.timestamp)}</span>
      
      <div class="notification-actions">
        <div class="snooze-dropdown" class:open={snoozeMenuOpen}>
          <button class="snooze-btn" onclick={toggleSnoozeMenu} aria-label="Snooze notification">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="12" cy="12" r="10" />
              <polyline points="12 6 12 12 16 14" />
            </svg>
            <span>Snooze</span>
          </button>
          
          <div class="snooze-menu">
            {#each snoozeOptions as option}
              <button
                class="snooze-option"
                onclick={() => handleSnooze(option.minutes)}
              >
                {option.label}
              </button>
            {/each}
          </div>
        </div>
      </div>
    </div>
  </div>
  
  <div class="notification-progress">
    <div class="notification-progress-bar"></div>
  </div>
</div>

<style>
  .notification-banner {
    position: fixed;
    top: 20px;
    right: 20px;
    width: 380px;
    max-width: calc(100vw - 40px);
    background: rgba(255, 255, 255, 0.95);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border-radius: 12px;
    box-shadow: 
      0 4px 24px rgba(0, 0, 0, 0.15),
      0 1px 3px rgba(0, 0, 0, 0.1),
      inset 0 1px 0 rgba(255, 255, 255, 0.7);
    border: 1px solid rgba(0, 0, 0, 0.08);
    z-index: 99999;
    overflow: hidden;
    opacity: 0;
    transform: translateX(450px);
    transition: 
      opacity 0.3s cubic-bezier(0.4, 0, 0.2, 1),
      transform 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .notification-banner.visible {
    opacity: 1;
    transform: translateX(0);
  }

  .notification-content {
    padding: 14px 16px;
  }

  .notification-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }

  .notification-icon {
    width: 28px;
    height: 28px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    border-radius: 8px;
    color: white;
  }

  .notification-icon svg {
    width: 16px;
    height: 16px;
  }

  .notification-title {
    flex: 1;
    font-size: 14px;
    font-weight: 600;
    color: #1a1a1a;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .notification-close {
    width: 24px;
    height: 24px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    color: #666;
    transition: background-color 0.15s, color 0.15s;
  }

  .notification-close:hover {
    background: rgba(0, 0, 0, 0.05);
    color: #333;
  }

  .notification-close svg {
    width: 14px;
    height: 14px;
  }

  .notification-body {
    font-size: 13px;
    line-height: 1.5;
    color: #444;
    margin-bottom: 10px;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .notification-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .notification-time {
    font-size: 11px;
    color: #888;
  }

  .notification-actions {
    display: flex;
    gap: 8px;
  }

  .snooze-dropdown {
    position: relative;
  }

  .snooze-btn {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px 10px;
    font-size: 12px;
    font-weight: 500;
    color: #667eea;
    background: rgba(102, 126, 234, 0.1);
    border: none;
    border-radius: 6px;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .snooze-btn:hover {
    background: rgba(102, 126, 234, 0.15);
  }

  .snooze-btn svg {
    width: 14px;
    height: 14px;
  }

  .snooze-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    min-width: 120px;
    background: white;
    border-radius: 8px;
    box-shadow: 
      0 8px 30px rgba(0, 0, 0, 0.2),
      0 2px 10px rgba(0, 0, 0, 0.1);
    border: 1px solid rgba(0, 0, 0, 0.1);
    padding: 6px;
    z-index: 100000;
    opacity: 0;
    transform: translateY(-10px);
    pointer-events: none;
    transition: opacity 0.15s, transform 0.15s;
  }

  .snooze-dropdown.open .snooze-menu {
    opacity: 1;
    transform: translateY(0);
    pointer-events: auto;
  }

  .snooze-option {
    display: block;
    width: 100%;
    padding: 8px 12px;
    font-size: 13px;
    text-align: left;
    color: #333;
    background: transparent;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .snooze-option:hover {
    background: rgba(102, 126, 234, 0.1);
    color: #667eea;
  }

  .notification-progress {
    height: 3px;
    background: rgba(0, 0, 0, 0.05);
    overflow: hidden;
  }

  .notification-progress-bar {
    height: 100%;
    width: 100%;
    background: linear-gradient(90deg, #667eea, #764ba2);
    animation: progress 8s linear forwards;
  }

  @keyframes progress {
    from {
      width: 100%;
    }
    to {
      width: 0%;
    }
  }

  /* Dark mode support */
  @media (prefers-color-scheme: dark) {
    .notification-banner {
      background: rgba(30, 30, 30, 0.95);
      border-color: rgba(255, 255, 255, 0.1);
    }

    .notification-title {
      color: #f0f0f0;
    }

    .notification-body {
      color: #ccc;
    }

    .notification-time {
      color: #666;
    }

    .notification-close {
      color: #888;
    }

    .notification-close:hover {
      background: rgba(255, 255, 255, 0.1);
      color: #fff;
    }

    .snooze-btn {
      color: #88a1ff;
      background: rgba(102, 126, 234, 0.15);
    }

    .snooze-btn:hover {
      background: rgba(102, 126, 234, 0.2);
    }

    .snooze-menu {
      background: #2a2a2a;
      border-color: rgba(255, 255, 255, 0.1);
    }

    .snooze-option {
      color: #ddd;
    }

    .snooze-option:hover {
      background: rgba(102, 126, 234, 0.2);
      color: #88a1ff;
    }

    .notification-progress {
      background: rgba(255, 255, 255, 0.1);
    }
  }
</style>
