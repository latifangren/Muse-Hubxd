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
type Profile = {
  id: number;
  name: string;
  data_dir_path: string;
  purpose: string;
  required_extensions: string;
  last_known_pid: number | null;
  is_running: boolean;
  created_at: string;
  updated_at: string;
};
type ChromeInfo = { path: string | null; source: string | null };
type View = 'tasks' | 'profiles';

const statusLabels: Record<TaskStatus, string> = {
  planned: 'Planned',
  in_progress: 'In progress',
  awaiting_review: 'Awaiting review',
  done: 'Done',
  failed: 'Failed',
  cancelled: 'Cancelled',
};

export default function App() {
  const [view, setView] = useState<View>('tasks');
  const [tasks, setTasks] = useState<Task[]>([]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [chrome, setChrome] = useState<ChromeInfo>({ path: null, source: null });
  const [title, setTitle] = useState('');
  const [surface, setSurface] = useState('');
  const [notes, setNotes] = useState('');
  const [profileName, setProfileName] = useState('');
  const [profilePurpose, setProfilePurpose] = useState('');
  const [editingProfileId, setEditingProfileId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [profileSaving, setProfileSaving] = useState(false);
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

  const loadProfiles = useCallback(async () => {
    setError('');
    try {
      const [profileResponse, chromeResponse] = await Promise.all([
        fetch('/api/profiles'), fetch('/api/profiles/chrome'),
      ]);
      if (!profileResponse.ok || !chromeResponse.ok) throw new Error('Could not load browser profiles.');
      setProfiles(await profileResponse.json() as Profile[]);
      setChrome(await chromeResponse.json() as ChromeInfo);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while loading profiles.');
    }
  }, []);

  useEffect(() => { void loadTasks(); }, [loadTasks]);
  useEffect(() => { if (view === 'profiles') void loadProfiles(); }, [view, loadProfiles]);

  async function createTask(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    setSaving(true);
    setError('');
    try {
      const response = await fetch('/api/tasks', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title, target_surface_url: surface, notes }),
      });
      if (!response.ok) throw new Error(await response.text() || 'Could not save task.');
      setTitle(''); setSurface(''); setNotes('');
      await loadTasks();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while saving task.');
    } finally {
      setSaving(false);
    }
  }

  async function createProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!profileName.trim()) return;
    setProfileSaving(true); setError('');
    try {
      const editing = editingProfileId !== null;
      const response = await fetch(editing ? `/api/profiles/${editingProfileId}` : '/api/profiles', {
        method: editing ? 'PUT' : 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name: profileName, purpose: profilePurpose }),
      });
      if (!response.ok) throw new Error(await response.text() || (editing ? 'Could not update profile.' : 'Could not create profile.'));
      setProfileName(''); setProfilePurpose(''); setEditingProfileId(null);
      await loadProfiles();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while creating profile.');
    } finally {
      setProfileSaving(false);
    }
  }

  function editProfile(profile: Profile) {
    setEditingProfileId(profile.id);
    setProfileName(profile.name);
    setProfilePurpose(profile.purpose);
    setError('');
  }

  function cancelProfileEdit() {
    setEditingProfileId(null);
    setProfileName('');
    setProfilePurpose('');
  }

  async function launchProfile(profile: Profile) {
    setError('');
    try {
      const response = await fetch(`/api/profiles/${profile.id}/launch`, { method: 'POST' });
      if (!response.ok) throw new Error(await response.text() || 'Could not launch Chrome.');
      await loadProfiles();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Unexpected error while launching Chrome.');
    }
  }

  const activeCount = tasks.filter((task) => task.status === 'in_progress').length;
  const reviewCount = tasks.filter((task) => task.status === 'awaiting_review').length;

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#home" aria-label="Muse Hub home">
          <span className="brand-mark">m</span><span>Muse <strong>Hub</strong></span>
        </a>
        <div className="workspace-label">WORKSPACE</div>
        <nav className="nav-list" aria-label="Main navigation">
          <button className={`nav-item ${view === 'tasks' ? 'selected' : ''}`} onClick={() => setView('tasks')}><span className="nav-icon">▤</span>Task planner<span className="nav-count">{tasks.length}</span></button>
          <button className={`nav-item ${view === 'profiles' ? 'selected' : ''}`} onClick={() => setView('profiles')}><span className="nav-icon">◫</span>Browser profiles<span className="nav-count">{profiles.length}</span></button>
          <span className="nav-item disabled" aria-disabled="true"><span className="nav-icon">◷</span>Review gate<span className="soon">Soon</span></span>
        </nav>
        <div className="sidebar-bottom">
          <span className="local-indicator"><i />Local workspace</span>
          <span className="sidebar-version">Workspace · Phase 2</span>
        </div>
      </aside>

      <main className="main-content" id="home">
        <header className="topbar">
          <div className="breadcrumbs">Workspace <span>/</span> {view === 'tasks' ? 'Overview' : 'Browser profiles'}</div>
          <div className="connection"><i />Local only</div>
        </header>

        {view === 'tasks' ? (
          <>
            <section className="page-heading">
              <div><p className="eyebrow">YOUR MISSION CONTROL</p><h1>Task planner</h1><p className="subtitle">Plan work, keep context close, and track progress with Muse.</p></div>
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
                <div className="panel-heading"><div><h2>Queue</h2><p>Your planned and active work</p></div><span className="queue-total">{tasks.length} {tasks.length === 1 ? 'task' : 'tasks'}</span></div>
                {error && <div className="error-banner" role="alert">{error}</div>}
                {loading ? <div className="empty-state"><span className="loader" />Loading your workspace…</div> : tasks.length === 0 ? (
                  <div className="empty-state"><span className="empty-icon">✳</span><strong>Your queue is clear</strong><p>Add a task to start planning your next session.</p></div>
                ) : (
                  <div className="table-wrap"><table><thead><tr><th>Task</th><th>Surface</th><th>Status</th><th>Updated</th></tr></thead><tbody>{tasks.map((task) => (
                    <tr key={task.id}><td><strong className="task-title">{task.title}</strong>{task.notes && <span className="task-notes">{task.notes}</span>}</td><td>{task.target_surface_url ? <span className="surface-url">{task.target_surface_url}</span> : <span className="muted">—</span>}</td><td><span className={`status-pill ${task.status}`}>{statusLabels[task.status]}</span></td><td className="date-cell">{new Date(`${task.updated_at.replace(' ', 'T')}Z`).toLocaleDateString()}</td></tr>
                  ))}</tbody></table></div>
                )}
              </section>
              <section className="panel create-panel"><div className="panel-heading"><div><h2>Plan a task</h2><p>Capture the next thing to work on</p></div><span className="plus-mark">＋</span></div>
                <form onSubmit={createTask} className="task-form"><label htmlFor="task-title">Task title <span>*</span></label><input id="task-title" value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Draft this week's campaign" maxLength={200} required /><label htmlFor="task-surface">Web surface <small>Optional</small></label><input id="task-surface" type="url" value={surface} onChange={(event) => setSurface(event.target.value)} placeholder="https://…" maxLength={2048} /><label htmlFor="task-notes">Context <small>Optional</small></label><textarea id="task-notes" value={notes} onChange={(event) => setNotes(event.target.value)} placeholder="Add a brief, links, or anything Muse should know…" rows={4} maxLength={5000} /><button className="primary-button" type="submit" disabled={saving || !title.trim()}>{saving ? 'Saving…' : 'Add to queue'} <span>↗</span></button><p className="form-hint">Tasks are notes for your attended workflow. Muse Hub does not run them automatically.</p></form>
              </section>
            </section>
          </>
        ) : (
          <>
            <section className="page-heading"><div><p className="eyebrow">LOCAL BROWSER WORKSPACES</p><h1>Browser profiles</h1><p className="subtitle">Keep browser sessions separate. Muse Hub never reads or deletes profile data.</p></div><button className="refresh-button" type="button" onClick={() => void loadProfiles()}>↻ <span>Refresh status</span></button></section>
            {error && <div className="error-banner profile-error" role="alert">{error}</div>}
            <section className="profile-layout">
              <section className="panel profile-list-panel"><div className="panel-heading"><div><h2>Your profiles</h2><p>Each profile uses its own Chrome data directory</p></div><span className="queue-total">{profiles.length} {profiles.length === 1 ? 'profile' : 'profiles'}</span></div>
                {profiles.length === 0 ? <div className="empty-state"><span className="empty-icon">◫</span><strong>No browser profiles yet</strong><p>Create a profile to give each account its own browser session.</p></div> : <div className="profile-list">{profiles.map((profile) => (
                  <article className="profile-card" key={profile.id}><div className="profile-card-top"><span className="profile-icon">◫</span><span className={`profile-state ${profile.is_running ? 'running' : ''}`}><i />{profile.is_running ? 'Running' : 'Closed'}</span></div><h3>{profile.name}</h3><p>{profile.purpose || 'No purpose set'}</p><div className="profile-path" title={profile.data_dir_path}>{profile.data_dir_path}</div>{profile.last_known_pid && <div className="profile-pid">Process ID · {profile.last_known_pid}</div>}<button className="secondary-button" type="button" onClick={() => editProfile(profile)}>Edit details</button><button className="primary-button profile-launch" type="button" disabled={profile.is_running} onClick={() => void launchProfile(profile)}>{profile.is_running ? 'Already running' : 'Launch in Chrome'} <span>{profile.is_running ? '✓' : '↗'}</span></button></article>
                ))}</div>}
              </section>
              <aside className="profile-side-column">
                <section className="panel profile-form-panel"><div className="panel-heading"><div><h2>{editingProfileId === null ? 'New profile' : 'Edit profile'}</h2><p>{editingProfileId === null ? 'Create an isolated Chrome workspace' : 'Change the name or purpose'}</p></div><span className="plus-mark">＋</span></div>
                  <form className="task-form" onSubmit={createProfile}><label htmlFor="profile-name">Profile name <span>*</span></label><input id="profile-name" value={profileName} onChange={(event) => setProfileName(event.target.value)} placeholder="e.g. Instagram Business" maxLength={100} required /><label htmlFor="profile-purpose">Purpose <small>Optional</small></label><textarea id="profile-purpose" value={profilePurpose} onChange={(event) => setProfilePurpose(event.target.value)} placeholder="What account or work is this profile for?" rows={3} maxLength={500} /><button className="primary-button" type="submit" disabled={profileSaving || !profileName.trim()}>{profileSaving ? 'Saving…' : editingProfileId === null ? 'Create profile' : 'Save profile'} <span>↗</span></button>{editingProfileId !== null && <button className="secondary-button cancel-edit" type="button" onClick={cancelProfileEdit}>Cancel</button>}<p className="form-hint">Chrome creates its session files the first time you launch it. Muse extension installation remains a manual step.</p></form>
                </section>
                <section className="panel chrome-info-panel"><div className="panel-heading"><div><h2>Chrome executable</h2><p>{chrome.path ? `Found via ${chrome.source}` : 'Not found automatically'}</p></div><span className={`chrome-status ${chrome.path ? 'available' : ''}`}><i /></span></div><div className="chrome-path">{chrome.path || 'Set MUSE_HUB_CHROME_PATH before starting the backend.'}</div></section>
                <p className="profile-safety-note">Profiles are stored in your local Muse Hub data directory. Profile folders are never removed by the app. Chrome launches without a remote debugging port.</p>
              </aside>
            </section>
          </>
        )}
        <footer className="page-footer"><span>Built for focused work.</span><span>Local data · Manual task updates</span></footer>
      </main>
    </div>
  );
}
