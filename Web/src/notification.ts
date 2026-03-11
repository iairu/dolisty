import { mount } from 'svelte';
import NotificationApp from './notification.svelte';

const target = document.getElementById('app');
if (target) {
  const app = mount(NotificationApp, { target });
  console.log('[NotificationWindow] App mounted');
} else {
  console.error('[NotificationWindow] Target element not found');
}
