export class CloudStorage {
    /**
     * Saves a value to localStorage.
     */
    static async setItem(key: string, value: string): Promise<void> {
        localStorage.setItem(key, value);
    }

    /**
     * Retrieves a value from localStorage.
     */
    static getItem(key: string): string | null {
        return localStorage.getItem(key);
    }

    /**
     * Syncs a key from localStorage (no-op for localStorage, but kept for API compatibility).
     */
    static async syncKey(key: string): Promise<void> {
        // No-op for localStorage since it's synchronous
        // This method exists for API compatibility with potential cloud storage implementations
        return Promise.resolve();
    }
}
