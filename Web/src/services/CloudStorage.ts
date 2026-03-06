import { activeAdapter } from './Adapter';

export class CloudStorage {
    /**
     * Syncs a localStorage key to iCloud.
     * If cloud value is present, it overwrites localStorage (restores on new device).
     * If cloud value is missing, it pushes localStorage to cloud.
     */
    static async syncKey(key: string): Promise<void> {
        try {
            const localValue = localStorage.getItem(key);
            const cloudValue = await activeAdapter.getCloudValue(key);

            if (cloudValue && cloudValue !== localValue) {
                console.log(`[CloudStorage] Restoring ${key} from cloud`);
                localStorage.setItem(key, cloudValue);
            } else if (localValue && !cloudValue) {
                console.log(`[CloudStorage] Pushing ${key} to cloud`);
                await activeAdapter.setCloudValue(key, localValue);
            }
        } catch (e) {
            console.warn(`[CloudStorage] Failed to sync key ${key}:`, e);
        }
    }

    /**
     * Saves a value to both localStorage and iCloud.
     */
    static async setItem(key: string, value: string): Promise<void> {
        localStorage.setItem(key, value);
        try {
            await activeAdapter.setCloudValue(key, value);
        } catch (e) {
            console.warn(`[CloudStorage] Failed to save ${key} to cloud:`, e);
        }
    }

    /**
     * Retrieves a value from localStorage (standard behavior).
     * Sync happens on app load or explicitly.
     */
    static getItem(key: string): string | null {
        return localStorage.getItem(key);
    }
}
