import { useEffect, useState, type FormEvent } from 'react';
import { localDate } from '../../shared/format';
import type { Activity, Profile, Task } from '../../shared/types';
import { statusLabels } from './taskLabels';

type TaskEditInput = {
  title: string;
  profile_id: number | null;
  target_surface_url: string;
  notes: string;
  artifact_url: string;
};

type Props = {
  task: Task;
  profiles: Profile[];
  activities: Activity[];
  saving: boolean;
  onClose: () => void;
  onSave: (input: TaskEditInput) => Promise<void>;
  onRequestReview: (actionType: string, preview: string) => Promise<void>;
  onLaunchProfile: (profile: Profile) => void;
  onOpenSurface: (task: Task) => void;
};

export function TaskDetailPanel({ task, profiles, activities, saving, onClose, onSave, onRequestReview, onLaunchProfile, onOpenSurface }: Props) {
  const [editing, setEditing] = useState(false);
  const [title, setTitle] = useState(task.title);
  const [surface, setSurface] = useState(task.target_surface_url);
  const [notes, setNotes] = useState(task.notes);
  const [artifact, setArtifact] = useState(task.artifact_url);
  const [profileId, setProfileId] = useState(task.profile_id?.toString() ?? '');
  const [reviewAction, setReviewAction] = useState('Publish or submit content');
  const [reviewPreview, setReviewPreview] = useState('');

  useEffect(() => {
    setEditing(false);
    setTitle(task.title);
    setSurface(task.target_surface_url);
    setNotes(task.notes);
    setArtifact(task.artifact_url);
    setProfileId(task.profile_id?.toString() ?? '');
  }, [task]);

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    await onSave({ title, target_surface_url: surface, notes, artifact_url: artifact, profile_id: profileId ? Number(profileId) : null });
    setEditing(false);
  }

  async function requestReview(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!reviewAction.trim()) return;
    await onRequestReview(reviewAction, reviewPreview);
    setReviewPreview('');
  }

  const linkedProfile = profiles.find((profile) => profile.id === task.profile_id);

  return (
    <section className="task-detail-panel">
      <div className="panel-heading"><div><h2>{editing ? 'Edit task details' : task.title}</h2><p>{editing ? 'Update context and links' : `Updated ${localDate(task.updated_at)}`}</p></div><button type="button" className="text-button" onClick={onClose}>Close ×</button></div>
      {editing ? <form className="task-form detail-form" onSubmit={save}>
        <label htmlFor="edit-task-title">Title</label><input id="edit-task-title" value={title} onChange={(event) => setTitle(event.target.value)} maxLength={200} required />
        <label htmlFor="edit-task-profile">Related profile</label><select id="edit-task-profile" value={profileId} onChange={(event) => setProfileId(event.target.value)}><option value="">No profile</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select>
        <label htmlFor="edit-task-surface">Web surface</label><input id="edit-task-surface" type="url" value={surface} onChange={(event) => setSurface(event.target.value)} maxLength={2048} />
        <label htmlFor="edit-task-notes">Progress notes</label><textarea id="edit-task-notes" value={notes} onChange={(event) => setNotes(event.target.value)} rows={4} maxLength={5000} />
        <label htmlFor="edit-task-artifact">Artifact link</label><input id="edit-task-artifact" type="url" value={artifact} onChange={(event) => setArtifact(event.target.value)} maxLength={2048} />
        <button className="primary-button" type="submit" disabled={saving}>{saving ? 'Saving…' : 'Save details'}</button><button className="secondary-button" type="button" onClick={() => setEditing(false)}>Cancel</button>
      </form> : <>
        <div className="task-detail-actions"><div className="task-launch-actions"><button className="secondary-button" type="button" onClick={() => setEditing(true)}>Edit details</button>{linkedProfile && <button className="secondary-button" type="button" onClick={() => onLaunchProfile(linkedProfile)}>Open profile</button>}{task.target_surface_url && <button className="secondary-button" type="button" onClick={() => onOpenSurface(task)}>{task.profile_id !== null ? 'Open surface in profile' : 'Open surface'}</button>}</div><span className={`status-pill ${task.status}`}>{statusLabels[task.status]} · {task.status_source.replace('_', ' ')}</span></div>
        {task.target_surface_url && <p className="detail-line"><strong>Surface</strong><span>{task.target_surface_url}</span></p>}
        {task.artifact_url && <p className="detail-line"><strong>Artifact</strong><a href={task.artifact_url} target="_blank" rel="noreferrer">{task.artifact_url}</a></p>}
        {task.notes && <p className="detail-notes">{task.notes}</p>}
        <form className="review-request-form" onSubmit={requestReview}><h3>Request a review</h3><label htmlFor="review-action">Action for approval</label><input id="review-action" value={reviewAction} onChange={(event) => setReviewAction(event.target.value)} maxLength={200} required /><label htmlFor="review-preview">Content preview</label><textarea id="review-preview" value={reviewPreview} onChange={(event) => setReviewPreview(event.target.value)} placeholder="Paste the draft or describe what will be submitted" rows={3} maxLength={5000} /><button className="secondary-button" type="submit" disabled={saving || ['done', 'cancelled', 'failed'].includes(task.status)}>{saving ? 'Saving…' : 'Send to review gate'}</button></form>
        <div className="activity-list"><h3>Activity history</h3>{activities.length === 0 ? <p className="muted">No history yet.</p> : activities.map((activity) => <article className="activity-item" key={activity.id}><span className="activity-dot" /><div><strong>{activity.activity_type.replaceAll('_', ' ')}</strong>{activity.from_status && activity.to_status && activity.from_status !== activity.to_status && <span>{statusLabels[activity.from_status]} → {statusLabels[activity.to_status]}</span>}{activity.details && <p>{activity.details}</p>}<small>{activity.source.replace('_', ' ')} · {localDate(activity.created_at)}</small></div></article>)}</div>
      </>}
    </section>
  );
}
