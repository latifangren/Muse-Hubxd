import { useState, type FormEvent } from 'react';
import type { Profile } from '../../shared/types';

type Props = {
  profiles: Profile[];
  saving: boolean;
  onCreate: (input: { title: string; profile_id: number | null; target_surface_url: string; notes: string }) => Promise<void>;
};

export function TaskCreateForm({ profiles, saving, onCreate }: Props) {
  const [title, setTitle] = useState('');
  const [surface, setSurface] = useState('');
  const [notes, setNotes] = useState('');
  const [profileId, setProfileId] = useState('');

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    try {
      await onCreate({ title, profile_id: profileId ? Number(profileId) : null, target_surface_url: surface, notes });
      setTitle('');
      setSurface('');
      setNotes('');
      setProfileId('');
    } catch {
      // The owning page keeps the form values and displays the request error.
    }
  }

  return (
    <section className="panel create-panel">
      <div className="panel-heading"><div><h2>Plan a task</h2><p>Capture the next thing to work on</p></div><span className="plus-mark">＋</span></div>
      <form onSubmit={submit} className="task-form">
        <label htmlFor="task-title">Task title <span>*</span></label><input id="task-title" value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Draft this week's campaign" maxLength={200} required />
        <label htmlFor="task-profile">Related profile <small>Optional</small></label><select id="task-profile" value={profileId} onChange={(event) => setProfileId(event.target.value)}><option value="">No profile</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select>
        <label htmlFor="task-surface">Web surface <small>Optional</small></label><input id="task-surface" type="url" value={surface} onChange={(event) => setSurface(event.target.value)} placeholder="https://…" maxLength={2048} />
        <label htmlFor="task-notes">Context <small>Optional</small></label><textarea id="task-notes" value={notes} onChange={(event) => setNotes(event.target.value)} placeholder="Add a brief, links, or anything Muse should know…" rows={4} maxLength={5000} />
        <button className="primary-button" type="submit" disabled={saving || !title.trim()}>{saving ? 'Saving…' : 'Add to queue'} <span>↗</span></button>
        <p className="form-hint">Tasks are notes for your attended workflow. Muse Hub does not run them automatically.</p>
      </form>
    </section>
  );
}
