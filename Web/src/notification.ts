import { mount } from 'svelte';
import NotificationApp from './notification.svelte';

const app = mount(NotificationApp, {
  target: document.getElementById('app')!,
});

export default app;
