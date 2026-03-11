<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  export interface NotificationData {
    id: string;
    title: string;
    body: string;
    timestamp?: number;
  }

  interface ActiveNotification extends NotificationData {
    index: number;
  }

  let notifications: ActiveNotification[] = $state([]);
  const appWindow = getCurrentWindow();
  let unsubscribe: (() => void) | null = null;
  let autoHideTimeout: ReturnType<typeof setTimeout> | null = null;

  const BANNER_HEIGHT = 140;
  const BANNER_GAP = 12;
  const HORIZONTAL_PADDING = 20;
  const VERTICAL_PADDING = 20;
  const AUTO_HIDE_DELAY = 8000; // 8 seconds

  onMount(async () => {
    console.log('[NotificationWindow] Mounted, listening for events');

    // Listen for notification show events
    const unlistenShow = await listen<NotificationData>('notification://show', (event) => {
      console.log('[NotificationWindow] Received show event:', event.payload);
      showNotification(event.payload);
    });

    // Listen for notification hide events
    const unlistenHide = await listen<{ id: string }>('notification://hide', (event) => {
      console.log('[NotificationWindow] Received hide event:', event.payload);
      hideNotification(event.payload.id);
    });

    // Listen for notification hide all events
    const unlistenHideAll = await listen('notification://hide-all', () => {
      console.log('[NotificationWindow] Received hide-all event');
      hideAllNotifications();
    });

    unsubscribe = () => {
      unlistenShow();
      unlistenHide();
      unlistenHideAll();
    };

    // Set initial window size
    updateWindowSize();
  });

  onDestroy(() => {
    if (unsubscribe) {
      unsubscribe();
    }
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
    }
  });

  function showNotification(data: NotificationData) {
    const existingIndex = notifications.findIndex((n) => n.id === data.id);
    if (existingIndex >= 0) {
      // Update existing notification
      notifications = notifications.map((n, i) =>
        i === existingIndex ? { ...data, index: existingIndex } : n
      );
    } else {
      // Add new notification
      notifications = [...notifications, { ...data, index: notifications.length }];
    }
    updateWindowSize();
    
    // Reset auto-hide timer
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
    }
    autoHideTimeout = setTimeout(() => {
      hideAllNotifications();
    }, AUTO_HIDE_DELAY);
  }

  function hideNotification(id: string) {
    notifications = notifications.filter((n) => n.id !== id);
    // Re-index remaining notifications
    notifications = notifications.map((n, i) => ({ ...n, index: i }));
    updateWindowSize();
  }

  function hideAllNotifications() {
    notifications = [];
    updateWindowSize();
  }

  function updateWindowSize() {
    if (notifications.length === 0) {
      // Hide window when no notifications
      appWindow.hide();
      return;
    }

    const totalHeight = VERTICAL_PADDING * 2 + notifications.length * BANNER_HEIGHT + (notifications.length - 1) * BANNER_GAP;
    const width = 380 + HORIZONTAL_PADDING * 2;

    appWindow.setSize({ width, height: totalHeight });
    appWindow.show();
    appWindow.setAlwaysOnTop(true);
  }

  function handleClose(id: string) {
    window.__TAURI_INTERNALS__.invoke('hide_notification', { id });
  }

  function handleSnooze(id: string, minutes: number) {
    window.__TAURI_INTERNALS__.invoke('snooze_notification', { id, minutes });
  }

  function formatTime(timestamp?: number) {
    if (!timestamp) return '';
    const date = new Date(timestamp);
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
</script>

<div class="notification-container">
  {#each notifications as notification (notification.id)}
    <div
      class="notification-banner"
      style="transform: translateY({notification.index * (BANNER_HEIGHT + BANNER_GAP)}px)"
      role="alert"
      aria-live="polite"
    >
      <div class="notification-content">
        <div class="notification-header">
          <div class="notification-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
              <polyline points="12 6 12 12 16 14" />
            </svg>
          </div>
          <div class="notification-title">{notification.title}</div>
          <button
            class="notification-close"
            onclick={() => handleClose(notification.id)}
            aria-label="Close notification"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <line x1="18" y1="6" x2="6" y2="18" />
              <line x1="6" y1="6" x2="18" y2="18" />
            </svg>
          </button>
        </div>

        <div class="notification-body">{notification.body}</div>

        <div class="notification-footer">
          <span class="notification-time">{formatTime(notification.timestamp)}</span>

          <div class="snooze-dropdown">
            <button class="snooze-btn" aria-label="Snooze notification">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="12" cy="12" r="10" />
                <polyline points="12 6 12 12 16 14" />
              </svg>
              <span>Snooze</span>
            </button>

            <div class="snooze-menu">
              <button class="snooze-option" onclick={() => handleSnooze(notification.id, 5)}>
                5 min
              </button>
              <button class="snooze-option" onclick={() => handleSnooze(notification.id, 10)}>
                10 min
              </button>
              <button class="snooze-option" onclick={() => handleSnooze(notification.id, 30)}>
                30 min
              </button>
              <button class="snooze-option" onclick={() => handleSnooze(notification.id, 60)}>
                1 hour
              </button>
            </div>
          </div>
        </div>
      </div>

      <div class="notification-progress">
        <div class="notification-progress-bar"></div>
      </div>
    </div>
  {/each}
</div>

<style>
  .notification-container {
    position: absolute;
    top: 0;
    right: 0;
    width: 380px;
    padding: 20px;
  }

  .notification-banner {
    position: absolute;
    top: 0;
    right: 0;
    width: 100%;
    height: 140px;
    background: rgba(255, 255, 255, 0.95);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border-radius: 12px;
    box-shadow:
      0 4px 24px rgba(0, 0, 0, 0.15),
      0 1px 3px rgba(0, 0, 0, 0.1),
      inset 0 1px 0 rgba(255, 255, 255, 0.7);
    border: 1px solid rgba(0, 0, 0, 0.08);
    overflow: hidden;
    transition: transform 0.3s cubic-bezier(0.4, 0, 0.2, 1), opacity 0.3s;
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

  .snooze-dropdown:hover .snooze-menu {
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
