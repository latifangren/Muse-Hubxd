import { useCallback, useEffect, useMemo, useState } from 'react';
import { api, errorMessage, jsonRequest } from '../../shared/api/client';
import type { Activity, Profile, Review, Task, TaskStatus, WorkspaceCounts } from '../../shared/types';
import { TaskCreateForm } from './TaskCreateForm';
import { TaskDetailPanel } from './TaskDetailPanel';
import { TaskQueue } from './TaskQueue';

type Props = { onCountsChange: (counts: Partial<WorkspaceCounts>) => void };

export function TasksPage({ onCountsChange }: Props) {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [reviews, setReviews] = useState<Review[]>([]);
  const [activities, setActivities] = useState<Activity[]>([]);
  const [selectedTaskId, setSelectedTaskId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const loadTasks = useCallback(async () => {
    try {
      const items = await api<Task[]>('/api/tasks');
      setTasks(items);
      onCountsChange({ tasks: items.length });
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load tasks.'));
    } finally {
      setLoading(false);
    }
  }, [onCountsChange]);

  const loadProfiles = useCallback(async () => {
    try {
      const items = await api<Profile[]>('/api/profiles');
      setProfiles(items);
      onCountsChange({ profiles: items.length });
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load browser profiles.'));
    }
  }, [onCountsChange]);

  const loadReviews = useCallback(async () => {
    try {
      const items = await api<Review[]>('/api/reviews');
      setReviews(items);
      onCountsChange({ pendingReviews: items.filter((review) => review.status === 'pending').length });
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load reviews.'));
    }
  }, [onCountsChange]);

  useEffect(() => { void loadTasks(); void loadProfiles(); void loadReviews(); }, [loadTasks, loadProfiles, loadReviews]);

  useEffect(() => {
    if (selectedTaskId === null) {
      setActivities([]);
      return;
    }
    api<Activity[]>(`/api/tasks/${selectedTaskId}/activity`)
      .then(setActivities)
      .catch((cause: unknown) => setError(errorMessage(cause, 'Could not load task history.')));
  }, [selectedTaskId, tasks, reviews]);

  async function createTask(input: { title: string; profile_id: number | null; target_surface_url: string; notes: string }) {
    setSaving(true);
    setError('');
    try {
      const task = await api<Task>('/api/tasks', jsonRequest('POST', input));
      setSelectedTaskId(task.id);
      await loadTasks();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not save task.'));
      throw cause;
    } finally {
      setSaving(false);
    }
  }

  async function changeStatus(task: Task, status: TaskStatus, source: Task['status_source']) {
    setError('');
    try {
      await api<Task>(`/api/tasks/${task.id}/status`, jsonRequest('PATCH', { status, status_source: source }));
      await loadTasks();
      if (status === 'awaiting_review') await loadReviews();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not update task status.'));
    }
  }

  async function saveTask(taskId: number, input: { title: string; profile_id: number | null; target_surface_url: string; notes: string; artifact_url: string }) {
    setSaving(true);
    setError('');
    try {
      await api<Task>(`/api/tasks/${taskId}`, jsonRequest('PUT', input));
      await loadTasks();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not update task.'));
      throw cause;
    } finally {
      setSaving(false);
    }
  }

  async function requestReview(taskId: number, actionType: string, preview: string) {
    setSaving(true);
    setError('');
    try {
      await api<Review>('/api/reviews', jsonRequest('POST', { task_id: taskId, action_type: actionType, payload_preview: preview }));
      await Promise.all([loadTasks(), loadReviews()]);
    } catch (cause) {
      setError(errorMessage(cause, 'Could not request review.'));
      throw cause;
    } finally {
      setSaving(false);
    }
  }

  async function launchProfile(profile: Profile) {
    setError('');
    try {
      await api<Profile>(`/api/profiles/${profile.id}/launch`, { method: 'POST' });
      await loadProfiles();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not launch Chrome.'));
    }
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
      await api<Profile>(`/api/profiles/${task.profile_id}/open`, jsonRequest('POST', { url }));
      await loadProfiles();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not open the surface in its Chrome profile.'));
    }
  }

  const selectedTask = tasks.find((task) => task.id === selectedTaskId) ?? null;
  const activeCount = useMemo(() => tasks.filter((task) => task.status === 'in_progress').length, [tasks]);
  const reviewCount = useMemo(() => tasks.filter((task) => task.status === 'awaiting_review').length, [tasks]);

  return <>
    <section className="page-heading"><div><p className="eyebrow">YOUR MISSION CONTROL</p><h1>Task planner</h1><p className="subtitle">Plan work, keep context close, and record decisions as you work with Muse.</p></div><button className="refresh-button" type="button" onClick={() => { void loadTasks(); void loadReviews(); }} aria-label="Refresh tasks">↻ <span>Refresh</span></button></section>
    {error && <div className="error-banner global-error" role="alert">{error}</div>}
    <section className="stats-grid" aria-label="Task summary">
      <article className="stat-card"><span className="stat-label">All tasks</span><strong>{tasks.length.toString().padStart(2, '0')}</strong><span className="stat-foot">In your local queue</span></article>
      <article className="stat-card"><span className="stat-label">In progress</span><strong>{activeCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Status with recorded source</span></article>
      <article className="stat-card"><span className="stat-label">Needs review</span><strong>{reviewCount.toString().padStart(2, '0')}</strong><span className="stat-foot">Waiting for your decision</span></article>
      <article className="stat-card status-card"><span className="stat-label">Workspace status</span><strong className="status-online"><i />Ready</strong><span className="stat-foot">Data stays on this device</span></article>
    </section>
    <section className="content-grid phase3-grid">
      <TaskQueue tasks={tasks} profiles={profiles} loading={loading} selectedTaskId={selectedTaskId} onSelectTask={(task) => setSelectedTaskId(selectedTaskId === task.id ? null : task.id)} onChangeStatus={changeStatus} onOpenSurface={openTaskSurface} />
      <TaskCreateForm profiles={profiles} saving={saving} onCreate={createTask} />
    </section>
    {selectedTask && <TaskDetailPanel key={selectedTask.id} task={selectedTask} profiles={profiles} activities={activities} saving={saving} onClose={() => setSelectedTaskId(null)} onSave={(input) => saveTask(selectedTask.id, input)} onRequestReview={(actionType, preview) => requestReview(selectedTask.id, actionType, preview)} onLaunchProfile={launchProfile} onOpenSurface={openTaskSurface} />}
  </>;
}
