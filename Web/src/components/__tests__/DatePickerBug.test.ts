import { render, fireEvent } from '@testing-library/svelte';
import { test, expect } from 'vitest';
import DatePicker from '../Task/DatePicker.svelte';

test('DatePicker closes when clicking overlay', async () => {
  let closed = false;
  const { container, rerender } = render(DatePicker, {
    props: {
      isOpen: true,
      onclose: () => { closed = true; }
    }
  });

  const overlay = container.querySelector('.popover-overlay');
  console.log('overlay before click', overlay !== null);
  expect(overlay).not.toBeNull();

  if (overlay) {
    await fireEvent.click(overlay);
  }

  console.log('closed State after click', closed);
  expect(closed).toBe(true);
});
