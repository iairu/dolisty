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
}
