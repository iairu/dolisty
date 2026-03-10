<script lang="ts">
  export let title = "Inbox";
  export let showHeader = true;
</script>

<main>
  {#if showHeader}
    <header>
        <div class="title-area">
            <h1>{title}</h1>
            <slot name="title-append"></slot>
        </div>
        <div class="actions">
            <slot name="actions">
                <button class="icon-btn">⚙️</button>
            </slot>
        </div>
    </header>
  {/if}

  <div class="content">
      <slot></slot>
  </div>
</main>

<style>
  main {
      flex: 1;
      display: flex;
      flex-direction: column;
      height: 100vh;
      background-color: var(--color-bg-base);
      overflow: hidden;
      padding-top: var(--safe-area-top); /* Native Status bar spacing */
  }

  header {
      height: var(--header-height);
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 0 var(--spacing-md);
      border-bottom: 1px solid var(--color-divider);
      background: var(--color-bg-base);
  }

  @media (max-width: 768px) {
      header {
          padding-left: 60px; /* Space for hamburger button */
      }
  }

  :root[data-theme="retro98"] header {
      background: linear-gradient(90deg, #000080, #1084d0);
      color: white;
      height: 24px;
      padding: 0 6px;
      margin: 2px;
  }
  
  :root[data-theme="retroXP"] header {
      background: linear-gradient(0deg, #0055e5 0%, #0a66f2 10%, #0a66f2 90%, #0055e5 100%);
      color: white;
      height: 30px;
      padding: 0 10px;
      border-radius: 8px 8px 0 0;
  }

  :root[data-theme="classic2012"] header {
      background: #3b5998;
      border-bottom: 1px solid #29487d;
      color: white;
      height: 60px;
  }

  .title-area {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
  }

  h1 {
      font-size: var(--font-size-lg);
      font-weight: 700;
      margin: 0;
  }

  :root[data-theme="retro98"] h1 {
      font-size: 11px;
      font-weight: bold;
  }

  :root[data-theme="retroXP"] h1 {
      font-size: 13px;
      text-shadow: 1px 1px 1px rgba(0,0,0,0.5);
  }

  .content {
      flex: 1;
      overflow-y: auto;
      padding: 0;
      width: 100%;
      box-sizing: border-box;
  }

  .icon-btn {
      background: none;
      border: none;
      font-size: 18px;
  }
</style>
