<script lang="ts">
    let { rows = 5 } = $props<{ rows?: number }>();
</script>

<div class="skeleton-container" role="status" aria-label="Loading tasks...">
    {#each Array(rows) as _, i}
        <div class="skeleton-row">
            <div class="skeleton-check skeleton-pulse"></div>
            <div class="skeleton-lines">
                <div class="skeleton-title skeleton-pulse" style="width: {70 + (i % 3) * 10}%"></div>
                <div class="skeleton-meta skeleton-pulse" style="width: {30 + (i % 4) * 8}%"></div>
            </div>
        </div>
    {/each}
</div>

<style>
    .skeleton-container {
        padding: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .skeleton-row {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 8px 4px;
    }

    .skeleton-check {
        width: 20px;
        height: 20px;
        min-width: 20px;
        border-radius: 50%;
        background: var(--color-border);
    }

    .skeleton-lines {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .skeleton-title {
        height: 14px;
        border-radius: 4px;
        background: var(--color-border);
    }

    .skeleton-meta {
        height: 10px;
        border-radius: 6px;
        background: var(--color-border);
        opacity: 0.6;
    }

    @keyframes skeletonPulse {
        0%, 100% { opacity: 0.6; }
        50% { opacity: 0.2; }
    }

    .skeleton-pulse {
        animation: skeletonPulse 0.8s ease-in-out infinite;
        animation-delay: calc(var(--skeleton-delay, 0) * 0.1s);
    }

    .skeleton-row:nth-child(1) { --skeleton-delay: 0; }
    .skeleton-row:nth-child(2) { --skeleton-delay: 1; }
    .skeleton-row:nth-child(3) { --skeleton-delay: 2; }
    .skeleton-row:nth-child(4) { --skeleton-delay: 3; }
    .skeleton-row:nth-child(5) { --skeleton-delay: 4; }
    .skeleton-row:nth-child(6) { --skeleton-delay: 5; }
    .skeleton-row:nth-child(7) { --skeleton-delay: 6; }
</style>
