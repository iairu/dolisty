<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import NotificationBanner, { type NotificationData } from './NotificationBanner.svelte';

  interface ActiveNotification extends NotificationData {
    x: number;
    y: number;
  }

  let notifications: ActiveNotification[] = $state([]);
  const notificationGap = 12;
  const bannerHeight = 140;
  const startPosition = { x: 0, y: 0 };

  onMount(async () => {
    // Listen for notification events from Rust backend
    const unlisten = await listen<NotificationData>('notification://show', (event) => {
      showNotification(event.payload);
    });

    onDestroy(unlisten);
  });

  function showNotification(data: NotificationData) {
    const id = data.id || `notif_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
    
    // Calculate position based on number of visible notifications
    const y = notifications.length * (bannerHeight + notificationGap);
    
    notifications = [
      ...notifications,
      {
        ...data,
        id,
        timestamp: data.timestamp || Date.now(),
        x: startPosition.x,
        y,
      },
    ];

    // Update positions for all notifications
    updatePositions();
  }

  function updatePositions() {
    notifications = notifications.map((notif, index) => ({
      ...notif,
      y: index * (bannerHeight + notificationGap),
    }));
  }

  function handleClose(event: CustomEvent<{ id: string }>) {
    const id = event.detail.id;
    notifications = notifications.filter((n) => n.id !== id);
    updatePositions();
  }

  function handleSnooze(event: CustomEvent<{ id: string; snoozeMinutes: number }>) {
    const { id, snoozeMinutes } = event.detail;
    console.log('[NotificationContainer] Snoozed notification:', id, 'for', snoozeMinutes, 'minutes');
    
    // Emit event for parent to handle snooze logic
    window.dispatchEvent(
      new CustomEvent('notification:snoozed', {
        detail: { id, snoozeMinutes },
      })
    );
    
    notifications = notifications.filter((n) => n.id !== id);
    updatePositions();
  }

  function closeAll() {
    notifications = [];
  }
</script>

<div class="notification-container" aria-label="Notifications">
  {#each notifications as notification (notification.id)}
    <NotificationBanner
      {notification}
      position={{ x: notification.x, y: notification.y }}
      on:close={handleClose}
      on:snooze={handleSnooze}
    />
  {/each}
</div>

<style>
  .notification-container {
    position: fixed;
    top: 0;
    right: 0;
    width: 0;
    height: 0;
    z-index: 99999;
    pointer-events: none;
  }

  :global(.notification-banner) {
    pointer-events: auto;
  }
</style>
