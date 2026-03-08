<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import { fly, fade } from 'svelte/transition';

    const dispatch = createEventDispatcher();

    // ─── Types ────────────────────────────────────────────────────────────────
    type Label = { id: string; name: string; color: string };
    type FilterDef = { id: string; name: string; query: string; isValid: boolean };

    const DOLISTY_COLORS = [
        { name: 'Berry Red',    value: '#b8256f' },
        { name: 'Red',          value: '#db4035' },
        { name: 'Orange',       value: '#ff9933' },
        { name: 'Yellow',       value: '#fad000' },
        { name: 'Olive Green',  value: '#afb83b' },
        { name: 'Lime Green',   value: '#7ecc49' },
        { name: 'Green',        value: '#299438' },
        { name: 'Mint Green',   value: '#6accbc' },
        { name: 'Teal',         value: '#158fad' },
        { name: 'Sky Blue',     value: '#14aaf5' },
        { name: 'Light Blue',   value: '#96c3eb' },
        { name: 'Blue',         value: '#4073ff' },
        { name: 'Grape',        value: '#884dff' },
        { name: 'Violet',       value: '#af38eb' },
        { name: 'Lavender',     value: '#eb96eb' },
        { name: 'Magenta',      value: '#e05194' },
        { name: 'Salmon',       value: '#ff8d85' },
        { name: 'Charcoal',     value: '#808080' },
        { name: 'Grey',         value: '#b8b8b8' },
        { name: 'Taupe',        value: '#ccac93' },
    ];

    // ─── State ─────────────────────────────────────────────────────────────────
    let labels = $state<Label[]>(loadLabels());
    let filters = $state<FilterDef[]>(loadFilters());

    let editingLabelId = $state<string | null>(null);

    // New label form
    let newLabelName = $state('');
    let newLabelColor = $state(DOLISTY_COLORS[0].value);

    // New filter form
    let newFilterName = $state('');
    let newFilterQuery = $state('');

    // ─── Persistence ───────────────────────────────────────────────────────────
    function loadLabels(): Label[] {
        try { return JSON.parse(localStorage.getItem('todo_labels') ?? '[]'); }
        catch { return []; }
    }
    function loadFilters(): FilterDef[] {
        try { return JSON.parse(localStorage.getItem('todo_filters') ?? '[]'); }
        catch { return []; }
    }
    function saveLabels() { localStorage.setItem('todo_labels', JSON.stringify(labels)); }
    function saveFilters() { localStorage.setItem('todo_filters', JSON.stringify(filters)); }

    // ─── Filter Query Validation ────────────────────────────────────────────────
    function validateQuery(q: string): boolean {
        if (!q.trim()) return false;
        // Valid tokens: @label, p1-p4, today, tomorrow, overdue, #projectName, &, |, (, )
        const cleaned = q.replace(/\s+/g, ' ').trim();
        const validPattern = /^[@#]?\w[\w\s]*$|^[\w@#|&() ]+$/;
        return validPattern.test(cleaned);
    }

    // ─── Label Actions ──────────────────────────────────────────────────────────
    function addLabel() {
        if (!newLabelName.trim()) return;
        const label: Label = {
            id: crypto.randomUUID(),
            name: newLabelName.trim().toLowerCase().replace(/\s+/g, '_'),
            color: newLabelColor
        };
        labels = [...labels, label];
        saveLabels();
        dispatch('labelsChanged', labels);
        newLabelName = '';
        newLabelColor = DOLISTY_COLORS[0].value;
    }

    function deleteLabel(id: string) {
        labels = labels.filter(l => l.id !== id);
        saveLabels();
        dispatch('labelsChanged', labels);
    }

    function updateLabelColor(id: string, color: string) {
        labels = labels.map(l => l.id === id ? { ...l, color } : l);
        saveLabels();
        dispatch('labelsChanged', labels);
    }

    // ─── Filter Actions ─────────────────────────────────────────────────────────
    function addFilter() {
        if (!newFilterName.trim() || !newFilterQuery.trim()) return;
        const isValid = validateQuery(newFilterQuery);
        const filter: FilterDef = {
            id: crypto.randomUUID(),
            name: newFilterName.trim(),
            query: newFilterQuery.trim(),
            isValid
        };
        filters = [...filters, filter];
        saveFilters();
        newFilterName = '';
        newFilterQuery = '';
    }

    function deleteFilter(id: string) {
        filters = filters.filter(f => f.id !== id);
        saveFilters();
    }

    function revalidateFilter(id: string, query: string) {
        filters = filters.map(f => f.id === id ? { ...f, query, isValid: validateQuery(query) } : f);
        saveFilters();
    }
</script>

<div class="labels-filters-view">
    <!-- ─── Labels Section ─────────────────────────────────────── -->
    <section class="card">
        <div class="card-header">
            <h2>Labels</h2>
            <span class="badge">{labels.length}</span>
        </div>
        <p class="description">Labels let you group tasks across projects with <code>@label</code> syntax.</p>

        <div class="label-list">
            {#each labels as label (label.id)}
                <div class="label-row" transition:fade={{duration: 150}}>
                    <!-- Color swatch opens picker inline -->
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <div 
                        class="color-swatch" 
                        style="background: {label.color}"
                        onclick={() => editingLabelId = editingLabelId === label.id ? null : label.id}
                        title="Change color"
                    ></div>

                    <span class="label-name">@{label.name}</span>

                    <button class="icon-btn delete" onclick={() => deleteLabel(label.id)} title="Delete label">×</button>

                    {#if editingLabelId === label.id}
                        <div class="color-picker-popover" transition:fly={{y: 4, duration: 150}}>
                            {#each DOLISTY_COLORS as c}
                                <button
                                    class="color-chip"
                                    style="background: {c.value}"
                                    class:selected={label.color === c.value}
                                    title={c.name}
                                    onclick={() => { updateLabelColor(label.id, c.value); editingLabelId = null; }}
                                ></button>
                            {/each}
                        </div>
                    {/if}
                </div>
            {/each}
        </div>

        <!-- New label form -->
        <div class="add-form">
            <div class="color-swatch small" style="background: {newLabelColor}"></div>
            <input 
                class="text-input" 
                bind:value={newLabelName} 
                placeholder="Label name"
                onkeydown={(e) => e.key === 'Enter' && addLabel()}
            />
            <select class="color-select" bind:value={newLabelColor}>
                {#each DOLISTY_COLORS as c}
                    <option value={c.value}>{c.name}</option>
                {/each}
            </select>
            <button class="add-btn" onclick={addLabel} disabled={!newLabelName.trim()}>Add</button>
        </div>
    </section>

    <!-- ─── Custom Filters Section ─────────────────────────────── -->
    <section class="card">
        <div class="card-header">
            <h2>Custom Filters</h2>
            <span class="badge">{filters.length}</span>
        </div>
        <p class="description">
            Build queries to create smart views. Syntax: <code>@label</code> <code>p1</code> <code>today</code> <code>overdue</code> <code>#project</code> combined with <code>&amp;</code> / <code>|</code> logic.
        </p>

        <div class="filter-list">
            {#each filters as filter (filter.id)}
                <div class="filter-row" transition:fade={{duration: 150}}>
                    <div class="filter-info">
                        <span class="filter-name">{filter.name}</span>
                        <div class="filter-query-row">
                            <code class="filter-query" class:invalid={!filter.isValid}>{filter.query}</code>
                            {#if !filter.isValid}
                                <span class="invalid-badge">⚠ Invalid</span>
                            {/if}
                        </div>
                    </div>
                    <button class="icon-btn delete" onclick={() => deleteFilter(filter.id)}>×</button>
                </div>
            {/each}
        </div>

        <!-- New filter form -->
        <div class="add-form column">
            <div class="form-row">
                <input 
                    class="text-input" 
                    bind:value={newFilterName} 
                    placeholder="Filter name (e.g. 'Urgent Work')"
                />
            </div>
            <div class="form-row">
                <input 
                    class="text-input mono"
                    bind:value={newFilterQuery} 
                    placeholder="Query (e.g. @urgent & p1 & today)"
                    onkeydown={(e) => e.key === 'Enter' && addFilter()}
                />
                <button class="add-btn" onclick={addFilter} disabled={!newFilterName.trim() || !newFilterQuery.trim()}>Add</button>
            </div>
        </div>
    </section>
</div>

<style>
    .labels-filters-view {
        flex: 1;
        overflow-y: auto;
        padding: var(--spacing-lg);
        padding-bottom: 80px;
        display: flex;
        flex-direction: column;
        gap: var(--spacing-lg);
    }

    .card {
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        padding: var(--spacing-lg);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .card {
        border: var(--border-outset);
        background: #c0c0c0;
    }

    .card-header {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
        margin-bottom: var(--spacing-xs);
    }

    h2 {
        margin: 0;
        font-size: 20px;
        font-weight: 700;
    }

    .badge {
        background: var(--color-bg-hover);
        border: var(--button-border);
        border-radius: var(--button-radius);
        font-size: 11px;
        padding: 1px 8px;
        color: var(--color-text-secondary);
    }
    :root[data-theme="retro98"] .badge {
        border: var(--border-inset);
        background: white;
        color: black;
        border-radius: 0;
    }

    .description {
        margin: 0 0 var(--spacing-md);
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
        line-height: 1.6;
    }

    code {
        background: var(--color-bg-hover);
        border-radius: 3px;
        padding: 1px 5px;
        font-size: 12px;
        font-family: monospace;
    }

    /* ─── Label List ─── */
    .label-list {
        display: flex;
        flex-direction: column;
        gap: 4px;
        margin-bottom: var(--spacing-md);
    }

    .label-row {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
        padding: 3px 8px;
        border-radius: 6px;
        position: relative;
        transition: background 0.15s;
    }

    .label-row:hover {
        background: var(--color-bg-hover);
    }

    .color-swatch {
        width: 16px;
        height: 16px;
        border-radius: 50%;
        cursor: pointer;
        flex-shrink: 0;
        border: 2px solid transparent;
        transition: border-color 0.15s;
    }

    .color-swatch:hover, .color-swatch.small:hover {
        border-color: var(--color-text-primary);
    }

    .color-swatch.small {
        width: 14px;
        height: 14px;
    }

    .label-name {
        flex: 1;
        font-size: var(--font-size-sm);
        font-weight: 500;
        font-family: monospace;
    }

    .icon-btn {
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        font-size: 18px;
        width: 24px;
        height: 24px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 4px;
        opacity: 0;
        transition: all 0.15s;
    }

    .label-row:hover .icon-btn,
    .filter-row:hover .icon-btn {
        opacity: 1;
    }

    .icon-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-priority-1);
    }

    .color-picker-popover {
        position: absolute;
        top: calc(100% + 4px);
        left: 0;
        z-index: 100;
        display: grid;
        grid-template-columns: repeat(10, 28px);
        gap: 4px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        box-shadow: var(--shadow-floating);
        padding: 8px;
    }

    .color-chip {
        width: 24px;
        height: 24px;
        border-radius: 50%;
        border: 2px solid transparent;
        cursor: pointer;
        transition: transform 0.1s;
    }

    .color-chip:hover {
        transform: scale(1.2);
    }

    .color-chip.selected {
        border-color: var(--color-text-primary);
    }

    /* ─── Add Form ─── */
    .add-form {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
        flex-wrap: wrap;
        padding-top: var(--spacing-sm);
        border-top: 1px solid var(--color-divider);
    }

    .add-form.column {
        flex-direction: column;
        align-items: stretch;
    }

    .form-row {
        display: flex;
        gap: var(--spacing-sm);
    }

    .text-input {
        flex: 1;
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] .text-input {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }
    .text-input.mono {
        font-family: monospace;
    }
    .text-input:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }

    .color-select {
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] .color-select {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }
    .color-select:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }

    .add-btn {
        background: var(--button-bg);
        color: var(--button-text);
        border: var(--button-border);
        border-radius: var(--button-radius);
        padding: 7px 16px;
        font-size: var(--font-size-sm);
        font-weight: 600;
        cursor: pointer;
        white-space: nowrap;
        transition: all 0.2s;
    }

    .add-btn:hover {
        opacity: 0.9;
    }
    
    :root[data-theme="retro98"] .add-btn:active {
        border: var(--border-inset);
    }

    .add-btn:disabled {
        opacity: 0.4;
        cursor: not-allowed;
    }

    /* ─── Filter List ─── */
    .filter-list {
        display: flex;
        flex-direction: column;
        gap: 4px;
        margin-bottom: var(--spacing-md);
    }

    .filter-row {
        display: flex;
        align-items: flex-start;
        gap: var(--spacing-sm);
        padding: 8px;
        border-radius: 6px;
        transition: background 0.15s;
    }

    .filter-row:hover {
        background: var(--color-bg-hover);
    }

    .filter-info {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .filter-name {
        font-size: var(--font-size-sm);
        font-weight: 600;
    }

    .filter-query-row {
        display: flex;
        align-items: center;
        gap: 6px;
    }

    .filter-query {
        font-size: 12px;
        background: var(--color-bg-hover);
        padding: 2px 6px;
        border-radius: 4px;
        font-family: monospace;
    }

    .filter-query.invalid {
        border: 1px solid var(--color-priority-1);
    }

    .invalid-badge {
        font-size: 11px;
        color: var(--color-priority-1);
        font-weight: 600;
    }
</style>
