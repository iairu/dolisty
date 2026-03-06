<script lang="ts">
    import type { Comment } from '../../lib/types';

    let { 
        comments = [], 
        taskId, 
        onaddComment 
    } = $props<{ 
        comments: Comment[], 
        taskId: string,
        onaddComment: (detail: { taskId: string, text: string }) => void
    }>();

    let newCommentText = $state('');
    let posting = $state(false);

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
</script>

<div class="comment-thread">
    <div class="thread-header">
        <span class="thread-title">Comments</span>
        <span class="count">{comments.length}</span>
    </div>

    {#if comments.length === 0}
        <div class="empty-comments">No comments yet. Leave the first one!</div>
    {:else}
        <div class="comment-list">
            {#each comments as comment (comment.id)}
                <div class="comment-item">
                    <div class="avatar">{comment.author[0].toUpperCase()}</div>
                    <div class="comment-body">
                        <div class="comment-meta">
                            <span class="author">{comment.author}</span>
                            <span class="timestamp">{timeAgo(comment.createdAt)}</span>
                        </div>
                        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                        <div class="comment-text">{@html renderMarkdown(comment.text)}</div>
                    </div>
                </div>
            {/each}
        </div>
    {/if}

    <div class="comment-composer">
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
        padding: 8px 12px;
    }

    .comment-meta {
        display: flex;
        gap: 8px;
        align-items: baseline;
        margin-bottom: 4px;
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

    .comment-composer {
        display: flex;
        gap: var(--spacing-sm);
        align-items: flex-start;
        padding-top: var(--spacing-sm);
        border-top: 1px solid var(--color-divider);
    }

    .composer-box {
        flex: 1;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        overflow: hidden;
        background: var(--color-bg-sidebar);
        transition: border-color 0.2s, background-color 0.2s;
    }

    .composer-box:focus-within {
        border-color: var(--color-primary);
        background-color: var(--color-bg-base);
    }

    .composer-input {
        width: 100%;
        padding: 8px 12px;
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
        background: var(--color-bg-sidebar);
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
    }

    .post-btn:disabled {
        opacity: 0.4;
        cursor: not-allowed;
    }
</style>
