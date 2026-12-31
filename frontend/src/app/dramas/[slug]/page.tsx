'use client';

import { useEffect, useRef, useState } from 'react';
import { useParams } from 'next/navigation';
import { apiFetch } from '../../../lib/api';

interface SeasonItem {
    id: number;
    season_number: number;
    title: string | null;
}

interface EpisodeItem {
    id: number;
    season_id: number;
    episode_number: number;
    title: string;
    hls_manifest_key: string;
}

interface DramaDetail {
    drama: {
        id: number;
        title: string;
        slug: string;
        description: string | null;
        thumbnail_url: string | null;
        is_premium: boolean;
        unlock_cost_points: number;
    };
    seasons?: SeasonItem[];
    episodes?: EpisodeItem[];
    movie_url: string | null;
    is_unlocked: boolean;
}

export default function DramaPage() {
    const params = useParams<{ slug: string }>();
    const [data, setData] = useState<DramaDetail | null>(null);
    const [selectedSeasonId, setSelectedSeasonId] = useState<number | null>(null);
    const [selectedEpIdx, setSelectedEpIdx] = useState(0);
    const [inWatchlist, setInWatchlist] = useState(false);
    const [autoplayCount, setAutoplayCount] = useState(0);
    const [rewardMessage, setRewardMessage] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);
    const lastTimeRef = useRef(0);
    const playedSecondsRef = useRef(0);

    useEffect(() => {
        lastTimeRef.current = 0;
        playedSecondsRef.current = 0;
        setRewardMessage(null);
    }, [selectedSeasonId, selectedEpIdx]);

    useEffect(() => {
        if (!params?.slug) return;
        apiFetch<DramaDetail>(`/dramas/${params.slug}`)
            .then((res) => {
                setData(res);
                setSelectedSeasonId(res.seasons?.[0]?.id ?? null);
                setSelectedEpIdx(0);
                apiFetch<{ drama_ids: number[] }>('/watchlist')
                    .then((w) => setInWatchlist(w.drama_ids.includes(res.drama.id)))
                    .catch(() => {});
            })
            .catch((e) => setError(e.message));
    }, [params?.slug]);

    useEffect(() => {
        const ep = data?.episodes[selectedEpIdx] ?? data?.episodes[0];
        const url = ep?.hls_manifest_key || data?.movie_url;
        if (!ep || !url) return;
        apiFetch(`/episodes/${ep.id}/playback`).catch(() => {});
        const match = url.match(/(?:youtube\.com\/watch\?v=|youtu\.be\/)([A-Za-z0-9_-]{11})/);
        if (!match) return;
        let elapsed = 0;
        const timer = setInterval(() => {
            elapsed += 15;
            apiFetch<{ points_earned: number }>(`/episodes/${ep.id}/progress`, {
                method: 'POST',
                body: JSON.stringify({ position_seconds: elapsed, played_seconds: elapsed }),
            })
                .then((res) => {
                    if (res.points_earned > 0) {
                        setRewardMessage(`Episode completed! You earned +${res.points_earned} points.`);
                    }
                })
                .catch(() => {});
        }, 15000);
        return () => clearInterval(timer);
    }, [data, selectedEpIdx]);

    if (error) {
        return (
            <main style={{ padding: '2rem' }}>
                <p style={{ color: 'red' }}>{error}</p>
            </main>
        );
    }

    if (!data) {
        return (
            <main style={{ padding: '2rem' }}>
                <p>Loading...</p>
            </main>
        );
    }

    const { drama, seasons = [], episodes = [], movie_url, is_unlocked } = data;
    const seasonEpisodes = selectedSeasonId ? episodes.filter((e) => e.season_id === selectedSeasonId) : episodes;
    const activeEpisode = seasonEpisodes[selectedEpIdx] ?? null;
    const currentUrl = activeEpisode ? activeEpisode.hls_manifest_key : movie_url;

    const toggleWatchlist = async () => {
        try {
            if (inWatchlist) {
                await apiFetch(`/watchlist/${drama.id}`, { method: 'DELETE' });
                setInWatchlist(false);
            } else {
                await apiFetch('/watchlist', {
                    method: 'POST',
                    body: JSON.stringify({ drama_id: drama.id }),
                });
                setInWatchlist(true);
            }
        } catch {
            // ignore if guest
        }
    };

    const unlockShow = async () => {
        const firstEp = episodes[0];
        if (!firstEp) return;
        setError(null);
        try {
            await apiFetch('/rewards/redeem', {
                method: 'POST',
                headers: {
                    'Idempotency-Key': `unlock-${drama.id}-${firstEp.id}-${Date.now()}`,
                },
                body: JSON.stringify({ episode_id: firstEp.id }),
            });
            const updated = await apiFetch<DramaDetail>(`/dramas/${params.slug}`);
            setData(updated);
            setRewardMessage(`Unlocked! Spent ${drama.unlock_cost_points} points.`);
        } catch (e: unknown) {
            setError(e instanceof Error ? e.message : 'Failed to unlock');
        }
    };

    const getYouTubeEmbed = (url: string): string | null => {
        const match = url.match(/(?:youtube\.com\/watch\?v=|youtu\.be\/)([A-Za-z0-9_-]{11})/);
        return match ? `https://www.youtube.com/embed/${match[1]}` : null;
    };

    const ytEmbed = currentUrl ? getYouTubeEmbed(currentUrl) : null;

    const reportProgress = async (positionSeconds: number, playedSeconds: number) => {
        if (!activeEpisode) return;
        try {
            const res = await apiFetch<{ points_earned: number }>(`/episodes/${activeEpisode.id}/progress`, {
                method: 'POST',
                body: JSON.stringify({
                    position_seconds: Math.round(positionSeconds),
                    played_seconds: Math.round(playedSeconds),
                }),
            });
            if (res.points_earned > 0) {
                setRewardMessage(`Episode completed! You earned +${res.points_earned} points.`);
            }
        } catch {
            // ignore if guest/unauthenticated
        }
    };

    return (
        <main style={{ padding: '2rem', maxWidth: '900px', margin: '0 auto' }}>
            <h1>
                {drama.title}{' '}
                <span style={{ fontSize: '0.9rem', color: drama.is_premium ? 'var(--gold)' : 'var(--cyan)' }}>
                    [{drama.is_premium ? `PREMIUM · ${drama.unlock_cost_points} pts` : 'FREE'}]
                </span>
            </h1>
            <button
                onClick={toggleWatchlist}
                style={{
                    marginBottom: '0.75rem',
                    padding: '0.4rem 0.9rem',
                    borderRadius: '9999px',
                    border: '1px solid var(--border)',
                    background: inWatchlist ? 'var(--blue)' : 'var(--surface)',
                    color: 'var(--text)',
                    cursor: 'pointer',
                    fontWeight: 600,
                }}
            >
                {inWatchlist ? '✓ In Watchlist' : '+ Watchlist'}
            </button>
            {drama.description && <p>{drama.description}</p>}
            {rewardMessage && (
                <p role="status" style={{ color: 'var(--orange)', fontWeight: 700 }}>
                    {rewardMessage}
                </p>
            )}
            {drama.is_premium && !is_unlocked ? (
                <div className="card" style={{ padding: '1.5rem', marginTop: '1rem' }}>
                    <p>
                        This {episodes.length > 1 ? 'series' : 'show'} is Premium. Spend{' '}
                        <strong>{drama.unlock_cost_points} points</strong> to unlock and watch.
                    </p>
                    <button
                        onClick={unlockShow}
                        style={{
                            marginTop: '0.75rem',
                            background: 'var(--orange)',
                            color: 'var(--bg-deep)',
                            border: 'none',
                            borderRadius: '9999px',
                            padding: '0.65rem 1.4rem',
                            fontWeight: 700,
                            cursor: 'pointer',
                        }}
                    >
                        Unlock for {drama.unlock_cost_points} Points
                    </button>
                </div>
            ) : (
                <>
                    {seasons.length > 1 && (
                        <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', margin: '1rem 0 0.5rem' }}>
                            {seasons.map((s) => (
                                <button
                                    key={s.id}
                                    onClick={() => {
                                        setSelectedSeasonId(s.id);
                                        setSelectedEpIdx(0);
                                        setError(null);
                                    }}
                                    style={{
                                        padding: '0.45rem 0.9rem',
                                        borderRadius: '9999px',
                                        border: '1px solid var(--border)',
                                        cursor: 'pointer',
                                        fontWeight: s.id === selectedSeasonId ? 700 : 500,
                                        background: s.id === selectedSeasonId ? 'var(--blue)' : 'var(--surface)',
                                        color: 'var(--text)',
                                    }}
                                >
                                    {s.title ?? `Season ${s.season_number}`}
                                </button>
                            ))}
                        </div>
                    )}

                    {seasonEpisodes.length > 0 && (
                        <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', margin: '0.5rem 0 1rem' }}>
                            {seasonEpisodes.map((ep, idx) => (
                                <button
                                    key={ep.id}
                                    onClick={() => {
                                        setError(null);
                                        setSelectedEpIdx(idx);
                                    }}
                                    style={{
                                        padding: '0.45rem 0.9rem',
                                        borderRadius: '9999px',
                                        border: '1px solid var(--border)',
                                        cursor: 'pointer',
                                        fontWeight: idx === selectedEpIdx ? 700 : 500,
                                        background: idx === selectedEpIdx ? 'var(--orange)' : 'var(--surface)',
                                        color: idx === selectedEpIdx ? 'var(--bg-deep)' : 'var(--text)',
                                    }}
                                >
                                    Ep {ep.episode_number}: {ep.title}
                                </button>
                            ))}
                        </div>
                    )}

                    {ytEmbed ? (
                        <iframe
                            key={ytEmbed}
                            src={ytEmbed}
                            title={activeEpisode?.title ?? drama.title}
                            allowFullScreen
                            style={{
                                width: '100%',
                                aspectRatio: '16 / 9',
                                border: 'none',
                                borderRadius: '8px',
                                marginTop: '1rem',
                            }}
                        />
                    ) : currentUrl ? (
                        <video
                            key={currentUrl}
                            src={currentUrl}
                            controls
                            playsInline
                            style={{
                                width: '100%',
                                aspectRatio: '16 / 9',
                                backgroundColor: '#000',
                                borderRadius: '8px',
                                marginTop: '1rem',
                                display: 'block',
                            }}
                            onPlay={() => {
                                setRewardMessage(null);
                            }}
                            onTimeUpdate={(e) => {
                                const now = e.currentTarget.currentTime;
                                const delta = now - lastTimeRef.current;
                                if (delta > 0 && delta <= 2) {
                                    playedSecondsRef.current += delta;
                                }
                                lastTimeRef.current = now;
                            }}
                            onEnded={(e) => {
                                const dur = e.currentTarget.duration || playedSecondsRef.current;
                                reportProgress(dur, playedSecondsRef.current);
                                if (selectedEpIdx + 1 < seasonEpisodes.length && autoplayCount < 10) {
                                    setAutoplayCount((c) => c + 1);
                                    setSelectedEpIdx((i) => i + 1);
                                }
                            }}
                            onError={() => setError(`Could not play video from URL: ${currentUrl}`)}
                        />
                    ) : (
                        drama.thumbnail_url && (
                            <img
                                src={drama.thumbnail_url}
                                alt={drama.title}
                                style={{
                                    width: '100%',
                                    maxHeight: '420px',
                                    objectFit: 'cover',
                                    borderRadius: '8px',
                                    marginTop: '1rem',
                                }}
                            />
                        )
                    )}
                </>
            )}
        </main>
    );
}
