import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { api, errorMessage, jsonRequest } from '../../shared/api/client';
import type { ChromeInfo, ExistingChromeProfile, Profile, WorkspaceCounts } from '../../shared/types';

type Props = { active: boolean; onCountsChange: (counts: Partial<WorkspaceCounts>) => void };

export function ProfilesPage({ active, onCountsChange }: Props) {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [chrome, setChrome] = useState<ChromeInfo>({ path: null, source: null });
  const [existingChromeProfiles, setExistingChromeProfiles] = useState<ExistingChromeProfile[]>([]);
  const [selectedChromeDirectory, setSelectedChromeDirectory] = useState('');
  const [existingProfileName, setExistingProfileName] = useState('');
  const [existingProfilePurpose, setExistingProfilePurpose] = useState('');
  const [profileName, setProfileName] = useState('');
  const [profilePurpose, setProfilePurpose] = useState('');
  const [editingProfileId, setEditingProfileId] = useState<number | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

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
      onCountsChange({ profiles: items.length });
      if (!selectedChromeDirectory && discoveredProfiles.length > 0) {
        setSelectedChromeDirectory(discoveredProfiles[0].directory);
        setExistingProfileName(discoveredProfiles[0].name);
      } else if (selectedChromeDirectory && !discoveredProfiles.some((item) => item.directory === selectedChromeDirectory)) {
        setSelectedChromeDirectory('');
      }
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load browser profiles.'));
    }
  }, [onCountsChange, selectedChromeDirectory]);

  useEffect(() => { void loadProfiles(); }, [loadProfiles]);

  useEffect(() => {
    if (!active) return;
    let refreshInFlight = false;
    const refreshIfVisible = () => {
      if (document.visibilityState !== 'visible' || refreshInFlight) return;
      refreshInFlight = true;
      void loadProfiles().finally(() => { refreshInFlight = false; });
    };
    const timer = window.setInterval(refreshIfVisible, 3000);
    document.addEventListener('visibilitychange', refreshIfVisible);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', refreshIfVisible);
    };
  }, [active, loadProfiles]);

  async function saveProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!profileName.trim()) return;
    setSaving(true);
    setError('');
    try {
      const editing = editingProfileId !== null;
      await api<Profile>(editing ? `/api/profiles/${editingProfileId}` : '/api/profiles', jsonRequest(editing ? 'PUT' : 'POST', { name: profileName, purpose: profilePurpose }));
      setProfileName('');
      setProfilePurpose('');
      setEditingProfileId(null);
      await loadProfiles();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not save profile.'));
    } finally {
      setSaving(false);
    }
  }

  async function importExistingProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedChromeDirectory || !existingProfileName.trim()) return;
    setSaving(true);
    setError('');
    try {
      await api<Profile>('/api/profiles/import', jsonRequest('POST', {
        name: existingProfileName,
        purpose: existingProfilePurpose,
        chrome_profile_directory: selectedChromeDirectory,
      }));
      setExistingProfilePurpose('');
      await loadProfiles();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not add the Chrome profile.'));
    } finally {
      setSaving(false);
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
      await api<Profile>(`/api/profiles/${profile.id}/launch`, { method: 'POST' });
      await loadProfiles();
    } catch (cause) {
      setError(errorMessage(cause, 'Could not launch Chrome.'));
    }
  }

  const isAlreadyAdded = (candidate: ExistingChromeProfile) => profiles.some((profile) =>
    profile.storage_kind === 'existing'
      && profile.chrome_profile_directory === candidate.directory
      && profile.user_data_root_path === candidate.user_data_root_path,
  );

  return <>
    <section className="page-heading"><div><p className="eyebrow">LOCAL BROWSER WORKSPACES</p><h1>Browser profiles</h1><p className="subtitle">Use isolated workspaces or connect an existing Chrome profile with its login session.</p></div><button className="refresh-button" type="button" onClick={() => void loadProfiles()}>↻ <span>Refresh status</span></button></section>
    {error && <div className="error-banner global-error" role="alert">{error}</div>}
    <section className="profile-layout">
      <section className="panel profile-list-panel"><div className="panel-heading"><div><h2>Your profiles</h2><p>Managed workspaces and existing local Chrome sessions</p></div><span className="queue-total">{profiles.length} {profiles.length === 1 ? 'profile' : 'profiles'}</span></div>
        {profiles.length === 0 ? <div className="empty-state"><span className="empty-icon">◫</span><strong>No browser profiles yet</strong><p>Create a profile to give each account its own browser session.</p></div> : <div className="profile-list">{profiles.map((profile) => (
          <article className="profile-card" key={profile.id}><div className="profile-card-top"><span className="profile-icon">◫</span><span className={`profile-state ${profile.is_running ? 'running' : ''}`} title={profile.is_running ? 'A matching Chrome process was found.' : profile.process_status === 'not_tracked' ? 'Chrome does not expose enough command-line detail to verify whether this existing profile is open.' : 'No matching Hub-launched Chrome process is active.'}><i />{profile.process_status === 'active' ? 'Process active' : profile.process_status === 'not_tracked' ? 'Not tracked' : 'Closed'}</span></div><h3>{profile.name}</h3><p>{profile.storage_kind === 'existing' ? 'Existing Chrome profile · session kept in place' : 'Hub-managed isolated profile'}{profile.purpose ? ` · ${profile.purpose}` : ''}</p><div className="profile-path" title={profile.data_dir_path}>{profile.storage_kind === 'existing' && profile.user_data_root_path ? `${profile.user_data_root_path}\\${profile.chrome_profile_directory}` : profile.data_dir_path}</div>{profile.last_known_pid && <div className="profile-pid">Process ID · {profile.last_known_pid}</div>}<button className="secondary-button" type="button" onClick={() => editProfile(profile)}>Edit details</button><button className="primary-button profile-launch" type="button" onClick={() => void launchProfile(profile)}>{profile.is_running ? 'Open Chrome window' : profile.storage_kind === 'existing' ? 'Open existing profile' : 'Launch in Chrome'} <span>↗</span></button></article>
        ))}</div>}
      </section>
      <aside className="profile-side-column">
        <section className="panel profile-form-panel"><div className="panel-heading"><div><h2>{editingProfileId === null ? 'New profile' : 'Edit profile'}</h2><p>{editingProfileId === null ? 'Create an isolated Chrome workspace' : 'Change the name or purpose'}</p></div><span className="plus-mark">＋</span></div>
          <form className="task-form" onSubmit={saveProfile}><label htmlFor="profile-name">Profile name <span>*</span></label><input id="profile-name" value={profileName} onChange={(event) => setProfileName(event.target.value)} placeholder="e.g. Instagram Business" maxLength={100} required /><label htmlFor="profile-purpose">Purpose <small>Optional</small></label><textarea id="profile-purpose" value={profilePurpose} onChange={(event) => setProfilePurpose(event.target.value)} placeholder="What account or work is this profile for?" rows={3} maxLength={500} /><button className="primary-button" type="submit" disabled={saving || !profileName.trim()}>{saving ? 'Saving…' : editingProfileId === null ? 'Create profile' : 'Save profile'} <span>↗</span></button>{editingProfileId !== null && <button className="secondary-button cancel-edit" type="button" onClick={cancelProfileEdit}>Cancel</button>}<p className="form-hint">Chrome creates its session files the first time you launch it. Muse extension installation remains a manual step.</p></form>
        </section>
        <section className="panel profile-form-panel"><div className="panel-heading"><div><h2>Use existing Chrome profile</h2><p>Keep its current login session</p></div><span className="profile-icon">↗</span></div>
          <form className="task-form" onSubmit={importExistingProfile}><label htmlFor="existing-profile-source">Detected profile <span>*</span></label><select id="existing-profile-source" value={selectedChromeDirectory} onChange={(event) => { const candidate = existingChromeProfiles.find((item) => item.directory === event.target.value); setSelectedChromeDirectory(event.target.value); if (candidate) setExistingProfileName(candidate.name); }} required><option value="">{existingChromeProfiles.length ? 'Choose a Chrome profile' : 'No profiles discovered'}</option>{existingChromeProfiles.map((candidate) => <option key={`${candidate.user_data_root_path}:${candidate.directory}`} value={candidate.directory} disabled={isAlreadyAdded(candidate)}>{candidate.name} · {candidate.directory}{isAlreadyAdded(candidate) ? ' (already added)' : ''}</option>)}</select><label htmlFor="existing-profile-name">Muse Hub name <span>*</span></label><input id="existing-profile-name" value={existingProfileName} onChange={(event) => setExistingProfileName(event.target.value)} placeholder="e.g. Instagram Business" maxLength={100} required /><label htmlFor="existing-profile-purpose">Purpose <small>Optional</small></label><textarea id="existing-profile-purpose" value={existingProfilePurpose} onChange={(event) => setExistingProfilePurpose(event.target.value)} placeholder="What account or work is this profile for?" rows={2} maxLength={500} /><button className="primary-button" type="submit" disabled={saving || !selectedChromeDirectory || !existingProfileName.trim() || existingChromeProfiles.some((candidate) => candidate.directory === selectedChromeDirectory && isAlreadyAdded(candidate))}>{saving ? 'Adding…' : 'Use this profile'} <span>↗</span></button><p className="form-hint">Muse Hub stores the profile location. Chrome keeps and uses its existing session files.</p></form>
        </section>
        <section className="panel chrome-info-panel"><div className="panel-heading"><div><h2>Chrome executable</h2><p>{chrome.path ? `Found via ${chrome.source}` : 'Not found automatically'}</p></div><span className={`chrome-status ${chrome.path ? 'available' : ''}`}><i /></span></div><div className="chrome-path">{chrome.path || 'Set MUSE_HUB_CHROME_PATH before starting the backend.'}</div></section>
        <p className="profile-safety-note">Hub reads Chrome’s Local State profile names to list available profiles. It does not copy or delete profile data. Chrome may keep running after its windows close; for existing profiles, status may show Not tracked when process details are unavailable. No remote debugging port is opened.</p>
      </aside>
    </section>
  </>;
}
