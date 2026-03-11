<script>
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  const BANNER_HEIGHT = 140;
  const BANNER_GAP = 10;
  const AUTO_HIDE_DELAY = 8000;
  const H_PADDING = 5;
  const V_PADDING = 5;

  let notifications = $state([]);
  const appWindow = getCurrentWindow();
  let autoHideTimeout = null;
  let hoveredNotification = $state(null);
  let currentTheme = 'dark';
  let mountStartTime = Date.now();
  let progressKey = $state(0);
  let notificationMode = 'timeout'; // 'timeout' or 'manual'

  let unlistenFunctions = [];

  onMount(async () => {
    // Get initial theme from main window via localStorage or default
    try {
      const storedTheme = localStorage.getItem('theme');
      currentTheme = storedTheme || 'dark';
      document.documentElement.setAttribute('data-theme', currentTheme);
    } catch (e) {
      // Ignore theme read errors
    }

    try {
      // Check for notification data in URL parameters
      const urlParams = new URLSearchParams(window.location.search);
      const title = urlParams.get('title');
      const body = urlParams.get('body');
      const id = urlParams.get('id');
      const timestamp = urlParams.get('timestamp');
      const mode = urlParams.get('mode');
      
      // Set notification mode from URL or default to timeout
      if (mode === 'manual') {
        notificationMode = 'manual';
      } else {
        notificationMode = 'timeout';
      }

      if (title && body && id) {
        showNotification({
          id,
          title: decodeURIComponent(title),
          body: decodeURIComponent(body),
          timestamp: timestamp ? parseInt(timestamp) : Date.now()
        });
      }

      // Listen for notification events (for subsequent notifications)
      const unlistenShow = await listen('notification://show', (event) => {
        showNotification(event.payload);
      });
      unlistenFunctions.push(unlistenShow);

      // Listen for navigate event (when reusing existing window)
      const unlistenNavigate = await listen('notification://navigate', (event) => {
        const url = event.payload;
        const urlParams = new URLSearchParams(url.split('?')[1] || '');
        const title = urlParams.get('title');
        const body = urlParams.get('body');
        const id = urlParams.get('id');
        const timestamp = urlParams.get('timestamp');
        const mode = urlParams.get('mode');

        // Update notification mode if provided
        if (mode === 'manual') {
          notificationMode = 'manual';
        } else {
          notificationMode = 'timeout';
        }

        if (title && body && id) {
          showNotification({
            id,
            title: decodeURIComponent(title),
            body: decodeURIComponent(body),
            timestamp: timestamp ? parseInt(timestamp) : Date.now()
          });
        }
      });
      unlistenFunctions.push(unlistenNavigate);

      const unlistenHide = await listen('notification://hide', (event) => {
        const id = event.payload?.id || event.payload;
        if (id) {
          hideNotification(id);
        }
      });
      unlistenFunctions.push(unlistenHide);

      const unlistenHideAll = await listen('notification://hide-all', () => {
        hideAllNotifications();
      });
      unlistenFunctions.push(unlistenHideAll);

      const unlistenTheme = await listen('theme://change', (event) => {
        const newTheme = event.payload?.theme || 'dark';
        currentTheme = newTheme;
        document.documentElement.setAttribute('data-theme', newTheme);
      });
      unlistenFunctions.push(unlistenTheme);

    } catch (error) {
      console.error('[NotificationWindow] Error during mount:', error);
    }

    // Return cleanup function
    return () => {
      unlistenFunctions.forEach(fn => fn());
      if (autoHideTimeout) clearTimeout(autoHideTimeout);
    };
  });

  function startAutoHide() {
    // Skip auto-hide in manual mode
    if (notificationMode === 'manual') {
      return;
    }
    
    if (autoHideTimeout) clearTimeout(autoHideTimeout);
    if (hoveredNotification) return;
    
    progressKey++;
    
    autoHideTimeout = setTimeout(() => {
      hideAllNotifications();
    }, AUTO_HIDE_DELAY);
  }

  function showNotification(data) {
    const exists = notifications.find(n => n.id === data.id);
    if (!exists) {
      notifications = [...notifications, { ...data, index: notifications.length }];
    }
    updateWindowSize();
    startAutoHide();
  }

  function hideNotification(id) {
    if (!id) return;
    notifications = notifications.filter(n => n.id !== id).map((n, i) => ({ ...n, index: i }));
    updateWindowSize();
  }

  function hideAllNotifications() {
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
      autoHideTimeout = null;
    }
    notifications = [];
    updateWindowSize();
  }

  function updateWindowSize() {
    if (notifications.length === 0) {
      appWindow.hide();
      return;
    }

    const totalHeight = V_PADDING * 2 + notifications.length * BANNER_HEIGHT + (notifications.length - 1) * BANNER_GAP;
    const width = 380;

    appWindow.setSize({ width: Math.floor(width), height: Math.floor(totalHeight) });
    appWindow.show();
    appWindow.setAlwaysOnTop(true);
    startAutoHide();
  }

  function handleMouseEnter(id) {
    hoveredNotification = id;
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
      autoHideTimeout = null;
    }
  }

  function handleMouseLeave() {
    hoveredNotification = null;
    startAutoHide();
  }

  function handleClose(id) {
    if (!id) return;
    hideNotification(id);
  }

  function handleSnooze(id, minutes) {
    if (!id) return;
    hideNotification(id);
    try {
      window.__TAURI_INTERNALS__.invoke('snooze_notification', { id, minutes });
    } catch (e) {
      // Ignore snooze backend errors
    }
  }

  function formatTime(timestamp) {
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
      onmouseenter={() => handleMouseEnter(notification.id)}
      onmouseleave={handleMouseLeave}
    >
      <div class="notification-content">
        <div class="notification-header">
          <div class="notification-icon">🔔</div>
          <div class="notification-title">{notification.title}</div>
          <button
            class="notification-close"
            class:visible={true}
            onclick={(e) => { e.stopPropagation(); handleClose(notification.id); }}
            aria-label="Close notification"
          >
            ✕
          </button>
        </div>

        <div class="notification-body">{notification.body}</div>

        <div class="notification-footer">
          <span class="notification-time">{formatTime(notification.timestamp)}</span>

          <div class="snooze-buttons">
            <button class="snooze-btn" onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 5); }}>5m</button>
            <button class="snooze-btn" onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 10); }}>10m</button>
            <button class="snooze-btn" onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 30); }}>30m</button>
            <button class="snooze-btn" onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 60); }}>1h</button>
          </div>
        </div>
      </div>
    </div>
  {/each}
</div>

<style>
  * {
    box-sizing: border-box;
  }

  html, body, #app {
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0;
    background: var(--color-bg-base, #1e1e1e);
    color: var(--color-text-primary, #ffffff);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
  }

  .notification-container {
    position: absolute;
    top: 0;
    right: 0;
    width: 380px;
    padding: 5px;
  }

  .notification-banner {
    position: absolute;
    top: 0;
    right: 0;
    width: 100%;
    height: 140px;
    background: transparent;
    border-radius: 0;
    border: none;
    overflow: visible;
    transition: transform 0.3s ease;
    cursor: default;
  }

  .notification-content {
    padding: 10px 8px;
    pointer-events: none;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: transparent;
    border-radius: 0;
  }

  .notification-content > * {
    pointer-events: auto;
  }

  .notification-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
    flex-shrink: 0;
  }

  .notification-icon {
    width: 26px;
    height: 26px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-primary, #db4c3f);
    border-radius: 5px;
    font-size: 14px;
    color: var(--color-text-on-primary, white);
  }

  .notification-title {
    flex: 1;
    font-size: 13px;
    font-weight: 600;
    color: var(--color-text-primary, #ffffff);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .notification-close {
    width: 22px;
    height: 22px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    color: var(--color-text-secondary, #888);
    transition: background-color 0.15s, color 0.15s;
    font-size: 16px;
    padding: 0;
    margin: 0;
  }

  .notification-close:hover {
    background: var(--color-bg-hover, rgba(255, 255, 255, 0.1));
    color: var(--color-text-primary, #fff);
  }

  .notification-body {
    font-size: 12px;
    line-height: 1.35;
    color: var(--color-text-secondary, #a3a3a3);
    margin-bottom: 6px;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    flex: 1;
  }

  .notification-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-shrink: 0;
  }

  .notification-time {
    font-size: 10px;
    color: var(--color-text-secondary, #888);
    opacity: 0.7;
  }

  .snooze-buttons {
    display: flex;
    gap: 4px;
  }

  .snooze-btn {
    padding: 3px 8px;
    font-size: 11px;
    font-weight: 500;
    color: var(--color-primary, #db4c3f);
    background: color-mix(in srgb, var(--color-primary, #db4c3f) 12%, transparent);
    border: none;
    border-radius: 4px;
    cursor: pointer;
    transition: background-color 0.15s;
    white-space: nowrap;
  }

  .snooze-btn:hover {
    background: color-mix(in srgb, var(--color-primary, #db4c3f) 25%, transparent);
  }

  /* ========== THEME SUPPORT ========== */
  /* All themes use design system CSS variables, so no theme-specific overrides needed */
  /* The notification window automatically inherits: */
  /* - --color-bg-base for background */
  /* - --color-text-primary for title text */
  /* - --color-text-secondary for body text and time */
  /* - --color-primary for icon and snooze buttons */
  /* - --color-bg-hover for hover states */
</style>
