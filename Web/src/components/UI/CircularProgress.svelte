<script lang="ts">
    export let progress: number = 0; // 0 to 100
    export let size: number = 20;
    export let strokeWidth: number = 2;
    export let color: string = 'var(--color-primary)';
    
    // Circle math
    const radius = (size - strokeWidth) / 2;
    const circumference = radius * 2 * Math.PI;
    
    // Reactive calculation
    $: offset = circumference - (progress / 100) * circumference;
</script>

<div class="circular-progress" style="width: {size}px; height: {size}px;">
    <svg width={size} height={size} viewBox="0 0 {size} {size}">
        <circle
            class="progress-bg"
            stroke="var(--color-divider)"
            stroke-width={strokeWidth}
            fill="transparent"
            r={radius}
            cx={size / 2}
            cy={size / 2}
        />
        <circle
            class="progress-bar"
            stroke={color}
            stroke-width={strokeWidth}
            stroke-linecap="round"
            fill="transparent"
            r={radius}
            cx={size / 2}
            cy={size / 2}
            stroke-dasharray={circumference}
            stroke-dashoffset={offset}
            transform="rotate(-90 {size / 2} {size / 2})"
        />
    </svg>
</div>

<style>
    .circular-progress {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
    }
    
    .progress-bar {
        transition: stroke-dashoffset 0.4s ease-out, stroke 0.4s ease;
    }
</style>
