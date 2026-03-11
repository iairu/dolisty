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
    console.log('[NotificationWindow] Mounted, time:', Date.now() - mountStartTime, 'ms');

    // Get initial theme from main window via localStorage or default
    try {
      const storedTheme = localStorage.getItem('theme');
      currentTheme = storedTheme || 'dark';
      console.log('[NotificationWindow] Initial theme:', currentTheme);
      document.documentElement.setAttribute('data-theme', currentTheme);
    } catch (e) {
      console.log('[NotificationWindow] Could not read theme, using default:', currentTheme);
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
        console.log('[NotificationWindow] Manual close mode');
      } else {
        notificationMode = 'timeout';
        console.log('[NotificationWindow] Timeout mode');
      }
      
      console.log('[NotificationWindow] URL params:', { title, body, id, timestamp, mode });
      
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
          console.log('[NotificationWindow] Manual close mode (from navigate)');
        } else {
          notificationMode = 'timeout';
          console.log('[NotificationWindow] Timeout mode (from navigate)');
        }
        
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

    const totalHeight = V_PADDING * 2 + notifications.length * BANNER_HEIGHT + (notifications.length - 1) * BANNER_GAP;
    const width = 380;

    console.log('[NotificationWindow] Setting size:', width, 'x', totalHeight);
    appWindow.setSize({ width: Math.floor(width), height: Math.floor(totalHeight) });
    appWindow.show();
    appWindow.setAlwaysOnTop(true);
    startAutoHide();
  }

  function handleMouseEnter(id) {
    console.log('[NotificationWindow] Mouse enter, pausing auto-hide');
    hoveredNotification = id;
    if (autoHideTimeout) {
      clearTimeout(autoHideTimeout);
      autoHideTimeout = null;
    }
  }

  function handleMouseLeave() {
    console.log('[NotificationWindow] Mouse leave, resuming auto-hide');
    hoveredNotification = null;
    startAutoHide();
  }

  function handleClose(id) {
    console.log('[NotificationWindow] handleClose:', id);
    if (!id) return;
    hideNotification(id);
  }

  function handleSnooze(id, minutes) {
    console.log('[NotificationWindow] handleSnooze:', id, minutes);
    if (!id) return;
    hideNotification(id);
    try {
      window.__TAURI_INTERNALS__.invoke('snooze_notification', { id, minutes });
    } catch (e) {
      console.log('[NotificationWindow] Snooze backend call failed:', e);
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
    background: var(--notification-bg, rgba(30, 30, 30, 0.95));
    border-radius: 8px;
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
    background: var(--color-primary, #667eea);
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
    color: var(--color-primary, #88a1ff);
    background: color-mix(in srgb, var(--color-primary, #667eea) 12%, transparent);
    border: none;
    border-radius: 4px;
    cursor: pointer;
    transition: background-color 0.15s;
    white-space: nowrap;
  }

  .snooze-btn:hover {
    background: color-mix(in srgb, var(--color-primary, #667eea) 25%, transparent);
  }

  /* ========== THEME SUPPORT ========== */
  
  /* Dark theme (default) */
  :root[data-theme="dark"] .notification-content {
    --notification-bg: rgba(30, 30, 30, 0.95);
  }
  :root[data-theme="dark"] .notification-title { color: #ffffff; }
  :root[data-theme="dark"] .notification-body { color: #a3a3a3; }
  :root[data-theme="dark"] .notification-time { color: #888; }
  :root[data-theme="dark"] .notification-close { color: #888; }
  :root[data-theme="dark"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }
  :root[data-theme="dark"] .snooze-btn { color: #88a1ff; background: rgba(102, 126, 234, 0.12); }
  :root[data-theme="dark"] .snooze-btn:hover { background: rgba(102, 126, 234, 0.25); }

  /* Nord theme */
  :root[data-theme="nord"] .notification-content {
    --notification-bg: rgba(46, 52, 64, 0.95);
  }
  :root[data-theme="nord"] .notification-title { color: #d8dee9; }
  :root[data-theme="nord"] .notification-body { color: #e5e9f0; }
  :root[data-theme="nord"] .notification-time { color: #4c566a; }
  :root[data-theme="nord"] .notification-icon { background: #88c0d0; color: #2e3440; }
  :root[data-theme="nord"] .snooze-btn { color: #88c0d0; background: rgba(136, 192, 208, 0.12); }
  :root[data-theme="nord"] .snooze-btn:hover { background: rgba(136, 192, 208, 0.25); }
  :root[data-theme="nord"] .notification-close { color: #888; }
  :root[data-theme="nord"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Dracula theme */
  :root[data-theme="dracula"] .notification-content {
    --notification-bg: rgba(40, 42, 54, 0.95);
  }
  :root[data-theme="dracula"] .notification-title { color: #f8f8f2; }
  :root[data-theme="dracula"] .notification-body { color: #e0e0e0; }
  :root[data-theme="dracula"] .notification-time { color: #6272a4; }
  :root[data-theme="dracula"] .notification-icon { background: #bd93f9; color: #282a36; }
  :root[data-theme="dracula"] .snooze-btn { color: #bd93f9; background: rgba(189, 147, 249, 0.12); }
  :root[data-theme="dracula"] .snooze-btn:hover { background: rgba(189, 147, 249, 0.25); }
  :root[data-theme="dracula"] .notification-close { color: #888; }
  :root[data-theme="dracula"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Ocean theme */
  :root[data-theme="ocean"] .notification-content {
    --notification-bg: rgba(26, 26, 46, 0.95);
  }
  :root[data-theme="ocean"] .notification-title { color: #eaeaea; }
  :root[data-theme="ocean"] .notification-body { color: #c5c5c5; }
  :root[data-theme="ocean"] .notification-time { color: #0f3460; }
  :root[data-theme="ocean"] .notification-icon { background: #00adb5; color: #1a1a2e; }
  :root[data-theme="ocean"] .snooze-btn { color: #00adb5; background: rgba(0, 173, 181, 0.12); }
  :root[data-theme="ocean"] .snooze-btn:hover { background: rgba(0, 173, 181, 0.25); }
  :root[data-theme="ocean"] .notification-close { color: #888; }
  :root[data-theme="ocean"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Matrix theme */
  :root[data-theme="matrix"] .notification-content {
    --notification-bg: rgba(0, 16, 0, 0.95);
  }
  :root[data-theme="matrix"] .notification-title { color: #00ff00; }
  :root[data-theme="matrix"] .notification-body { color: #00cc00; }
  :root[data-theme="matrix"] .notification-time { color: #008800; }
  :root[data-theme="matrix"] .notification-icon { background: #00ff00; color: #000; }
  :root[data-theme="matrix"] .snooze-btn { color: #00ff00; background: rgba(0, 255, 0, 0.12); }
  :root[data-theme="matrix"] .snooze-btn:hover { background: rgba(0, 255, 0, 0.25); }
  :root[data-theme="matrix"] .notification-close { color: #00ff00; }
  :root[data-theme="matrix"] .notification-close:hover { background: rgba(0, 255, 0, 0.2); color: #00ff00; }

  /* Cyberpunk theme */
  :root[data-theme="cyberpunk"] .notification-content {
    --notification-bg: rgba(10, 10, 30, 0.95);
  }
  :root[data-theme="cyberpunk"] .notification-title { color: #00ffff; }
  :root[data-theme="cyberpunk"] .notification-body { color: #ff69b4; }
  :root[data-theme="cyberpunk"] .notification-time { color: #ff00ff; }
  :root[data-theme="cyberpunk"] .notification-icon { background: linear-gradient(135deg, #ff00ff, #00ffff); }
  :root[data-theme="cyberpunk"] .snooze-btn { color: #00ffff; background: rgba(0, 255, 255, 0.12); }
  :root[data-theme="cyberpunk"] .snooze-btn:hover { background: rgba(0, 255, 255, 0.25); }
  :root[data-theme="cyberpunk"] .notification-close { color: #ff00ff; }
  :root[data-theme="cyberpunk"] .notification-close:hover { background: rgba(255, 0, 255, 0.2); color: #fff; }

  /* Retro98 theme */
  :root[data-theme="retro98"] .notification-content {
    --notification-bg: #c0c0c0;
    border: 2px solid #000;
    border-radius: 0;
  }
  :root[data-theme="retro98"] .notification-title { color: #000; }
  :root[data-theme="retro98"] .notification-body { color: #000; }
  :root[data-theme="retro98"] .notification-time { color: #333; }
  :root[data-theme="retro98"] .notification-icon { background: #000080; border-radius: 0; }
  :root[data-theme="retro98"] .snooze-btn { color: #000; background: #c0c0c0; border: 1px solid #000; border-radius: 0; }
  :root[data-theme="retro98"] .notification-close { color: #000; border: 1px solid #000; border-radius: 0; }
  :root[data-theme="retro98"] .notification-close:hover { background: #000; color: #fff; }

  /* RetroXP theme */
  :root[data-theme="retroXP"] .notification-content {
    --notification-bg: #245DDA;
  }
  :root[data-theme="retroXP"] .notification-title { color: #fff; }
  :root[data-theme="retroXP"] .notification-body { color: #e0e0e0; }
  :root[data-theme="retroXP"] .notification-time { color: #c0d0ff; }
  :root[data-theme="retroXP"] .notification-icon { background: linear-gradient(135deg, #3c8fff, #1a4a9a); }
  :root[data-theme="retroXP"] .snooze-btn { color: #fff; background: rgba(255, 255, 255, 0.2); }
  :root[data-theme="retroXP"] .notification-close { color: #fff; }
  :root[data-theme="retroXP"] .notification-close:hover { background: rgba(255, 255, 255, 0.3); }

  /* Solarized theme */
  :root[data-theme="solarized"] .notification-content {
    --notification-bg: rgba(0, 43, 54, 0.95);
  }
  :root[data-theme="solarized"] .notification-title { color: #839496; }
  :root[data-theme="solarized"] .notification-body { color: #93a1a1; }
  :root[data-theme="solarized"] .notification-time { color: #586e75; }
  :root[data-theme="solarized"] .notification-icon { background: #268bd2; }
  :root[data-theme="solarized"] .snooze-btn { color: #2aa198; background: rgba(42, 161, 152, 0.12); }
  :root[data-theme="solarized"] .notification-close { color: #888; }
  :root[data-theme="solarized"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Sepia theme */
  :root[data-theme="sepia"] .notification-content {
    --notification-bg: rgba(244, 236, 216, 0.95);
  }
  :root[data-theme="sepia"] .notification-title { color: #5b4636; }
  :root[data-theme="sepia"] .notification-body { color: #6b5646; }
  :root[data-theme="sepia"] .notification-time { color: #8b7666; }
  :root[data-theme="sepia"] .notification-icon { background: #d2b48c; color: #5b4636; }
  :root[data-theme="sepia"] .snooze-btn { color: #8b7666; background: rgba(139, 118, 102, 0.12); }
  :root[data-theme="sepia"] .notification-close { color: #666; }
  :root[data-theme="sepia"] .notification-close:hover { background: rgba(0, 0, 0, 0.1); color: #333; }

  /* Pastel theme */
  :root[data-theme="pastel"] .notification-content {
    --notification-bg: rgba(255, 245, 250, 0.95);
  }
  :root[data-theme="pastel"] .notification-title { color: #6b466b; }
  :root[data-theme="pastel"] .notification-body { color: #7b567b; }
  :root[data-theme="pastel"] .notification-time { color: #9b769b; }
  :root[data-theme="pastel"] .notification-icon { background: linear-gradient(135deg, #e0b0ff, #ffb6c1); }
  :root[data-theme="pastel"] .snooze-btn { color: #9b769b; background: rgba(155, 118, 155, 0.12); }
  :root[data-theme="pastel"] .notification-close { color: #888; }
  :root[data-theme="pastel"] .notification-close:hover { background: rgba(0, 0, 0, 0.1); color: #333; }

  /* Midnight theme */
  :root[data-theme="midnight"] .notification-content {
    --notification-bg: rgba(25, 25, 25, 0.95);
  }
  :root[data-theme="midnight"] .notification-title { color: #e0e0e0; }
  :root[data-theme="midnight"] .notification-body { color: #c0c0c0; }
  :root[data-theme="midnight"] .notification-time { color: #808080; }
  :root[data-theme="midnight"] .notification-icon { background: #4a90d9; }
  :root[data-theme="midnight"] .snooze-btn { color: #4a90d9; background: rgba(74, 144, 217, 0.12); }
  :root[data-theme="midnight"] .notification-close { color: #888; }
  :root[data-theme="midnight"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Forest theme */
  :root[data-theme="forest"] .notification-content {
    --notification-bg: rgba(26, 47, 26, 0.95);
  }
  :root[data-theme="forest"] .notification-title { color: #c0e0c0; }
  :root[data-theme="forest"] .notification-body { color: #a0d0a0; }
  :root[data-theme="forest"] .notification-time { color: #609060; }
  :root[data-theme="forest"] .notification-icon { background: #4a7c59; }
  :root[data-theme="forest"] .snooze-btn { color: #4a7c59; background: rgba(74, 124, 89, 0.12); }
  :root[data-theme="forest"] .notification-close { color: #888; }
  :root[data-theme="forest"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Sunset theme */
  :root[data-theme="sunset"] .notification-content {
    --notification-bg: rgba(42, 26, 26, 0.95);
  }
  :root[data-theme="sunset"] .notification-title { color: #ffe0d0; }
  :root[data-theme="sunset"] .notification-body { color: #ffd0c0; }
  :root[data-theme="sunset"] .notification-time { color: #ff9080; }
  :root[data-theme="sunset"] .notification-icon { background: linear-gradient(135deg, #ff8c42, #ff6b6b); }
  :root[data-theme="sunset"] .snooze-btn { color: #ff8c42; background: rgba(255, 140, 66, 0.12); }
  :root[data-theme="sunset"] .notification-close { color: #ff8c42; }
  :root[data-theme="sunset"] .notification-close:hover { background: rgba(255, 140, 66, 0.3); color: #fff; }

  /* Arctic theme */
  :root[data-theme="arctic"] .notification-content {
    --notification-bg: rgba(26, 42, 58, 0.95);
  }
  :root[data-theme="arctic"] .notification-title { color: #d0e0f0; }
  :root[data-theme="arctic"] .notification-body { color: #b0d0e0; }
  :root[data-theme="arctic"] .notification-time { color: #70a0c0; }
  :root[data-theme="arctic"] .notification-icon { background: #5b9bd5; }
  :root[data-theme="arctic"] .snooze-btn { color: #5b9bd5; background: rgba(91, 155, 213, 0.12); }
  :root[data-theme="arctic"] .notification-close { color: #888; }
  :root[data-theme="arctic"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }

  /* Sakura theme */
  :root[data-theme="sakura"] .notification-content {
    --notification-bg: rgba(255, 240, 245, 0.95);
  }
  :root[data-theme="sakura"] .notification-title { color: #8b466b; }
  :root[data-theme="sakura"] .notification-body { color: #9b567b; }
  :root[data-theme="sakura"] .notification-time { color: #bb769b; }
  :root[data-theme="sakura"] .notification-icon { background: linear-gradient(135deg, #ffb7c5, #ff69b4); }
  :root[data-theme="sakura"] .snooze-btn { color: #ff69b4; background: rgba(255, 105, 180, 0.12); }
  :root[data-theme="sakura"] .notification-close { color: #ff69b4; }
  :root[data-theme="sakura"] .notification-close:hover { background: rgba(255, 105, 180, 0.3); color: #fff; }

  /* Space theme */
  :root[data-theme="space"] .notification-content {
    --notification-bg: rgba(13, 13, 26, 0.95);
  }
  :root[data-theme="space"] .notification-title { color: #a0a0ff; }
  :root[data-theme="space"] .notification-body { color: #9090e0; }
  :root[data-theme="space"] .notification-time { color: #6060a0; }
  :root[data-theme="space"] .notification-icon { background: linear-gradient(135deg, #6a5acd, #4a3a9d); }
  :root[data-theme="space"] .snooze-btn { color: #6a5acd; background: rgba(106, 90, 205, 0.12); }
  :root[data-theme="space"] .notification-close { color: #888; }
  :root[data-theme="space"] .notification-close:hover { background: rgba(255, 255, 255, 0.1); color: #fff; }
</style>
