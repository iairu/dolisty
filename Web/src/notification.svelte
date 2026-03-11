<script>
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  const BANNER_HEIGHT = 120;
  const BANNER_GAP = 10;
  const AUTO_HIDE_DELAY = 8000;
  const H_PADDING = 15;
  const V_PADDING = 15;

  let notifications = $state([]);
  const appWindow = getCurrentWindow();
  let autoHideTimeout = null;
  let hoveredNotification = $state(null);
  let currentTheme = 'light';
  let mountStartTime = Date.now();

  let unlistenFunctions = [];

  onMount(async () => {
    console.log('[NotificationWindow] Mounted, time:', Date.now() - mountStartTime, 'ms');

    // Get initial theme - check multiple sources
    currentTheme = document.documentElement.getAttribute('data-theme') || 
                   localStorage.getItem('theme') || 
                   'dark';
    console.log('[NotificationWindow] Initial theme:', currentTheme);
    document.documentElement.setAttribute('data-theme', currentTheme);

    try {
      // Check for notification data in URL parameters
      const urlParams = new URLSearchParams(window.location.search);
      const title = urlParams.get('title');
      const body = urlParams.get('body');
      const id = urlParams.get('id');
      const timestamp = urlParams.get('timestamp');
      
      console.log('[NotificationWindow] URL params:', { title, body, id, timestamp });
      
      if (title && body && id) {
        console.log('[NotificationWindow] Creating notification from URL params');
        showNotification({
          id,
          title: decodeURIComponent(title),
          body: decodeURIComponent(body),
          timestamp: timestamp ? parseInt(timestamp) : Date.now()
        });
      }

      // Listen for notification events (for subsequent notifications)
      const unlistenShow = await listen('notification://show', (event) => {
        console.log('[NotificationWindow] Received show event:', event.payload);
        showNotification(event.payload);
      });
      unlistenFunctions.push(unlistenShow);

      // Listen for navigate event (when reusing existing window)
      const unlistenNavigate = await listen('notification://navigate', (event) => {
        console.log('[NotificationWindow] Received navigate event:', event.payload);
        // Parse the URL and extract notification data
        const url = event.payload;
        const urlParams = new URLSearchParams(url.split('?')[1] || '');
        const title = urlParams.get('title');
        const body = urlParams.get('body');
        const id = urlParams.get('id');
        const timestamp = urlParams.get('timestamp');
        
        if (title && body && id) {
          console.log('[NotificationWindow] Creating notification from navigate event');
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
        console.log('[NotificationWindow] Received hide event:', event.payload);
        const id = event.payload?.id || event.payload;
        if (id) {
          hideNotification(id);
        }
      });
      unlistenFunctions.push(unlistenHide);

      const unlistenHideAll = await listen('notification://hide-all', () => {
        console.log('[NotificationWindow] Received hide-all event');
        hideAllNotifications();
      });
      unlistenFunctions.push(unlistenHideAll);

      const unlistenTheme = await listen('theme://change', (event) => {
        console.log('[NotificationWindow] Theme change:', event.payload?.theme);
        const newTheme = event.payload?.theme || 'dark';
        currentTheme = newTheme;
        document.documentElement.setAttribute('data-theme', newTheme);
      });
      unlistenFunctions.push(unlistenTheme);

      console.log('[NotificationWindow] Ready to receive notifications');

    } catch (error) {
      console.error('[NotificationWindow] Error during mount:', error);
    }

    // Return cleanup function
    return () => {
      console.log('[NotificationWindow] Cleanup');
      unlistenFunctions.forEach(fn => fn());
      if (autoHideTimeout) clearTimeout(autoHideTimeout);
    };
  });

  function startAutoHide() {
    if (autoHideTimeout) clearTimeout(autoHideTimeout);
    if (hoveredNotification) return;
    
    autoHideTimeout = setTimeout(() => {
      hideAllNotifications();
    }, AUTO_HIDE_DELAY);
  }

  function showNotification(data) {
    console.log('[NotificationWindow] showNotification called:', data.id);
    const exists = notifications.find(n => n.id === data.id);
    if (!exists) {
      notifications = [...notifications, { ...data, index: notifications.length }];
      console.log('[NotificationWindow] Added notification, count:', notifications.length);
    }
    updateWindowSize();
    startAutoHide();
  }

  function hideNotification(id) {
    console.log('[NotificationWindow] hideNotification:', id);
    if (!id) return;
    notifications = notifications.filter(n => n.id !== id).map((n, i) => ({ ...n, index: i }));
    updateWindowSize();
  }

  function hideAllNotifications() {
    console.log('[NotificationWindow] hideAllNotifications');
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
      autoHideTimeout = null;
    }
    notifications = [];
    updateWindowSize();
  }

  function updateWindowSize() {
    console.log('[NotificationWindow] updateWindowSize, count:', notifications.length);
    
    if (notifications.length === 0) {
      console.log('[NotificationWindow] Hiding window');
      appWindow.hide();
      return;
    }

    // Larger size to accommodate snooze menu
    const totalHeight = V_PADDING * 2 + notifications.length * BANNER_HEIGHT + (notifications.length - 1) * BANNER_GAP;
    const width = 380;

    console.log('[NotificationWindow] Setting size:', width, 'x', totalHeight);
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
    console.log('[NotificationWindow] handleClose:', id);
    if (!id) return;
    window.__TAURI_INTERNALS__.invoke('hide_notification', { id });
  }

  function handleSnooze(id, minutes) {
    console.log('[NotificationWindow] handleSnooze:', id, minutes);
    if (!id) return;
    window.__TAURI_INTERNALS__.invoke('snooze_notification', { id, minutes });
    // Also hide the notification locally
    hideNotification(id);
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
            class:visible={hoveredNotification === notification.id}
            onclick={(e) => { e.stopPropagation(); handleClose(notification.id); }}
          >
            ✕
          </button>
        </div>

        <div class="notification-body">{notification.body}</div>

        <div class="notification-footer">
          <span class="notification-time">{formatTime(notification.timestamp)}</span>

          <div class="snooze-container">
            <button class="snooze-btn">⏱ Snooze</button>
            <div class="snooze-menu">
              <button onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 5); }}>5 min</button>
              <button onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 10); }}>10 min</button>
              <button onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 30); }}>30 min</button>
              <button onclick={(e) => { e.stopPropagation(); handleSnooze(notification.id, 60); }}>1 hour</button>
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
    width: 320px;
    padding: 15px;
  }

  .notification-banner {
    position: absolute;
    top: 0;
    right: 0;
    width: 100%;
    height: 120px;
    background: var(--color-bg-base, rgba(255, 255, 255, 0.95));
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border-radius: 10px;
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.15);
    border: 1px solid var(--color-border, rgba(0, 0, 0, 0.08));
    overflow: visible;
    transition: transform 0.3s ease;
    cursor: default;
  }

  .notification-content {
    padding: 10px 12px;
    pointer-events: none;
  }

  .notification-content > * {
    pointer-events: auto;
  }

  .notification-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .notification-icon {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, var(--color-primary, #667eea), #764ba2);
    border-radius: 6px;
    font-size: 14px;
  }

  .notification-title {
    flex: 1;
    font-size: 13px;
    font-weight: 600;
    color: var(--color-text-primary, #1a1a1a);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .notification-close {
    width: 20px;
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    color: var(--color-text-secondary, #666);
    transition: all 0.15s;
    opacity: 0;
    font-size: 14px;
  }

  .notification-close.visible {
    opacity: 1;
  }

  .notification-close:hover {
    background: var(--color-bg-hover, rgba(0, 0, 0, 0.05));
    color: var(--color-text-primary, #333);
  }

  .notification-body {
    font-size: 12px;
    line-height: 1.4;
    color: var(--color-text-secondary, #444);
    margin-bottom: 8px;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .notification-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .notification-time {
    font-size: 10px;
    color: var(--color-text-secondary, #888);
    opacity: 0.7;
  }

  .snooze-container {
    position: relative;
  }

  .snooze-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    font-size: 11px;
    font-weight: 500;
    color: var(--color-primary, #667eea);
    background: color-mix(in srgb, var(--color-primary, #667eea) 10%, transparent);
    border: none;
    border-radius: 4px;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .snooze-btn:hover {
    background: color-mix(in srgb, var(--color-primary, #667eea) 15%, transparent);
  }

  .snooze-menu {
    position: absolute;
    bottom: calc(100% + 5px);
    left: 0;
    min-width: 100px;
    background: var(--color-bg-base, white);
    border-radius: 6px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.2);
    border: 1px solid var(--color-border, rgba(0, 0, 0, 0.1));
    padding: 4px;
    z-index: 100000;
    opacity: 0;
    transform: translateY(10px);
    pointer-events: none;
    transition: opacity 0.15s, transform 0.15s;
  }

  .snooze-container:hover .snooze-menu {
    opacity: 1;
    transform: translateY(0);
    pointer-events: auto;
  }

  .snooze-menu button {
    display: block;
    width: 100%;
    padding: 6px 10px;
    font-size: 12px;
    text-align: left;
    color: var(--color-text-primary, #333);
    background: transparent;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .snooze-menu button:hover {
    background: color-mix(in srgb, var(--color-primary, #667eea) 10%, transparent);
    color: var(--color-primary, #667eea);
  }

  .notification-progress {
    height: 2px;
    background: var(--color-bg-hover, rgba(0, 0, 0, 0.05));
    overflow: hidden;
  }

  .notification-progress-bar {
    height: 100%;
    width: 100%;
    background: linear-gradient(90deg, var(--color-primary, #667eea), #764ba2);
    animation: progress 8s linear forwards;
  }

  @keyframes progress {
    from { width: 100%; }
    to { width: 0%; }
  }

  /* Dark themes */
  :root[data-theme="dark"] .notification-banner,
  :root[data-theme="dracula"] .notification-banner,
  :root[data-theme="nord"] .notification-banner,
  :root[data-theme="matrix"] .notification-banner,
  :root[data-theme="cyberpunk"] .notification-banner {
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.4);
  }

  /* Matrix theme */
  :root[data-theme="matrix"] .notification-banner {
    background: rgba(0, 20, 0, 0.95);
    border: 1px solid #00ff00;
  }
  :root[data-theme="matrix"] .notification-title { color: #00ff00; }
  :root[data-theme="matrix"] .notification-body { color: #00cc00; }
  :root[data-theme="matrix"] .notification-time { color: #00aa00; }
  :root[data-theme="matrix"] .snooze-btn { color: #00ff00; background: rgba(0, 255, 0, 0.1); }
  :root[data-theme="matrix"] .snooze-menu { background: rgba(0, 20, 0, 0.95); border-color: #00ff00; }
  :root[data-theme="matrix"] .snooze-menu button { color: #00ff00; }
  :root[data-theme="matrix"] .notification-progress { background: rgba(0, 255, 0, 0.2); }
  :root[data-theme="matrix"] .notification-progress-bar { background: #00ff00; }

  /* Cyberpunk theme */
  :root[data-theme="cyberpunk"] .notification-banner {
    background: rgba(10, 10, 30, 0.95);
    border: 1px solid #ff00ff;
    box-shadow: 0 0 20px rgba(255, 0, 255, 0.3);
  }
  :root[data-theme="cyberpunk"] .notification-progress-bar {
    background: linear-gradient(90deg, #ff00ff, #00ffff);
  }

  /* Retro98 theme */
  :root[data-theme="retro98"] .notification-banner {
    background: var(--color-bg-base, #c0c0c0);
    border: 2px solid var(--color-text-primary, #000);
    box-shadow: none;
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }
  :root[data-theme="retro98"] .notification-icon {
    background: var(--color-primary, #000080);
    border-radius: 0;
  }
  :root[data-theme="retro98"] .notification-close {
    border: 1px solid var(--color-text-primary, #000);
  }
</style>
