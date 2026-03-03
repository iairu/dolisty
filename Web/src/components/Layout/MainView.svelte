<script lang="ts">
  export let title = "Inbox";
</script>

<main>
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
      height: 56px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 0 var(--spacing-xl);
      border-bottom: 1px solid transparent; 
      /* Sticky header behavior if scrolled? */
  }

  .title-area {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
  }

  h1 {
      font-size: 20px;
      font-weight: 700;
      margin: 0;
  }

  .content {
      flex: 1;
      overflow-y: auto;
      padding: var(--spacing-md) var(--spacing-xl);
      max-width: 800px;
      width: 100%;
      margin: 0 auto; /* Center content on large screens */
  }

  .icon-btn {
      background: none;
      border: none;
      font-size: 18px;
  }
</style>
