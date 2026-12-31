'use client';

import { useEffect, useState, type FormEvent } from 'react';
import { useParams } from 'next/navigation';
import { apiFetch } from '../../../../lib/api';
import { Button, TextArea, TextInput } from '../../../../components/ui';

interface AdminDrama {
    id: number;
    title: string;
    slug: string;
    description: string | null;
    thumbnail_url: string | null;
    is_premium?: boolean;
    unlock_cost_points?: number;
    content_type?: 'show' | 'series';
}

export default function AdminEditDramaPage() {
    const params = useParams<{ id: string }>();
    const dramaId = Number(params?.id ?? 0);
    const [drama, setDrama] = useState<AdminDrama | null>(null);
    const [seasons, setSeasons] = useState<{ id: number; season_number: number; title: string | null }[]>([]);
    const [episodes, setEpisodes] = useState<
        { id: number; season_id: number; episode_number: number; title: string; hls_manifest_key: string }[]
    >([]);
    const [selectedSeasonId, setSelectedSeasonId] = useState<number | null>(null);
    const [newEpTitle, setNewEpTitle] = useState('');
    const [newEpUrl, setNewEpUrl] = useState('');
    const [editingEp, setEditingEp] = useState<{ id: number; title: string; video_url: string } | null>(null);
    const [message, setMessage] = useState<string | null>(null);

    const loadSeasons = async (slug: string) => {
        const detail = await apiFetch<{
            seasons: { id: number; season_number: number; title: string | null }[];
            episodes?: {
                id: number;
                season_id: number;
                episode_number: number;
                title: string;
                hls_manifest_key: string;
            }[];
        }>(`/dramas/${slug}`);
        setSeasons(detail.seasons);
        setEpisodes(detail.episodes ?? []);
        if (detail.seasons.length > 0 && !detail.seasons.some((s) => s.id === selectedSeasonId)) {
            setSelectedSeasonId(detail.seasons[0].id);
        } else if (detail.seasons.length === 0) {
            setSelectedSeasonId(null);
        }
    };

    useEffect(() => {
        if (!dramaId) return;
        apiFetch<{ dramas: AdminDrama[] }>('/admin/dramas')
            .then((res) => {
                const found = res.dramas.find((d) => d.id === dramaId) ?? null;
                setDrama(found);
                if (found) loadSeasons(found.slug).catch(() => {});
            })
            .catch((e) => setMessage(e.message));
    }, [dramaId]);

    const saveDrama = async (e: FormEvent) => {
        e.preventDefault();
        if (!drama) return;
        try {
            await apiFetch(`/admin/dramas/${drama.id}`, {
                method: 'PATCH',
                body: JSON.stringify({
                    title: drama.title,
                    description: drama.description || null,
                    thumbnail_url: drama.thumbnail_url || null,
                    movie_url:
                        drama.content_type !== 'series'
                            ? ((drama as { movie_url?: string | null }).movie_url ??
                              episodes[0]?.hls_manifest_key ??
                              null)
                            : null,
                    is_premium: drama.is_premium ?? false,
                    unlock_cost_points: drama.unlock_cost_points ?? 60,
                }),
            });
            setMessage('Saved!');
        } catch (err: unknown) {
            setMessage(err instanceof Error ? err.message : 'Failed to save');
        }
    };

    const addSeason = async () => {
        if (!drama) return;
        const res = await apiFetch<{ id: number; title: string }>(`/admin/dramas/${drama.id}/seasons`, {
            method: 'POST',
            body: JSON.stringify({ title: null }),
        });
        setSelectedSeasonId(res.id);
        setMessage(`Added ${res.title}`);
        await loadSeasons(drama.slug);
    };

    const deleteSeason = async () => {
        if (!selectedSeasonId || !drama) return;
        try {
            await apiFetch(`/admin/seasons/${selectedSeasonId}`, { method: 'DELETE' });
            setSelectedSeasonId(null);
            setMessage('Season deleted.');
            await loadSeasons(drama.slug);
        } catch (err: unknown) {
            setMessage(err instanceof Error ? err.message : 'Failed to delete season');
        }
    };

    const addEpisode = async () => {
        if (!selectedSeasonId || !newEpUrl.trim() || !drama) return;
        const res = await apiFetch<{ episode_number: number; title: string }>(
            `/admin/seasons/${selectedSeasonId}/episodes`,
            {
                method: 'POST',
                body: JSON.stringify({ title: newEpTitle || null, video_url: newEpUrl }),
            },
        );
        setNewEpTitle('');
        setNewEpUrl('');
        setMessage(`Added Ep ${res.episode_number}: ${res.title}`);
        await loadSeasons(drama.slug);
    };

    const saveEditEpisode = async () => {
        if (!editingEp || !drama) return;
        await apiFetch(`/admin/episodes/${editingEp.id}`, {
            method: 'PATCH',
            body: JSON.stringify({ title: editingEp.title, video_url: editingEp.video_url }),
        });
        setEditingEp(null);
        setMessage('Episode updated!');
        await loadSeasons(drama.slug);
    };

    const deleteEpisode = async (epId: number) => {
        if (!drama) return;
        const res = await apiFetch<{ season_removed: boolean }>(`/admin/episodes/${epId}`, { method: 'DELETE' });
        setMessage(res.season_removed ? 'Episode deleted and empty season removed.' : 'Episode deleted.');
        await loadSeasons(drama.slug);
    };

    const backHref = drama?.content_type === 'series' ? '/admin?tab=series' : '/admin?tab=shows';

    return (
        <main id="content" className="page" style={{ maxWidth: '720px', margin: '0 auto' }}>
            <div style={{ marginBottom: '1rem' }}>
                <a
                    href={backHref}
                    style={{
                        display: 'inline-block',
                        padding: '0.5rem 1rem',
                        borderRadius: '9999px',
                        border: '1px solid var(--border)',
                        background: 'var(--surface)',
                        color: 'var(--text)',
                        textDecoration: 'none',
                        fontWeight: 600,
                    }}
                >
                    ← Back to Admin
                </a>
            </div>
            {message && <p className="notice notice-success">{message}</p>}
            {!drama ? (
                <p className="muted">Loading...</p>
            ) : (
                <form onSubmit={saveDrama} className="form-stack card" style={{ padding: '1.75rem', width: '100%' }}>
                    <h1>
                        Edit {drama.content_type === 'series' ? 'Series' : 'Show'}: {drama.title}
                    </h1>
                    <label className="field-label">
                        Title
                        <TextInput
                            type="text"
                            value={drama.title}
                            onChange={(e) => setDrama({ ...drama, title: e.target.value })}
                            required
                        />
                    </label>
                    {drama.content_type !== 'series' && (
                        <label className="field-label">
                            Video URL
                            <TextInput
                                type="text"
                                value={
                                    (drama as { movie_url?: string | null }).movie_url ??
                                    episodes[0]?.hls_manifest_key ??
                                    ''
                                }
                                onChange={(e) => setDrama({ ...drama, movie_url: e.target.value } as typeof drama)}
                                placeholder="https://..."
                            />
                        </label>
                    )}
                    <label className="field-label">
                        Description
                        <TextArea
                            value={drama.description ?? ''}
                            onChange={(e) => setDrama({ ...drama, description: e.target.value })}
                            rows={3}
                        />
                    </label>
                    <label className="field-label">
                        Poster URL
                        <TextInput
                            type="url"
                            value={drama.thumbnail_url ?? ''}
                            onChange={(e) => setDrama({ ...drama, thumbnail_url: e.target.value })}
                        />
                    </label>
                    {drama.thumbnail_url && (
                        <img
                            src={drama.thumbnail_url}
                            alt={drama.title}
                            style={{
                                width: '160px',
                                aspectRatio: '2 / 3',
                                objectFit: 'cover',
                                borderRadius: '8px',
                                border: '1px solid var(--border)',
                            }}
                        />
                    )}
                    <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', cursor: 'pointer' }}>
                        <input
                            type="checkbox"
                            checked={drama.is_premium ?? false}
                            onChange={(e) => setDrama({ ...drama, is_premium: e.target.checked })}
                        />
                        Premium (requires points to unlock)
                    </label>
                    {drama.is_premium && (
                        <label className="field-label">
                            Unlock Cost (Points)
                            <TextInput
                                type="number"
                                min={1}
                                value={drama.unlock_cost_points ?? 60}
                                onChange={(e) => setDrama({ ...drama, unlock_cost_points: Number(e.target.value) })}
                            />
                        </label>
                    )}
                    <Button type="submit" variant="primary">
                        Save Changes
                    </Button>

                    {drama.content_type === 'series' && (
                        <>
                            <hr style={{ borderColor: 'var(--border)', width: '100%' }} />
                            <div
                                style={{
                                    display: 'flex',
                                    justifyContent: 'space-between',
                                    alignItems: 'center',
                                    gap: '0.5rem',
                                }}
                            >
                                <strong>Seasons ({seasons.length})</strong>
                                <div style={{ display: 'flex', gap: '0.5rem' }}>
                                    <Button type="button" variant="secondary" onClick={addSeason}>
                                        + Add Season
                                    </Button>
                                    {selectedSeasonId && (
                                        <Button type="button" variant="secondary" onClick={deleteSeason}>
                                            Delete Season
                                        </Button>
                                    )}
                                </div>
                            </div>
                            {seasons.length > 0 && (
                                <div style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
                                    <select
                                        value={selectedSeasonId ?? ''}
                                        onChange={(e) => setSelectedSeasonId(Number(e.target.value))}
                                        style={{
                                            padding: '0.5rem',
                                            borderRadius: '8px',
                                            background: 'var(--bg-mid)',
                                            color: 'var(--text)',
                                            border: '1px solid var(--border)',
                                        }}
                                    >
                                        {seasons.map((s) => (
                                            <option key={s.id} value={s.id}>
                                                Season {s.season_number}
                                                {s.title ? `: ${s.title}` : ''}
                                            </option>
                                        ))}
                                    </select>
                                    <TextInput
                                        type="text"
                                        placeholder="Episode Title (optional)"
                                        value={newEpTitle}
                                        onChange={(e) => setNewEpTitle(e.target.value)}
                                    />
                                    <TextInput
                                        type="url"
                                        placeholder="Episode Video URL (https://...)"
                                        value={newEpUrl}
                                        onChange={(e) => setNewEpUrl(e.target.value)}
                                    />
                                    <Button type="button" variant="primary" onClick={addEpisode}>
                                        + Add Episode
                                    </Button>

                                    {selectedSeasonId && (
                                        <ul className="history-list" style={{ marginTop: '0.5rem' }}>
                                            {episodes
                                                .filter((ep) => ep.season_id === selectedSeasonId)
                                                .map((ep) => (
                                                    <li key={ep.id}>
                                                        Ep {ep.episode_number}: <strong>{ep.title}</strong>{' '}
                                                        <Button
                                                            type="button"
                                                            variant="secondary"
                                                            onClick={() =>
                                                                setEditingEp({
                                                                    id: ep.id,
                                                                    title: ep.title,
                                                                    video_url: ep.hls_manifest_key,
                                                                })
                                                            }
                                                        >
                                                            Edit
                                                        </Button>{' '}
                                                        <Button
                                                            type="button"
                                                            variant="secondary"
                                                            onClick={() => deleteEpisode(ep.id)}
                                                        >
                                                            Delete
                                                        </Button>
                                                    </li>
                                                ))}
                                        </ul>
                                    )}
                                    {editingEp && (
                                        <div
                                            className="card"
                                            style={{
                                                padding: '0.75rem',
                                                display: 'flex',
                                                flexDirection: 'column',
                                                gap: '0.5rem',
                                            }}
                                        >
                                            <strong>Edit Episode</strong>
                                            <TextInput
                                                type="text"
                                                value={editingEp.title}
                                                onChange={(e) => setEditingEp({ ...editingEp, title: e.target.value })}
                                            />
                                            <TextInput
                                                type="url"
                                                value={editingEp.video_url}
                                                onChange={(e) =>
                                                    setEditingEp({ ...editingEp, video_url: e.target.value })
                                                }
                                            />
                                            <div style={{ display: 'flex', gap: '0.5rem' }}>
                                                <Button type="button" variant="primary" onClick={saveEditEpisode}>
                                                    Save Episode
                                                </Button>
                                                <Button
                                                    type="button"
                                                    variant="secondary"
                                                    onClick={() => setEditingEp(null)}
                                                >
                                                    Cancel
                                                </Button>
                                            </div>
                                        </div>
                                    )}
                                </div>
                            )}
                        </>
                    )}
                </form>
            )}
        </main>
    );
}
