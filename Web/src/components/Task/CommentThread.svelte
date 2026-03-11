<script lang="ts">
    import type { Comment } from '../../lib/types';

    let { 
        comments = [], 
        taskId, 
        onaddComment,
        onDeleteComment
    } = $props<{ 
        comments: Comment[], 
        taskId: string,
        onaddComment: (detail: { taskId: string, text: string }) => void,
        onDeleteComment?: (detail: { taskId: string, commentId: string }) => void
    }>();

    let newCommentText = $state('');
    let posting = $state(false);
    let searchQuery = $state('');

    function timeAgo(date: Date | string): string {
        const seconds = Math.floor((new Date().getTime() - new Date(date).getTime()) / 1000);
        if (seconds < 60) return 'just now';
        const minutes = Math.floor(seconds / 60);
        if (minutes < 60) return `${minutes}m ago`;
        const hours = Math.floor(minutes / 60);
        if (hours < 24) return `${hours}h ago`;
        const days = Math.floor(hours / 24);
        if (days < 7) return `${days}d ago`;
        return new Date(date).toLocaleDateString();
    }

    /**
     * Minimal markdown: bold (**text**), italic (*text*), inline code (`code`), links ([label](url)).
     */
    function renderMarkdown(text: string): string {
        return text
            .replace(/</g, '&lt;').replace(/>/g, '&gt;') // XSS prevention
            .replace(/`([^`]+)`/g, '<code>$1</code>')
            .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
            .replace(/\*([^*]+)\*/g, '<em>$1</em>')
            .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>')
            .replace(/\n/g, '<br>');
    }

    async function postComment() {
        if (!newCommentText.trim() || posting) return;
        posting = true;
        onaddComment({ taskId, text: newCommentText.trim() });
        newCommentText = '';
        posting = false;
    }

    let sortedComments = $derived(
        [...comments].sort((a, b) => 
            new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
        )
    );

    let filteredComments = $derived(
        searchQuery.trim() 
            ? sortedComments.filter(c => 
                c.text.toLowerCase().includes(searchQuery.toLowerCase()) ||
                c.author.toLowerCase().includes(searchQuery.toLowerCase())
            )
            : sortedComments
    );
</script>

<div class="comment-thread">
    <div class="thread-header">
        <span class="thread-title">Comments</span>
        <span class="count">{comments.length}</span>
    </div>

    <div class="comment-composer-sticky">
        <div class="avatar me">U</div>
        <div class="composer-box">
            <textarea
                class="composer-input"
                bind:value={newCommentText}
                placeholder="Add a comment… (supports **bold**, *italic*, `code`)"
                rows="2"
                onkeydown={(e) => {
                    if (e.key === 'Enter' && e.shiftKey && (e.metaKey || e.ctrlKey)) {
                        e.preventDefault();
                        e.stopPropagation();
                        postComment();
                    }
                }}
            ></textarea>
            <div class="composer-actions">
                <span class="hint">⌘⇧↵ to post</span>
                <button class="post-btn" onclick={postComment} disabled={!newCommentText.trim() || posting}>
                    {posting ? '…' : 'Post'}
                </button>
            </div>
        </div>
    </div>

    {#if searchQuery.trim()}
        <div class="search-results-info">
            Showing {filteredComments.length} of {comments.length} comments
        </div>
    {/if}

    <div class="search-box">
        <svg class="search-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="11" cy="11" r="8"></circle>
            <path d="m21 21-4.35-4.35"></path>
        </svg>
        <input
            type="text"
            class="search-input"
            bind:value={searchQuery}
            placeholder="Search comments..."
        />
        {#if searchQuery}
            <button class="search-clear" onclick={() => searchQuery = ''}>
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <line x1="18" y1="6" x2="6" y2="18"></line>
                    <line x1="6" y1="6" x2="18" y2="18"></line>
                </svg>
            </button>
        {/if}
    </div>

    {#if filteredComments.length === 0}
        <div class="empty-comments">
            {#if searchQuery.trim()}
                No comments match "{searchQuery}"
            {:else}
                No comments yet. Leave the first one!
            {/if}
        </div>
    {:else}
        <div class="comment-list">
            {#each filteredComments as comment (comment.id)}
                <div class="comment-item">
                    <div class="avatar">{comment.author[0].toUpperCase()}</div>
                    <div class="comment-body">
                        <div class="comment-meta">
                            <span class="author">{comment.author}</span>
                            <span class="timestamp">{timeAgo(comment.createdAt)}</span>
                            {#if onDeleteComment}
                                <button 
                                    class="comment-delete-btn" 
                                    onclick={() => onDeleteComment({ taskId, commentId: comment.id })}
                                    title="Delete comment"
                                >
                                    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
                                    </svg>
                                </button>
                            {/if}
                        </div>
                        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                        <div class="comment-text">{@html renderMarkdown(comment.text)}</div>
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .comment-thread {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
    }

    .thread-header {
        display: flex;
        align-items: center;
        gap: 8px;
        margin-bottom: 4px;
    }

    .thread-title {
        font-size: 15px;
        font-weight: 700;
        color: var(--color-text-primary);
    }

    .count {
        background: var(--color-bg-sidebar);
        border: 1px solid var(--color-divider);
        border-radius: 10px;
        font-size: 11px;
        padding: 1px 6px;
        color: var(--color-text-secondary);
    }

    .comment-composer-sticky {
        position: sticky;
        top: 0;
        display: flex;
        gap: var(--spacing-sm);
        align-items: flex-start;
        padding: 12px;
        background: var(--color-bg-base);
        border-radius: 8px;
        border: 2px solid var(--color-border);
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        z-index: 10;
        flex-shrink: 0;
        transition: all 0.15s ease;
    }

    .comment-composer-sticky:hover {
        border-color: color-mix(in srgb, var(--color-primary) 30%, var(--color-border));
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
        transform: translateY(-1px);
    }

    .comment-composer-sticky:focus-within {
        border-color: var(--color-primary);
        box-shadow: 0 4px 12px rgba(74, 158, 255, 0.15);
    }

    .search-box {
        position: relative;
        display: flex;
        align-items: center;
        margin-bottom: 4px;
    }

    .search-icon {
        position: absolute;
        left: 12px;
        color: var(--color-text-secondary);
        pointer-events: none;
    }

    .search-input {
        width: 100%;
        padding: 8px 32px 8px 36px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-sidebar);
        color: var(--color-text-primary);
        font-size: 13px;
        transition: border-color 0.2s, background-color 0.2s;
        position: relative;
        z-index: 1;
    }

    .search-input:focus {
        outline: none;
        border-color: var(--color-primary);
        background-color: var(--color-bg-base);
    }

    .search-input::placeholder {
        color: var(--color-text-secondary);
    }

    .search-clear {
        position: absolute;
        right: 8px;
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 4px;
        transition: all 0.15s;
    }

    .search-clear:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .search-results-info {
        font-size: 12px;
        color: var(--color-text-secondary);
        padding: 4px 0;
        font-style: italic;
    }

    .empty-comments {
        font-size: var(--font-size-sm);
        color: var(--color-text-secondary);
        padding: var(--spacing-sm) 0;
        font-style: italic;
    }

    .comment-list {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
    }

    .comment-item {
        display: flex;
        gap: var(--spacing-sm);
        align-items: flex-start;
    }

    .avatar {
        width: 28px;
        height: 28px;
        border-radius: 50%;
        background: var(--color-primary);
        color: white;
        font-size: 12px;
        font-weight: 700;
        display: flex;
        align-items: center;
        justify-content: center;
        flex-shrink: 0;
    }

    .avatar.me {
        background: var(--color-priority-3);
    }

    .comment-body {
        flex: 1;
        background: var(--color-bg-sidebar);
        border: 1px solid var(--color-divider);
        border-radius: 4px;
        padding: 3px 12px;
    }

    .comment-meta {
        display: flex;
        gap: 8px;
        align-items: center;
        margin-bottom: 4px;
        flex-wrap: wrap;
    }

    .author {
        font-size: 12px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .timestamp {
        font-size: 11px;
        color: var(--color-text-secondary);
    }

    .comment-delete-btn {
        margin-left: auto;
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 2px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 4px;
        opacity: 0;
        transition: all 0.15s;
    }

    .comment-item:hover .comment-delete-btn {
        opacity: 1;
    }

    .comment-delete-btn:hover {
        background: rgba(220, 53, 69, 0.1);
        color: #dc3545;
    }

    .comment-text {
        font-size: var(--font-size-sm);
        color: var(--color-text-primary);
        line-height: 1.5;
        word-break: break-word;
    }

    .comment-text :global(code) {
        background: var(--color-bg-hover);
        border-radius: 3px;
        padding: 1px 5px;
        font-family: monospace;
        font-size: 12px;
    }

    .comment-text :global(a) {
        color: var(--color-priority-3);
    }

    .composer-box {
        flex: 1;
        border: none;
        border-radius: 0;
        overflow: hidden;
        background: transparent;
    }

    .composer-input {
        width: 100%;
        padding: 3px 12px;
        border: none;
        background: transparent;
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        font-family: inherit;
        resize: none;
        outline: none;
        line-height: 1.5;
    }

    .composer-actions {
        display: flex;
        justify-content: flex-end;
        align-items: center;
        gap: var(--spacing-sm);
        padding: 4px 8px;
        background: transparent;
        border-top: 1px solid var(--color-divider);
    }

    .hint {
        font-size: 11px;
        color: var(--color-text-secondary);
    }

    .post-btn {
        background: var(--color-primary);
        color: white;
        border: none;
        border-radius: 4px;
        padding: 4px 12px;
        font-size: 12px;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.15s;
    }

    .post-btn:hover:not(:disabled) {
        filter: brightness(0.9);
    }

    .post-btn:disabled {
        opacity: 0.4;
        cursor: not-allowed;
    }
</style>
