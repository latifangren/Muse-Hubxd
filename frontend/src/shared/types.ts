export type TaskStatus = 'planned' | 'in_progress' | 'awaiting_review' | 'done' | 'failed' | 'cancelled';
export type StatusSource = 'manual' | 'agent_reported' | 'observed';
export type ReviewStatus = 'pending' | 'approved' | 'rejected';
export type ProcessStatus = 'active' | 'closed' | 'not_tracked';
export type StorageKind = 'managed' | 'existing';
export type View = 'tasks' | 'profiles' | 'reviews';

export type Task = {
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

export type Profile = {
  id: number;
  name: string;
  data_dir_path: string;
  purpose: string;
  required_extensions: string;
  last_known_pid: number | null;
  is_running: boolean;
  process_status: ProcessStatus;
  storage_kind: StorageKind;
  chrome_profile_directory: string;
  user_data_root_path: string | null;
  created_at: string;
  updated_at: string;
};

export type Review = {
  id: number;
  task_id: number;
  action_type: string;
  payload_preview: string;
  status: ReviewStatus;
  reviewer_notes: string;
  reviewed_at: string | null;
  created_at: string;
};

export type Activity = {
  id: number;
  task_id: number;
  activity_type: string;
  from_status: TaskStatus | null;
  to_status: TaskStatus | null;
  source: StatusSource;
  details: string;
  created_at: string;
};

export type ChromeInfo = { path: string | null; source: string | null };
export type ExistingChromeProfile = { directory: string; name: string; user_data_root_path: string };
export type WorkspaceCounts = { tasks: number; profiles: number; pendingReviews: number };
