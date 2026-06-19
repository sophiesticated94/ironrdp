<main class="shell">
  <section class="workspace">
    <div class="sidebar">
      <h1>rdp-forge</h1>
      <p>Extensible RDP client scaffold</p>
    </div>

    <div class="session">
      <header>
        <span>Phase 0</span>
        <strong>Mock backend placeholder ready</strong>
      </header>

      <div class="display">
        <p>No RDP session is implemented yet.</p>
        <p>The next phase adds domain types, a session manager, and mock lifecycle events.</p>
      </div>
    </div>
  </section>
</main>

<style>
  :global(body) {
    margin: 0;
    font-family:
      Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    color: #20242a;
    background: #eef2f5;
  }

  .shell {
    min-height: 100vh;
    display: grid;
    place-items: stretch;
  }

  .workspace {
    display: grid;
    grid-template-columns: minmax(220px, 280px) 1fr;
    min-height: 100vh;
  }

  .sidebar {
    padding: 24px;
    color: #f8fafc;
    background: #233142;
  }

  .sidebar h1 {
    margin: 0 0 8px;
    font-size: 28px;
    letter-spacing: 0;
  }

  .sidebar p {
    margin: 0;
    color: #c7d2df;
  }

  .session {
    display: grid;
    grid-template-rows: auto 1fr;
    min-width: 0;
  }

  header {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 16px 20px;
    border-bottom: 1px solid #d8dee6;
    background: #ffffff;
  }

  header span {
    padding: 4px 8px;
    border-radius: 6px;
    color: #123c69;
    background: #e4eef8;
    font-size: 13px;
    font-weight: 700;
  }

  .display {
    display: grid;
    place-content: center;
    gap: 8px;
    padding: 24px;
    text-align: center;
  }

  .display p {
    margin: 0;
  }

  @media (max-width: 720px) {
    .workspace {
      grid-template-columns: 1fr;
    }
  }
</style>
