import { useCallback, useEffect, useState } from 'react';
import { ProfilesPage } from './features/profiles/ProfilesPage';
import { ReviewsPage } from './features/reviews/ReviewsPage';
import { TasksPage } from './features/tasks/TasksPage';
import { api } from './shared/api/client';
import type { Profile, Review, Task, View, WorkspaceCounts } from './shared/types';

type PageCounts = Pick<WorkspaceCounts, 'tasks' | 'profiles' | 'pendingReviews'>;

const pageTitles: Record<View, string> = {
  tasks: 'Task planner',
  profiles: 'Browser profiles',
  reviews: 'Review gate',
};

export default function App() {
  const [view, setView] = useState<View>('tasks');
  const [counts, setCounts] = useState<PageCounts>({ tasks: 0, profiles: 0, pendingReviews: 0 });

  const updateCounts = useCallback((update: Partial<PageCounts>) => {
    setCounts((current) => ({ ...current, ...update }));
  }, []);

  useEffect(() => {
    void Promise.all([
      api<Task[]>('/api/tasks').then((items) => updateCounts({ tasks: items.length })),
      api<Profile[]>('/api/profiles').then((items) => updateCounts({ profiles: items.length })),
      api<Review[]>('/api/reviews').then((items) => updateCounts({ pendingReviews: items.filter((item) => item.status === 'pending').length })),
    ]).catch(() => undefined);
  }, [updateCounts]);

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#home" aria-label="Muse Hub home"><span className="brand-mark">m</span><span>Muse <strong>Hub</strong></span></a>
        <div className="workspace-label">WORKSPACE</div>
        <nav className="nav-list" aria-label="Main navigation">
          <button className={`nav-item ${view === 'tasks' ? 'selected' : ''}`} onClick={() => setView('tasks')}><span className="nav-icon">▤</span>Task planner<span className="nav-count">{counts.tasks}</span></button>
          <button className={`nav-item ${view === 'profiles' ? 'selected' : ''}`} onClick={() => setView('profiles')}><span className="nav-icon">◫</span>Browser profiles<span className="nav-count">{counts.profiles}</span></button>
          <button className={`nav-item ${view === 'reviews' ? 'selected' : ''}`} onClick={() => setView('reviews')}><span className="nav-icon">◷</span>Review gate<span className="nav-count">{counts.pendingReviews}</span></button>
        </nav>
        <div className="sidebar-bottom"><span className="local-indicator"><i />Local workspace</span><span className="sidebar-version">Workspace · Phase 4</span></div>
      </aside>

      <main className="main-content" id="home">
        <header className="topbar"><div className="breadcrumbs">Workspace <span>/</span> {pageTitles[view]}</div><div className="connection"><i />Local only</div></header>
        <div hidden={view !== 'tasks'}><TasksPage onCountsChange={updateCounts} /></div>
        <div hidden={view !== 'profiles'}><ProfilesPage active={view === 'profiles'} onCountsChange={updateCounts} /></div>
        <div hidden={view !== 'reviews'}><ReviewsPage onCountsChange={updateCounts} /></div>
        <footer className="page-footer"><span>Built for focused work.</span><span>Local data · Manual task updates</span></footer>
      </main>
    </div>
  );
}
