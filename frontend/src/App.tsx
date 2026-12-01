import { useCallback, useEffect, useMemo, useState, type FormEvent } from 'react';

type TaskStatus = 'planned' | 'in_progress' | 'awaiting_review' | 'done' | 'failed' | 'cancelled';
type StatusSource = 'manual' | 'agent_reported' | 'observed';
type Task = {
  id: number;
  title: string;
  profile_id: number | null;
  target_surface_url: string;
  status: TaskStatus;
  status_source: StatusSource;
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
  process_status: 'active' | 'closed' | 'not_tracked';
  storage_kind: 'managed' | 'existing';
  chrome_profile_directory: string;
  user_data_root_path: string | null;
  created_at: string;
  updated_at: string;
};
type Review = {
  id: number;
  task_id: number;
  action_type: string;
  payload_preview: string;
  status: 'pending' | 'approved' | 'rejected';
  reviewer_notes: string;
  reviewed_at: string | null;
  created_at: string;
};
type Activity = {
  id: number;
  task_id: number;
  activity_type: string;
  from_status: TaskStatus | null;
  to_status: TaskStatus | null;
  source: StatusSource;
  details: string;
  created_at: string;
};
type ChromeInfo = { path: string | null; source: string | null };
type ExistingChromeProfile = { directory: string; name: string; user_data_root_path: string };
type View = 'tasks' | 'profiles' | 'reviews';

const statusLabels: Record<TaskStatus, string> = {
  planned: 'Planned', in_progress: 'In progress', awaiting_review: 'Awaiting review',
  done: 'Done', failed: 'Failed', cancelled: 'Cancelled',
};
const statusOptions: TaskStatus[] = ['planned', 'in_progress', 'awaiting_review', 'done', 'failed', 'cancelled'];

async function api<T>(url: string, options?: RequestInit): Promise<T> {
  const response = await fetch(url, options);
  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Request failed (${response.status})`);
  }
  return await response.json() as T;
}

function localDate(value: string) {
  return new Date(`${value.replace(' ', 'T')}Z`).toLocaleString();
}

export default function App() {
  const [view, setView] = useState<View>('tasks');
  const [tasks, setTasks] = useState<Task[]>([]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [reviews, setReviews] = useState<Review[]>([]);
  const [activities, setActivities] = useState<Activity[]>([]);
  const [chrome, setChrome] = useState<ChromeInfo>({ path: null, source: null });
  const [existingChromeProfiles, setExistingChromeProfiles] = useState<ExistingChromeProfile[]>([]);
  const [selectedChromeDirectory, setSelectedChromeDirectory] = useState('');
  const [existingProfileName, setExistingProfileName] = useState('');
  const [existingProfilePurpose, setExistingProfilePurpose] = useState('');
  const [title, setTitle] = useState('');
  const [surface, setSurface] = useState('');
  const [notes, setNotes] = useState('');
  const [taskProfileId, setTaskProfileId] = useState('');
  const [reviewAction, setReviewAction] = useState('Publish or submit content');
  const [reviewPreview, setReviewPreview] = useState('');
  const [statusSource, setStatusSource] = useState<StatusSource>('manual');
  const [statusFilter, setStatusFilter] = useState('all');
  const [profileFilter, setProfileFilter] = useState('all');
  const [search, setSearch] = useState('');
  const [selectedTaskId, setSelectedTaskId] = useState<number | null>(null);
  const [editingTaskId, setEditingTaskId] = useState<number | null>(null);
  const [editTitle, setEditTitle] = useState('');
  const [editSurface, setEditSurface] = useState('');
  const [editNotes, setEditNotes] = useState('');
  const [editArtifact, setEditArtifact] = useState('');
  const [editProfileId, setEditProfileId] = useState('');
  const [profileName, setProfileName] = useState('');
  const [profilePurpose, setProfilePurpose] = useState('');
  const [editingProfileId, setEditingProfileId] = useState<number | null>(null);
  const [reviewNotes, setReviewNotes] = useState<Record<number, string>>({});
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [profileSaving, setProfileSaving] = useState(false);
  const [error, setError] = useState('');

  const loadTasks = useCallback(async () => {
    try { setTasks(await api<Task[]>('/api/tasks')); }
    catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not load tasks.'); }
    finally { setLoading(false); }
  }, []);

  const loadReviews = useCallback(async () => {
    try { setReviews(await api<Review[]>('/api/reviews')); }
    catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not load reviews.'); }
  }, []);

  const loadProfiles = useCallback(async () => {
    try {
      const [items, chromeInfo, discoveredProfiles] = await Promise.all([
        api<Profile[]>('/api/profiles'),
        api<ChromeInfo>('/api/profiles/chrome'),
        api<ExistingChromeProfile[]>('/api/profiles/discover'),
      ]);
      setProfiles(items);
      setChrome(chromeInfo);
      setExistingChromeProfiles(discoveredProfiles);
      if (!selectedChromeDirectory && discoveredProfiles.length > 0) {
        setSelectedChromeDirectory(discoveredProfiles[0].directory);
        setExistingProfileName(discoveredProfiles[0].name);
      } else if (selectedChromeDirectory && !discoveredProfiles.some((item) => item.directory === selectedChromeDirectory)) {
        setSelectedChromeDirectory('');
      }
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not load browser profiles.'); }
  }, [selectedChromeDirectory]);

  useEffect(() => { void loadTasks(); void loadReviews(); void loadProfiles(); }, [loadTasks, loadProfiles, loadReviews]);

  useEffect(() => {
    if (view !== 'profiles') return;
    let refreshInFlight = false;
    const refreshIfVisible = () => {
      if (document.visibilityState !== 'visible' || refreshInFlight) return;
      refreshInFlight = true;
      void loadProfiles().finally(() => { refreshInFlight = false; });
    };
    refreshIfVisible();
    const timer = window.setInterval(refreshIfVisible, 3000);
    document.addEventListener('visibilitychange', refreshIfVisible);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', refreshIfVisible);
    };
  }, [view, loadProfiles]);

  useEffect(() => {
    if (selectedTaskId === null) { setActivities([]); return; }
    api<Activity[]>(`/api/tasks/${selectedTaskId}/activity`)
      .then(setActivities)
      .catch((cause: unknown) => setError(cause instanceof Error ? cause.message : 'Could not load task history.'));
  }, [selectedTaskId, tasks, reviews]);

  async function createTask(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    setSaving(true); setError('');
    try {
      const task = await api<Task>('/api/tasks', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title, profile_id: taskProfileId ? Number(taskProfileId) : null, target_surface_url: surface, notes }),
      });
      setTitle(''); setSurface(''); setNotes(''); setTaskProfileId('');
      setSelectedTaskId(task.id);
      await loadTasks();
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not save task.'); }
    finally { setSaving(false); }
  }

  async function changeStatus(task: Task, status: TaskStatus) {
    setError('');
    try {
      await api<Task>(`/api/tasks/${task.id}/status`, {
        method: 'PATCH', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ status, status_source: statusSource }),
      });
      await loadTasks();
      if (status === 'awaiting_review') await loadReviews();
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not update task status.'); }
  }

  async function requestReview(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (selectedTaskId === null || !reviewAction.trim()) return;
    setSaving(true); setError('');
    try {
      await api<Review>('/api/reviews', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ task_id: selectedTaskId, action_type: reviewAction, payload_preview: reviewPreview }),
      });
      setReviewPreview('');
      await Promise.all([loadTasks(), loadReviews()]);
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not request review.'); }
    finally { setSaving(false); }
  }

  async function decideReview(review: Review, status: 'approved' | 'rejected') {
    setError('');
    try {
      await api<Review>(`/api/reviews/${review.id}`, {
        method: 'PATCH', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ status, reviewer_notes: reviewNotes[review.id] ?? '' }),
      });
      await Promise.all([loadReviews(), loadTasks()]);
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not save review decision.'); }
  }

  function startTaskEdit(task: Task) {
    setEditingTaskId(task.id); setEditTitle(task.title); setEditSurface(task.target_surface_url);
    setEditNotes(task.notes); setEditArtifact(task.artifact_url); setEditProfileId(task.profile_id?.toString() ?? '');
  }

  async function saveTaskEdit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (editingTaskId === null) return;
    setSaving(true); setError('');
    try {
      await api<Task>(`/api/tasks/${editingTaskId}`, {
        method: 'PUT', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title: editTitle, target_surface_url: editSurface, notes: editNotes,
          artifact_url: editArtifact, profile_id: editProfileId ? Number(editProfileId) : null }),
      });
      setEditingTaskId(null);
      await loadTasks();
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not update task.'); }
    finally { setSaving(false); }
  }

  async function createProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!profileName.trim()) return;
    setProfileSaving(true); setError('');
    try {
      const editing = editingProfileId !== null;
      await api<Profile>(editing ? `/api/profiles/${editingProfileId}` : '/api/profiles', {
        method: editing ? 'PUT' : 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name: profileName, purpose: profilePurpose }),
      });
      setProfileName(''); setProfilePurpose(''); setEditingProfileId(null);
      await loadProfiles();
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not save profile.'); }
    finally { setProfileSaving(false); }
  }

  async function importExistingProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedChromeDirectory || !existingProfileName.trim()) return;
    setProfileSaving(true); setError('');
    try {
      await api<Profile>('/api/profiles/import', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name: existingProfileName,
          purpose: existingProfilePurpose,
          chrome_profile_directory: selectedChromeDirectory,
        }),
      });
      setExistingProfilePurpose('');
      await loadProfiles();
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not add the Chrome profile.'); }
    finally { setProfileSaving(false); }
  }

  function editProfile(profile: Profile) {
    setEditingProfileId(profile.id); setProfileName(profile.name); setProfilePurpose(profile.purpose); setError('');
  }
  function cancelProfileEdit() { setEditingProfileId(null); setProfileName(''); setProfilePurpose(''); }

  async function launchProfile(profile: Profile) {
    setError('');
    try { await api<Profile>(`/api/profiles/${profile.id}/launch`, { method: 'POST' }); await loadProfiles(); }
    catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not launch Chrome.'); }
  }

  async function openTaskSurface(task: Task) {
    const url = task.target_surface_url.trim();
    if (!url) return;
    setError('');
    if (task.profile_id === null) {
      window.open(url, '_blank', 'noopener,noreferrer');
      return;
    }
    try {
      await api<Profile>(`/api/profiles/${task.profile_id}/open`, {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ url }),
      });
      await loadProfiles();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not open the surface in its Chrome profile.');
    }
  }

  const pendingReviews = reviews.filter((review) => review.status === 'pending');
  const activeCount = tasks.filter((task) => task.status === 'in_progress').length;
  const reviewCount = tasks.filter((task) => task.status === 'awaiting_review').length;
  const selectedTask = tasks.find((task) => task.id === selectedTaskId) ?? null;
  const filteredTasks = useMemo(() => tasks.filter((task) => {
    const matchesStatus = statusFilter === 'all' || task.status === statusFilter;
    const matchesProfile = profileFilter === 'all' || task.profile_id?.toString() === profileFilter;
    const term = search.trim().toLowerCase();
    const matchesSearch = !term || `${task.title} ${task.notes} ${task.target_surface_url}`.toLowerCase().includes(term);
    return matchesStatus && matchesProfile && matchesSearch;
  }), [tasks, statusFilter, profileFilter, search]);

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#home" aria-label="Muse Hub home"><span className="brand-mark">m</span><span>Muse <strong>Hub</strong></span></a>
        <div className="workspace-label">WORKSPACE</div>
        <nav className="nav-list" aria-label="Main navigation">
          <button className={`nav-item ${view === 'tasks' ? 'selected' : ''}`} onClick={() => setView('tasks')}><span className="nav-icon">▤</span>Task planner<span className="nav-count">{tasks.length}</span></button>
          <button className={`nav-item ${view === 'profiles' ? 'selected' : ''}`} onClick={() => setView('profiles')}><span className="nav-icon">◫</span>Browser profiles<span className="nav-count">{profiles.length}</span></button>
          <button className={`nav-item ${view === 'reviews' ? 'selected' : ''}`} onClick={() => setView('reviews')}><span className="nav-icon">◷</span>Review gate<span className="nav-count">{pendingReviews.length}</span></button>
        </nav>
        <div className="sidebar-bottom"><span className="local-indicator"><i />Local workspace</span><span className="sidebar-version">Workspace · Phase 4</span></div>
      </aside>

      <main className="main-content" id="home">
        <header className="topbar"><div className="breadcrumbs">Workspace <span>/</span> {view === 'tasks' ? 'Task planner' : view === 'reviews' ? 'Review gate' : 'Browser profiles'}</div><div className="connection"><i />Local only</div></header>
        {error && <div className="error-banner global-error" role="alert">{error}</div>}

        {view === 'tasks' && <>
          <section className="page-heading"><div><p className="eyebrow">YOUR MISSION CONTROL</p><h1>Task planner</h1><p className="subtitle">Plan work, keep context close, and record decisions as you work with Muse.</p></div><button className="refresh-button" type="button" onClick={() => { void loadTasks(); void loadReviews(); }} aria-label="Refresh tasks">↻ <span>Refresh</span></button></section>
          <section className="stats-grid" aria-label="Task summary">
            <article className="stat-card"><span className="stat-label">All tasks</span><strong>{tasks.length.toString().padStart(2, '0')}</strong><span className="stat-foot">In your local queue</span></article>
            <article className="stat-card"><span className="stat-label">In progress</span><strong>{activeCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Status with recorded source</span></article>
            <article className="stat-card"><span className="stat-label">Needs review</span><strong>{reviewCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Waiting for your decision</span></article>
            <article className="stat-card status-card"><span className="stat-label">Workspace status</span><strong className="status-online"><i />Ready</strong><span className="stat-foot">Data stays on this device</span></article>
          </section>
          <section className="content-grid phase3-grid">
            <section className="panel task-panel">
              <div className="panel-heading"><div><h2>Queue</h2><p>Filter, update, and open task history</p></div><span className="queue-total">{filteredTasks.length} / {tasks.length}</span></div>
              <div className="queue-filters"><input aria-label="Search tasks" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search title or notes" /><select aria-label="Filter by status" value={statusFilter} onChange={(event) => setStatusFilter(event.target.value)}><option value="all">All statuses</option>{statusOptions.map((status) => <option key={status} value={status}>{statusLabels[status]}</option>)}</select><select aria-label="Filter by profile" value={profileFilter} onChange={(event) => setProfileFilter(event.target.value)}><option value="all">All profiles</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select></div>
              <div className="status-source-row"><span>Record status as</span><select aria-label="Status source" value={statusSource} onChange={(event) => setStatusSource(event.target.value as StatusSource)}><option value="manual">Owner update</option><option value="agent_reported">Agent report</option><option value="observed">Observed</option></select></div>
              {loading ? <div className="empty-state"><span className="loader" />Loading your workspace…</div> : filteredTasks.length === 0 ? <div className="empty-state"><span className="empty-icon">✳</span><strong>{tasks.length ? 'No tasks match these filters' : 'Your queue is clear'}</strong><p>{tasks.length ? 'Adjust the search or filters to see more.' : 'Add a task to start planning your next session.'}</p></div> : (
                <div className="table-wrap"><table><thead><tr><th>Task</th><th>Profile / surface</th><th>Status</th><th>Updated</th><th>Details</th></tr></thead><tbody>{filteredTasks.map((task) => (
                  <tr key={task.id} className={selectedTaskId === task.id ? 'selected-task-row' : ''}>
                    <td><button className="task-open-button" type="button" onClick={() => { setSelectedTaskId(selectedTaskId === task.id ? null : task.id); setEditingTaskId(null); }}>{task.title}</button>{task.notes && <span className="task-notes">{task.notes}</span>}</td>
                    <td><span className="profile-chip">{profiles.find((profile) => profile.id === task.profile_id)?.name ?? 'No profile'}</span>{task.target_surface_url && <button className="surface-url surface-url-button" type="button" onClick={() => void openTaskSurface(task)} title="Open this surface using the linked profile">{task.target_surface_url}</button>}</td>
                    <td><select className={`status-select ${task.status}`} aria-label={`Status for ${task.title}`} value={task.status} onChange={(event) => void changeStatus(task, event.target.value as TaskStatus)}>{statusOptions.map((status) => <option key={status} value={status} disabled={status === 'awaiting_review'}>{statusLabels[status]}</option>)}</select><small className="status-source-label">{task.status_source.replace('_', ' ')}</small></td>
                    <td className="date-cell">{new Date(`${task.updated_at.replace(' ', 'T')}Z`).toLocaleDateString()}</td>
                    <td><button className="text-button" type="button" onClick={() => { setSelectedTaskId(task.id); setEditingTaskId(null); }}>Open ↗</button></td>
                  </tr>
                ))}</tbody></table></div>
              )}
              {selectedTask && <section className="task-detail-panel">
                <div className="panel-heading"><div><h2>{editingTaskId === selectedTask.id ? 'Edit task details' : selectedTask.title}</h2><p>{editingTaskId === selectedTask.id ? 'Update context and links' : `Updated ${localDate(selectedTask.updated_at)}`}</p></div><button type="button" className="text-button" onClick={() => { setSelectedTaskId(null); setEditingTaskId(null); }}>Close ×</button></div>
                {editingTaskId === selectedTask.id ? <form className="task-form detail-form" onSubmit={saveTaskEdit}>
                  <label htmlFor="edit-task-title">Title</label><input id="edit-task-title" value={editTitle} onChange={(event) => setEditTitle(event.target.value)} maxLength={200} required />
                  <label htmlFor="edit-task-profile">Related profile</label><select id="edit-task-profile" value={editProfileId} onChange={(event) => setEditProfileId(event.target.value)}><option value="">No profile</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select>
                  <label htmlFor="edit-task-surface">Web surface</label><input id="edit-task-surface" type="url" value={editSurface} onChange={(event) => setEditSurface(event.target.value)} maxLength={2048} />
                  <label htmlFor="edit-task-notes">Progress notes</label><textarea id="edit-task-notes" value={editNotes} onChange={(event) => setEditNotes(event.target.value)} rows={4} maxLength={5000} />
                  <label htmlFor="edit-task-artifact">Artifact link</label><input id="edit-task-artifact" type="url" value={editArtifact} onChange={(event) => setEditArtifact(event.target.value)} maxLength={2048} />
                  <button className="primary-button" type="submit" disabled={saving}>{saving ? 'Saving…' : 'Save details'}</button><button className="secondary-button" type="button" onClick={() => setEditingTaskId(null)}>Cancel</button>
                </form> : <>
                  <div className="task-detail-actions"><div className="task-launch-actions"><button className="secondary-button" type="button" onClick={() => startTaskEdit(selectedTask)}>Edit details</button>{selectedTask.profile_id !== null && <button className="secondary-button" type="button" onClick={() => { const profile = profiles.find((item) => item.id === selectedTask.profile_id); if (profile) void launchProfile(profile); }}>Open profile</button>}{selectedTask.target_surface_url && <button className="secondary-button" type="button" onClick={() => void openTaskSurface(selectedTask)}>{selectedTask.profile_id !== null ? 'Open surface in profile' : 'Open surface'}</button>}</div><span className={`status-pill ${selectedTask.status}`}>{statusLabels[selectedTask.status]} · {selectedTask.status_source.replace('_', ' ')}</span></div>
                  {selectedTask.target_surface_url && <p className="detail-line"><strong>Surface</strong><span>{selectedTask.target_surface_url}</span></p>}
                  {selectedTask.artifact_url && <p className="detail-line"><strong>Artifact</strong><a href={selectedTask.artifact_url} target="_blank" rel="noreferrer">{selectedTask.artifact_url}</a></p>}
                  {selectedTask.notes && <p className="detail-notes">{selectedTask.notes}</p>}
                  <form className="review-request-form" onSubmit={requestReview}><h3>Request a review</h3><label htmlFor="review-action">Action for approval</label><input id="review-action" value={reviewAction} onChange={(event) => setReviewAction(event.target.value)} maxLength={200} required /><label htmlFor="review-preview">Content preview</label><textarea id="review-preview" value={reviewPreview} onChange={(event) => setReviewPreview(event.target.value)} placeholder="Paste the draft or describe what will be submitted" rows={3} maxLength={5000} /><button className="secondary-button" type="submit" disabled={saving || selectedTask.status === 'done' || selectedTask.status === 'cancelled' || selectedTask.status === 'failed'}>{saving ? 'Saving…' : 'Send to review gate'}</button></form>
                  <div className="activity-list"><h3>Activity history</h3>{activities.length === 0 ? <p className="muted">No history yet.</p> : activities.map((activity) => <article className="activity-item" key={activity.id}><span className="activity-dot" /><div><strong>{activity.activity_type.replaceAll('_', ' ')}</strong>{activity.from_status && activity.to_status && activity.from_status !== activity.to_status && <span>{statusLabels[activity.from_status]} → {statusLabels[activity.to_status]}</span>}{activity.details && <p>{activity.details}</p>}<small>{activity.source.replace('_', ' ')} · {localDate(activity.created_at)}</small></div></article>)}</div>
                </>}
              </section>}
            </section>
            <section className="panel create-panel"><div className="panel-heading"><div><h2>Plan a task</h2><p>Capture the next thing to work on</p></div><span className="plus-mark">＋</span></div>
              <form onSubmit={createTask} className="task-form"><label htmlFor="task-title">Task title <span>*</span></label><input id="task-title" value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Draft this week's campaign" maxLength={200} required /><label htmlFor="task-profile">Related profile <small>Optional</small></label><select id="task-profile" value={taskProfileId} onChange={(event) => setTaskProfileId(event.target.value)}><option value="">No profile</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select><label htmlFor="task-surface">Web surface <small>Optional</small></label><input id="task-surface" type="url" value={surface} onChange={(event) => setSurface(event.target.value)} placeholder="https://…" maxLength={2048} /><label htmlFor="task-notes">Context <small>Optional</small></label><textarea id="task-notes" value={notes} onChange={(event) => setNotes(event.target.value)} placeholder="Add a brief, links, or anything Muse should know…" rows={4} maxLength={5000} /><button className="primary-button" type="submit" disabled={saving || !title.trim()}>{saving ? 'Saving…' : 'Add to queue'} <span>↗</span></button><p className="form-hint">Tasks are notes for your attended workflow. Muse Hub does not run them automatically.</p></form>
            </section>
          </section>
        </>}

        {view === 'reviews' && <>
          <section className="page-heading"><div><p className="eyebrow">MANUAL APPROVAL</p><h1>Review gate</h1><p className="subtitle">Inspect a preview, then record an approval or rejection.</p></div><button className="refresh-button" type="button" onClick={() => { void loadReviews(); void loadTasks(); }}>↻ <span>Refresh</span></button></section>
          <section className="review-page-summary"><strong>{pendingReviews.length} pending</strong><span>Approvals are recorded locally with your decision and notes.</span></section>
          {reviews.length === 0 ? <section className="panel empty-state"><span className="empty-icon">◷</span><strong>No review requests</strong><p>Open a task and send an action for approval.</p></section> : <section className="review-list">{reviews.map((review) => {
            const task = tasks.find((item) => item.id === review.task_id);
            return <article className="panel review-card" key={review.id}><div className="review-card-heading"><div><p className="eyebrow">{task?.title ?? `Task ${review.task_id}`}</p><h2>{review.action_type}</h2></div><span className={`review-state ${review.status}`}>{review.status}</span></div><p className="review-preview">{review.payload_preview || 'No content preview provided.'}</p><small className="review-date">Requested {localDate(review.created_at)}{review.reviewed_at ? ` · Decided ${localDate(review.reviewed_at)}` : ''}</small>{review.status === 'pending' ? <><label htmlFor={`review-notes-${review.id}`}>Decision notes <small>Optional</small></label><textarea id={`review-notes-${review.id}`} value={reviewNotes[review.id] ?? ''} onChange={(event) => setReviewNotes({ ...reviewNotes, [review.id]: event.target.value })} rows={2} maxLength={2000} placeholder="Add a note for the audit history" /><div className="review-actions"><button className="primary-button" type="button" onClick={() => void decideReview(review, 'approved')}>Approve</button><button className="reject-button" type="button" onClick={() => void decideReview(review, 'rejected')}>Reject</button></div></> : <p className="review-notes-saved">Decision notes: {review.reviewer_notes || 'None'}</p>}</article>;
          })}</section>}
        </>}

        {view === 'profiles' && <>
          <section className="page-heading"><div><p className="eyebrow">LOCAL BROWSER WORKSPACES</p><h1>Browser profiles</h1><p className="subtitle">Use isolated workspaces or connect an existing Chrome profile with its login session.</p></div><button className="refresh-button" type="button" onClick={() => void loadProfiles()}>↻ <span>Refresh status</span></button></section>
          {error && <div className="error-banner profile-error" role="alert">{error}</div>}
          <section className="profile-layout">
            <section className="panel profile-list-panel"><div className="panel-heading"><div><h2>Your profiles</h2><p>Managed workspaces and existing local Chrome sessions</p></div><span className="queue-total">{profiles.length} {profiles.length === 1 ? 'profile' : 'profiles'}</span></div>
              {profiles.length === 0 ? <div className="empty-state"><span className="empty-icon">◫</span><strong>No browser profiles yet</strong><p>Create a profile to give each account its own browser session.</p></div> : <div className="profile-list">{profiles.map((profile) => (
                <article className="profile-card" key={profile.id}><div className="profile-card-top"><span className="profile-icon">◫</span><span className={`profile-state ${profile.is_running ? 'running' : ''}`} title={profile.is_running ? 'A matching Chrome process was found.' : profile.process_status === 'not_tracked' ? 'Chrome does not expose enough command-line detail to verify whether this existing profile is open.' : 'No matching Hub-launched Chrome process is active.'}><i />{profile.process_status === 'active' ? 'Process active' : profile.process_status === 'not_tracked' ? 'Not tracked' : 'Closed'}</span></div><h3>{profile.name}</h3><p>{profile.storage_kind === 'existing' ? 'Existing Chrome profile · session kept in place' : 'Hub-managed isolated profile'}{profile.purpose ? ` · ${profile.purpose}` : ''}</p><div className="profile-path" title={profile.data_dir_path}>{profile.storage_kind === 'existing' && profile.user_data_root_path ? `${profile.user_data_root_path}\\${profile.chrome_profile_directory}` : profile.data_dir_path}</div>{profile.last_known_pid && <div className="profile-pid">Process ID · {profile.last_known_pid}</div>}<button className="secondary-button" type="button" onClick={() => editProfile(profile)}>Edit details</button><button className="primary-button profile-launch" type="button" onClick={() => void launchProfile(profile)}>{profile.is_running ? 'Open Chrome window' : profile.storage_kind === 'existing' ? 'Open existing profile' : 'Launch in Chrome'} <span>↗</span></button></article>
              ))}</div>}
            </section>
            <aside className="profile-side-column">
              <section className="panel profile-form-panel"><div className="panel-heading"><div><h2>{editingProfileId === null ? 'New profile' : 'Edit profile'}</h2><p>{editingProfileId === null ? 'Create an isolated Chrome workspace' : 'Change the name or purpose'}</p></div><span className="plus-mark">＋</span></div>
                <form className="task-form" onSubmit={createProfile}><label htmlFor="profile-name">Profile name <span>*</span></label><input id="profile-name" value={profileName} onChange={(event) => setProfileName(event.target.value)} placeholder="e.g. Instagram Business" maxLength={100} required /><label htmlFor="profile-purpose">Purpose <small>Optional</small></label><textarea id="profile-purpose" value={profilePurpose} onChange={(event) => setProfilePurpose(event.target.value)} placeholder="What account or work is this profile for?" rows={3} maxLength={500} /><button className="primary-button" type="submit" disabled={profileSaving || !profileName.trim()}>{profileSaving ? 'Saving…' : editingProfileId === null ? 'Create profile' : 'Save profile'} <span>↗</span></button>{editingProfileId !== null && <button className="secondary-button cancel-edit" type="button" onClick={cancelProfileEdit}>Cancel</button>}<p className="form-hint">Chrome creates its session files the first time you launch it. Muse extension installation remains a manual step.</p></form>
              </section>
              <section className="panel profile-form-panel"><div className="panel-heading"><div><h2>Use existing Chrome profile</h2><p>Keep its current login session</p></div><span className="profile-icon">↗</span></div>
                <form className="task-form" onSubmit={importExistingProfile}><label htmlFor="existing-profile-source">Detected profile <span>*</span></label><select id="existing-profile-source" value={selectedChromeDirectory} onChange={(event) => { const candidate = existingChromeProfiles.find((item) => item.directory === event.target.value); setSelectedChromeDirectory(event.target.value); if (candidate) setExistingProfileName(candidate.name); }} required><option value="">{existingChromeProfiles.length ? 'Choose a Chrome profile' : 'No profiles discovered'}</option>{existingChromeProfiles.map((candidate) => { const added = profiles.some((item) => item.storage_kind === 'existing' && item.chrome_profile_directory === candidate.directory && item.user_data_root_path === candidate.user_data_root_path); return <option key={`${candidate.user_data_root_path}:${candidate.directory}`} value={candidate.directory} disabled={added}>{candidate.name} · {candidate.directory}{added ? ' (already added)' : ''}</option>; })}</select><label htmlFor="existing-profile-name">Muse Hub name <span>*</span></label><input id="existing-profile-name" value={existingProfileName} onChange={(event) => setExistingProfileName(event.target.value)} placeholder="e.g. Instagram Business" maxLength={100} required /><label htmlFor="existing-profile-purpose">Purpose <small>Optional</small></label><textarea id="existing-profile-purpose" value={existingProfilePurpose} onChange={(event) => setExistingProfilePurpose(event.target.value)} placeholder="What account or work is this profile for?" rows={2} maxLength={500} /><button className="primary-button" type="submit" disabled={profileSaving || !selectedChromeDirectory || !existingProfileName.trim() || existingChromeProfiles.some((candidate) => candidate.directory === selectedChromeDirectory && profiles.some((item) => item.storage_kind === 'existing' && item.chrome_profile_directory === candidate.directory && item.user_data_root_path === candidate.user_data_root_path))}>{profileSaving ? 'Adding…' : 'Use this profile'} <span>↗</span></button><p className="form-hint">Muse Hub stores the profile location. Chrome keeps and uses its existing session files.</p></form>
              </section>
              <section className="panel chrome-info-panel"><div className="panel-heading"><div><h2>Chrome executable</h2><p>{chrome.path ? `Found via ${chrome.source}` : 'Not found automatically'}</p></div><span className={`chrome-status ${chrome.path ? 'available' : ''}`}><i /></span></div><div className="chrome-path">{chrome.path || 'Set MUSE_HUB_CHROME_PATH before starting the backend.'}</div></section>
              <p className="profile-safety-note">Hub reads Chrome’s Local State profile names to list available profiles. It does not copy or delete profile data. Chrome may keep running after its windows close; for existing profiles, status may show Not tracked when process details are unavailable. No remote debugging port is opened.</p>
            </aside>
          </section>
        </>}
        <footer className="page-footer"><span>Built for focused work.</span><span>Local data · Manual task updates</span></footer>
      </main>
    </div>
  );
}
