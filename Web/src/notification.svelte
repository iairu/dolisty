<script lang="ts">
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

      // Listen for notification mode changes
      const unlistenMode = await listen('notification://mode-change', (event) => {
        const newMode = event.payload?.mode || 'timeout';
        notificationMode = newMode;
        if (notificationMode === 'manual') {
          if (autoHideTimeout) {
            clearTimeout(autoHideTimeout);
            autoHideTimeout = null;
          }
        } else {
          startAutoHide();
        }
      });
      unlistenFunctions.push(unlistenMode);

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
      // Try to parse body as rich metadata payload from NotificationQueueService
      let richData = null;
      let displayBody = data.body;
      
      try {
        if (data.body && data.body.startsWith('{')) {
          richData = JSON.parse(data.body);
          displayBody = ''; // Clear default body if parsing rich UI payload
        }
      } catch (e) {
        // Fallback to text body
      }
      
      notifications = [...notifications, { ...data, body: displayBody, richData, index: notifications.length }];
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

  function handleComplete(e, notification) {
    e.stopPropagation();
    try {
      if (notification.richData && notification.richData.taskId) {
        // Trigger completion logic in main app window
        const { invoke } = window.__TAURI_INTERNALS__;
        
        // Use Tauri's event emission to send back to the main window
        const appWindow = getCurrentWindow();
        appWindow.emit('notification://action', { 
            action: 'complete', 
            taskId: notification.richData.taskId 
        });
      }
    } catch (e) {
      console.error('[NotificationWindow] Failed to complete task:', e);
    }
    
    // Auto-close notification visually immediately
    hideNotification(notification.id);
  }

  // Define sparkle effect
  function triggerSparkles(e, priorityColor) {
      e.stopPropagation();
      // Only run visual effects
      const btn = e.currentTarget;
      const rect = btn.getBoundingClientRect();
      const x = rect.left + rect.width / 2;
      const y = rect.top + rect.height / 2;
      
      // Basic fallback sparkles since we can't reliably import SparklesService in the secondary window
      for(let i=0; i<8; i++) {
        const drop = document.createElement('div');
        const angle = (Math.PI * 2 * i) / 8;
        const velocity = 20 + Math.random() * 20;
        
        drop.style.position = 'absolute';
        drop.style.left = `${x}px`;
        drop.style.top = `${y}px`;
        drop.style.width = '4px';
        drop.style.height = '4px';
        drop.style.borderRadius = '50%';
        drop.style.backgroundColor = priorityColor || 'var(--color-primary)';
        drop.style.pointerEvents = 'none';
        drop.style.zIndex = '9999';
        
        document.body.appendChild(drop);
        
        const tx = Math.cos(angle) * velocity;
        const ty = Math.sin(angle) * velocity - 10;
        
        drop.animate([
            { transform: 'translate(-50%, -50%) scale(1)', opacity: 1 },
            { transform: `translate(calc(-50% + ${tx}px), calc(-50% + ${ty}px)) scale(0)`, opacity: 0 }
        ], {
            duration: 600 + Math.random() * 400,
            easing: 'cubic-bezier(0.25, 1, 0.5, 1)',
            fill: 'forwards'
        }).onfinish = () => drop.remove();
      }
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
          {#if notification.richData}
              <button class="checkbox"
                      style="--priority-color: var(--color-priority-{notification.richData.priority}); --priority-bg: color-mix(in srgb, var(--color-priority-{notification.richData.priority}) 15%, transparent)"
                      onclick={(e) => { 
                          triggerSparkles(e, `var(--color-priority-${notification.richData.priority})`); 
                          handleComplete(e, notification); 
                      }}
                      aria-label="Complete task">
                  <div class="checkbox-inner">
                      <svg width="12" height="12" viewBox="0 0 24 24" class="check-icon">
                          <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
                      </svg>
                  </div>
              </button>
          {:else}
              <div class="notification-icon">🔔</div>
          {/if}

          <div class="notification-title" title={notification.title}>{notification.title}</div>
          
          <button
            class="notification-close"
            class:visible={true}
            onclick={(e) => { e.stopPropagation(); handleClose(notification.id); }}
            aria-label="Close notification"
          >
            ✕
          </button>
        </div>

        {#if notification.body}
            <div class="notification-body">{notification.body}</div>
        {/if}

        {#if notification.richData}
            <div class="notification-meta" style="flex: 1; display: flex; align-items: center; gap: 8px; font-size: 11px; margin-bottom: 6px;">
                {#if notification.richData.projectName}
                    <span class="project-tag">#{notification.richData.projectName}</span>
                {/if}
                {#if notification.richData.dateStr}
                    <span class="date" style="color: var(--color-text-secondary);">📅 {notification.richData.dateStr}</span>
                {/if}
                {#if notification.richData.timeStr}
                    <span class="time" style="color: var(--color-text-secondary);">🕐 {notification.richData.timeStr}</span>
                {/if}
            </div>
        {/if}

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

  .checkbox {
      width: 22px;
      height: 22px;
      border-radius: 4px; /* match UI */
      border: 1.5px solid var(--priority-color, var(--color-primary));
      background: var(--priority-bg, transparent);
      padding: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      color: white;
      transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
      flex-shrink: 0;
      cursor: pointer;
  }

  .checkbox-inner {
      width: 100%;
      height: 100%;
      border-radius: 2px;
      background-color: transparent;
      display: flex;
      align-items: center;
      justify-content: center;
      transition: background-color 0.2s ease;
  }

  .checkbox:hover .checkbox-inner {
      background-color: var(--priority-bg);
  }

  .checkbox:hover .check-icon {
      opacity: 1;
      color: var(--priority-color);
      transform: scale(1);
  }

  .check-icon {
      opacity: 0;
      transform: scale(0.5);
      transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  }
  
  .project-tag {
      font-size: 10px;
      color: var(--button-text, #ffffff);
      background: var(--button-bg, #333333);
      border: 1px solid var(--color-border, #444444);
      padding: 2px 6px;
      border-radius: 4px;
      white-space: nowrap;
      flex-shrink: 0;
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
