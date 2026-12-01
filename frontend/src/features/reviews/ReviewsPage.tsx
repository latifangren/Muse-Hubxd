import { useCallback, useEffect, useState } from 'react';
import { api, errorMessage, jsonRequest } from '../../shared/api/client';
import { localDate } from '../../shared/format';
import type { Review, Task, WorkspaceCounts } from '../../shared/types';

type Props = { onCountsChange: (counts: Partial<WorkspaceCounts>) => void };

export function ReviewsPage({ onCountsChange }: Props) {
  const [reviews, setReviews] = useState<Review[]>([]);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [reviewNotes, setReviewNotes] = useState<Record<number, string>>({});
  const [error, setError] = useState('');

  const loadReviews = useCallback(async () => {
    try {
      const items = await api<Review[]>('/api/reviews');
      setReviews(items);
      onCountsChange({ pendingReviews: items.filter((review) => review.status === 'pending').length });
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load reviews.'));
    }
  }, [onCountsChange]);

  const loadTasks = useCallback(async () => {
    try {
      const items = await api<Task[]>('/api/tasks');
      setTasks(items);
      onCountsChange({ tasks: items.length });
    } catch (cause) {
      setError(errorMessage(cause, 'Could not load tasks.'));
    }
  }, [onCountsChange]);

  useEffect(() => { void loadReviews(); void loadTasks(); }, [loadReviews, loadTasks]);

  async function decideReview(review: Review, status: 'approved' | 'rejected') {
    setError('');
    try {
      await api<Review>(`/api/reviews/${review.id}`, jsonRequest('PATCH', { status, reviewer_notes: reviewNotes[review.id] ?? '' }));
      await Promise.all([loadReviews(), loadTasks()]);
    } catch (cause) {
      setError(errorMessage(cause, 'Could not save review decision.'));
    }
  }

  const pendingCount = reviews.filter((review) => review.status === 'pending').length;

  return <>
    <section className="page-heading"><div><p className="eyebrow">MANUAL APPROVAL</p><h1>Review gate</h1><p className="subtitle">Inspect a preview, then record an approval or rejection.</p></div><button className="refresh-button" type="button" onClick={() => { void loadReviews(); void loadTasks(); }}>↻ <span>Refresh</span></button></section>
    {error && <div className="error-banner global-error" role="alert">{error}</div>}
    <section className="review-page-summary"><strong>{pendingCount} pending</strong><span>Approvals are recorded locally with your decision and notes.</span></section>
    {reviews.length === 0 ? <section className="panel empty-state"><span className="empty-icon">◷</span><strong>No review requests</strong><p>Open a task and send an action for approval.</p></section> : <section className="review-list">{reviews.map((review) => {
      const task = tasks.find((item) => item.id === review.task_id);
      return <article className="panel review-card" key={review.id}>
        <div className="review-card-heading"><div><p className="eyebrow">{task?.title ?? `Task ${review.task_id}`}</p><h2>{review.action_type}</h2></div><span className={`review-state ${review.status}`}>{review.status}</span></div>
        <p className="review-preview">{review.payload_preview || 'No content preview provided.'}</p>
        <small className="review-date">Requested {localDate(review.created_at)}{review.reviewed_at ? ` · Decided ${localDate(review.reviewed_at)}` : ''}</small>
        {review.status === 'pending' ? <><label htmlFor={`review-notes-${review.id}`}>Decision notes <small>Optional</small></label><textarea id={`review-notes-${review.id}`} value={reviewNotes[review.id] ?? ''} onChange={(event) => setReviewNotes({ ...reviewNotes, [review.id]: event.target.value })} rows={2} maxLength={2000} placeholder="Add a note for the audit history" /><div className="review-actions"><button className="primary-button" type="button" onClick={() => void decideReview(review, 'approved')}>Approve</button><button className="reject-button" type="button" onClick={() => void decideReview(review, 'rejected')}>Reject</button></div></> : <p className="review-notes-saved">Decision notes: {review.reviewer_notes || 'None'}</p>}
      </article>;
    })}</section>}
  </>;
}
