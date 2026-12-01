import { useCallback, useEffect, useState, type FormEvent } from 'react';

type TaskStatus = 'planned' | 'in_progress' | 'awaiting_review' | 'done' | 'failed' | 'cancelled';
type Task = {
  id: number;
  title: string;
  profile_id: number | null;
  target_surface_url: string;
  status: TaskStatus;
  status_source: string;
  notes: string;
  artifact_url: string;
  created_at: string;
  updated_at: string;
};

const statusLabels: Record<TaskStatus, string> = {
  planned: 'Planned',
  in_progress: 'In progress',
  awaiting_review: 'Awaiting review',
  done: 'Done',
  failed: 'Failed',
  cancelled: 'Cancelled',
};

export default function App() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [title, setTitle] = useState('');
  const [surface, setSurface] = useState('');
  const [notes, setNotes] = useState('');
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const loadTasks = useCallback(async () => {
    setError('');
    try {
      const response = await fetch('/api/tasks');
      if (!response.ok) throw new Error('Could not load tasks. Is the Muse Hub backend running?');
      setTasks(await response.json() as Task[]);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while loading tasks.');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void loadTasks(); }, [loadTasks]);

  async function createTask(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    setSaving(true);
    setError('');
    try {
      const response = await fetch('/api/tasks', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title, target_surface_url: surface, notes }),
      });
      if (!response.ok) throw new Error(await response.text() || 'Could not save task.');
      setTitle('');
      setSurface('');
      setNotes('');
      await loadTasks();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while saving task.');
    } finally {
      setSaving(false);
    }
  }

  const activeCount = tasks.filter((task) => task.status === 'in_progress').length;
  const reviewCount = tasks.filter((task) => task.status === 'awaiting_review').length;

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#home" aria-label="Muse Hub home">
          <span className="brand-mark">m</span>
          <span>Muse <strong>Hub</strong></span>
        </a>
        <div className="workspace-label">WORKSPACE</div>
        <nav className="nav-list" aria-label="Main navigation">
          <a className="nav-item selected" href="#tasks"><span className="nav-icon">▤</span>Task planner<span className="nav-count">{tasks.length}</span></a>
          <a className="nav-item disabled" href="#profiles" aria-disabled="true"><span className="nav-icon">◫</span>Browser profiles<span className="soon">Soon</span></a>
          <a className="nav-item disabled" href="#reviews" aria-disabled="true"><span className="nav-icon">◷</span>Review gate<span className="soon">Soon</span></a>
        </nav>
        <div className="sidebar-bottom">
          <span className="local-indicator"><i />Local workspace</span>
          <span className="sidebar-version">Foundation · Phase 1</span>
        </div>
      </aside>

      <main className="main-content" id="home">
        <header className="topbar">
          <div className="breadcrumbs">Workspace <span>/</span> Overview</div>
          <div className="connection"><i />Local only</div>
        </header>
        <section className="page-heading" id="tasks">
          <div>
            <p className="eyebrow">YOUR MISSION CONTROL</p>
            <h1>Task planner</h1>
            <p className="subtitle">Plan work, keep context close, and track progress with Muse.</p>
          </div>
          <button className="refresh-button" type="button" onClick={() => void loadTasks()} aria-label="Refresh tasks">↻ <span>Refresh</span></button>
        </section>

        <section className="stats-grid" aria-label="Task summary">
          <article className="stat-card"><span className="stat-label">All tasks</span><strong>{tasks.length.toString().padStart(2, '0')}</strong><span className="stat-foot">In your local queue</span></article>
          <article className="stat-card"><span className="stat-label">In progress</span><strong>{activeCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Updated by you or Muse</span></article>
          <article className="stat-card"><span className="stat-label">Needs review</span><strong>{reviewCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Waiting for your decision</span></article>
          <article className="stat-card status-card"><span className="stat-label">Workspace status</span><strong className="status-online"><i />Ready</strong><span className="stat-foot">Data stays on this device</span></article>
        </section>

        <section className="content-grid">
          <section className="panel task-panel">
            <div className="panel-heading">
              <div><h2>Queue</h2><p>Your planned and active work</p></div>
              <span className="queue-total">{tasks.length} {tasks.length === 1 ? 'task' : 'tasks'}</span>
            </div>
            {error && <div className="error-banner" role="alert">{error}</div>}
            {loading ? <div className="empty-state"><span className="loader" />Loading your workspace…</div> : tasks.length === 0 ? (
              <div className="empty-state">
                <span className="empty-icon">✳</span>
                <strong>Your queue is clear</strong>
                <p>Add a task to start planning your next session.</p>
              </div>
            ) : (
              <div className="table-wrap">
                <table>
                  <thead><tr><th>Task</th><th>Surface</th><th>Status</th><th>Updated</th></tr></thead>
                  <tbody>{tasks.map((task) => (
                    <tr key={task.id}>
                      <td><strong className="task-title">{task.title}</strong>{task.notes && <span className="task-notes">{task.notes}</span>}</td>
                      <td>{task.target_surface_url ? <span className="surface-url">{task.target_surface_url}</span> : <span className="muted">—</span>}</td>
                      <td><span className={`status-pill ${task.status}`}>{statusLabels[task.status]}</span></td>
                      <td className="date-cell">{new Date(`${task.updated_at.replace(' ', 'T')}Z`).toLocaleDateString()}</td>
                    </tr>
                  ))}</tbody>
                </table>
              </div>
            )}
          </section>

          <section className="panel create-panel">
            <div className="panel-heading"><div><h2>Plan a task</h2><p>Capture the next thing to work on</p></div><span className="plus-mark">＋</span></div>
            <form onSubmit={createTask} className="task-form">
              <label htmlFor="task-title">Task title <span>*</span></label>
              <input id="task-title" value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Draft this week's campaign" maxLength={200} required />
              <label htmlFor="task-surface">Web surface <small>Optional</small></label>
              <input id="task-surface" type="url" value={surface} onChange={(event) => setSurface(event.target.value)} placeholder="https://…" maxLength={2048} />
              <label htmlFor="task-notes">Context <small>Optional</small></label>
              <textarea id="task-notes" value={notes} onChange={(event) => setNotes(event.target.value)} placeholder="Add a brief, links, or anything Muse should know…" rows={4} maxLength={5000} />
              <button className="primary-button" type="submit" disabled={saving || !title.trim()}>{saving ? 'Saving…' : 'Add to queue'} <span>↗</span></button>
              <p className="form-hint">Tasks are notes for your attended workflow. Muse Hub does not run them automatically.</p>
            </form>
          </section>
        </section>
        <footer className="page-footer"><span>Built for focused work.</span><span>Local data · Manual task updates</span></footer>
      </main>
    </div>
  );
}
