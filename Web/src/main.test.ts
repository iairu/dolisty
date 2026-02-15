// @vitest-environment jsdom
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { mount } from 'svelte'

// Mock Svelte's mount function
vi.mock('svelte', () => ({
    mount: vi.fn(),
}))

describe('main.ts', () => {
    let originalGetElementById: any;

    beforeEach(() => {
        // Reset modules to ensure side effects (rendering) run again
        vi.resetModules()
        originalGetElementById = document.getElementById;
    })

    afterEach(() => {
        document.getElementById = originalGetElementById;
    })

    it('mounts App to #app when element exists', async () => {
        // Mock the DOM element
        const mockElement = document.createElement('div')
        mockElement.id = 'app'
        document.body.appendChild(mockElement)

        // Dynamically import main.ts to trigger execution
        await import('./main')

        expect(mount).toHaveBeenCalledWith(expect.anything(), {
            target: mockElement
        })

        document.body.removeChild(mockElement)
    })

    it('throws error if #app is missing', async () => {
        // Ensure #app is missing
        document.body.innerHTML = ''

        // Import should throw
        await expect(import('./main')).rejects.toThrow('Target element #app not found')
    })
})
