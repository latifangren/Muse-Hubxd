import type { TaskStatus } from '../../shared/types';

export const statusLabels: Record<TaskStatus, string> = {
  planned: 'Planned',
  in_progress: 'In progress',
  awaiting_review: 'Awaiting review',
  done: 'Done',
  failed: 'Failed',
  cancelled: 'Cancelled',
};

export const statusOptions: TaskStatus[] = [
  'planned', 'in_progress', 'awaiting_review', 'done', 'failed', 'cancelled',
];
