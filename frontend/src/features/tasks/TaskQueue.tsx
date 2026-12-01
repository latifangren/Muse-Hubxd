import { useMemo, useState } from 'react';
import { statusLabels, statusOptions } from './taskLabels';
import type { Profile, Task, TaskStatus, StatusSource } from '../../shared/types';
import { localDateOnly } from '../../shared/format';

type Props = {
  tasks: Task[];
  profiles: Profile[];
  loading: boolean;
  selectedTaskId: number | null;
  onSelectTask: (task: Task) => void;
  onChangeStatus: (task: Task, status: TaskStatus, source: StatusSource) => void;
  onOpenSurface: (task: Task) => void;
};

export function TaskQueue({ tasks, profiles, loading, selectedTaskId, onSelectTask, onChangeStatus, onOpenSurface }: Props) {
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState('all');
  const [profileFilter, setProfileFilter] = useState('all');
  const [statusSource, setStatusSource] = useState<StatusSource>('manual');

  const filteredTasks = useMemo(() => tasks.filter((task) => {
    const matchesStatus = statusFilter === 'all' || task.status === statusFilter;
    const matchesProfile = profileFilter === 'all' || task.profile_id?.toString() === profileFilter;
    const term = search.trim().toLowerCase();
    const matchesSearch = !term || `${task.title} ${task.notes} ${task.target_surface_url}`.toLowerCase().includes(term);
    return matchesStatus && matchesProfile && matchesSearch;
  }), [tasks, statusFilter, profileFilter, search]);

  function setTaskStatus(task: Task, status: TaskStatus) {
    onChangeStatus(task, status, statusSource);
  }

  return (
    <section className="panel task-panel">
      <div className="panel-heading"><div><h2>Queue</h2><p>Filter, update, and open task history</p></div><span className="queue-total">{filteredTasks.length} / {tasks.length}</span></div>
      <div className="queue-filters"><input aria-label="Search tasks" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search title or notes" /><select aria-label="Filter by status" value={statusFilter} onChange={(event) => setStatusFilter(event.target.value)}><option value="all">All statuses</option>{statusOptions.map((status) => <option key={status} value={status}>{statusLabels[status]}</option>)}</select><select aria-label="Filter by profile" value={profileFilter} onChange={(event) => setProfileFilter(event.target.value)}><option value="all">All profiles</option>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select></div>
      <div className="status-source-row"><span>Record status as</span><select aria-label="Status source" value={statusSource} onChange={(event) => setStatusSource(event.target.value as StatusSource)}><option value="manual">Owner update</option><option value="agent_reported">Agent report</option><option value="observed">Observed</option></select></div>
      {loading ? <div className="empty-state"><span className="loader" />Loading your workspace…</div> : filteredTasks.length === 0 ? <div className="empty-state"><span className="empty-icon">✳</span><strong>{tasks.length ? 'No tasks match these filters' : 'Your queue is clear'}</strong><p>{tasks.length ? 'Adjust the search or filters to see more.' : 'Add a task to start planning your next session.'}</p></div> : (
        <div className="table-wrap"><table><thead><tr><th>Task</th><th>Profile / surface</th><th>Status</th><th>Updated</th><th>Details</th></tr></thead><tbody>{filteredTasks.map((task) => (
          <tr key={task.id} className={selectedTaskId === task.id ? 'selected-task-row' : ''}>
            <td><button className="task-open-button" type="button" onClick={() => onSelectTask(task)}>{task.title}</button>{task.notes && <span className="task-notes">{task.notes}</span>}</td>
            <td><span className="profile-chip">{profiles.find((profile) => profile.id === task.profile_id)?.name ?? 'No profile'}</span>{task.target_surface_url && <button className="surface-url surface-url-button" type="button" onClick={() => onOpenSurface(task)} title="Open this surface using the linked profile">{task.target_surface_url}</button>}</td>
            <td><select className={`status-select ${task.status}`} aria-label={`Status for ${task.title}`} value={task.status} onChange={(event) => setTaskStatus(task, event.target.value as TaskStatus)}>{statusOptions.map((status) => <option key={status} value={status} disabled={status === 'awaiting_review'}>{statusLabels[status]}</option>)}</select><small className="status-source-label">{task.status_source.replace('_', ' ')}</small></td>
            <td className="date-cell">{localDateOnly(task.updated_at)}</td>
            <td><button className="text-button" type="button" onClick={() => onSelectTask(task)}>Open ↗</button></td>
          </tr>
        ))}</tbody></table></div>
      )}
    </section>
  );
}

