'use client';

import { useEffect, useState } from 'react';
import { apiFetch } from '../lib/api';
import { PosterCard } from '../components/ui';

interface Drama {
    id: number;
    title: string;
    slug: string;
    description?: string;
    thumbnail_url?: string;
    is_premium?: boolean;
    unlock_cost_points?: number;
    content_type?: 'show' | 'series';
}

interface Genre {
    id: number;
    name: string;
    slug: string;
}

interface ContinueItem {
    drama_id: number;
    title: string;
    slug: string;
    thumbnail_url?: string;
    percent_played: number;
}

export default function BrowsePage() {
    const [dramas, setDramas] = useState<Drama[]>([]);
    const [genres, setGenres] = useState<Genre[]>([]);
    const [continueItems, setContinueItems] = useState<ContinueItem[]>([]);
    const [search, setSearch] = useState('');
    const [selectedGenre, setSelectedGenre] = useState('');
    const [typeFilter, setTypeFilter] = useState<'all' | 'show' | 'series'>('all');
    const [accessFilter, setAccessFilter] = useState<'all' | 'free' | 'premium'>('all');
    const [wishlistIds, setWishlistIds] = useState<number[]>([]);
    const [onlyWishlisted, setOnlyWishlisted] = useState(false);
    const [onlyContinue, setOnlyContinue] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [loaded, setLoaded] = useState(false);

    const loadDramas = (q: string, genre: string) => {
        const params = new URLSearchParams();
        if (q.trim()) params.set('q', q.trim());
        if (genre) params.set('genre', genre);
        const qs = params.toString() ? `?${params.toString()}` : '';
        apiFetch<{ dramas: Drama[] }>(`/dramas${qs}`)
            .then((d) => setDramas(d.dramas))
            .catch((e) => setError(e.message))
            .finally(() => setLoaded(true));
    };

    useEffect(() => {
        loadDramas('', '');
        apiFetch<{ genres: Genre[] }>('/genres')
            .then((g) => setGenres(g.genres))
            .catch(() => {});
        apiFetch<{ items: ContinueItem[] }>('/continue-watching')
            .then((c) => setContinueItems(c.items))
            .catch(() => {});
        apiFetch<{ drama_ids: number[] }>('/watchlist')
            .then((w) => setWishlistIds(w.drama_ids))
            .catch(() => {});
    }, []);

    const filteredDramas = dramas.filter((d) => {
        const isSeries = d.content_type === 'series';
        if (typeFilter === 'show' && isSeries) return false;
        if (typeFilter === 'series' && !isSeries) return false;
        if (accessFilter === 'free' && d.is_premium) return false;
        if (accessFilter === 'premium' && !d.is_premium) return false;
        if (onlyWishlisted && !wishlistIds.includes(d.id)) return false;
        return true;
    });

    const wishlistedDramas = dramas.filter((d) => wishlistIds.includes(d.id));

    return (
        <main
            id="content"
            className="page page-wide"
            style={{
                display: 'flex',
                gap: '2rem',
                alignItems: 'flex-start',
                margin: 0,
                maxWidth: '100%',
                paddingLeft: 0,
                paddingTop: 0,
            }}
        >
            <aside
                style={{
                    width: '220px',
                    flexShrink: 0,
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '0.5rem',
                    position: 'fixed',
                    left: 0,
                    top: '3.75rem',
                    height: 'calc(100vh - 3.75rem)',
                    overflowY: 'auto',
                    padding: '1.5rem 1rem',
                    background: 'rgba(18, 22, 74, 0.72)',
                    backdropFilter: 'blur(14px)',
                    borderRight: '1px solid var(--border)',
                    zIndex: 20,
                }}
            >
                <strong style={{ marginBottom: '0.25rem' }}>Browse</strong>
                {(['all', 'show', 'series'] as const).map((t) => (
                    <button
                        key={t}
                        onClick={() => setTypeFilter(t)}
                        style={{
                            textAlign: 'left',
                            padding: '0.5rem 0.75rem',
                            borderRadius: '8px',
                            border: '1px solid var(--border)',
                            cursor: 'pointer',
                            fontWeight: typeFilter === t ? 700 : 500,
                            background: typeFilter === t ? 'var(--orange)' : 'var(--bg-mid)',
                            color: typeFilter === t ? 'var(--bg-deep)' : 'var(--text)',
                        }}
                    >
                        {t === 'all' ? 'All' : t === 'show' ? 'Shows' : 'Series'}
                    </button>
                ))}
            </aside>
            <div style={{ flex: 1, minWidth: 0, marginLeft: '236px' }}>
                <section className="hero">
                    <a href="/" style={{ textDecoration: 'none' }}>
                        <h1 className="gradient-text">CinePlus</h1>
                    </a>
                    <p className="lede">Watch short dramas and earn loyalty points.</p>
                    {loaded && !error && (
                        <p className="count">
                            <span className="accent">{dramas.length}</span> {dramas.length === 1 ? 'title' : 'titles'}
                        </p>
                    )}
                </section>
                <section
                    className="section-gap"
                    style={{ display: 'flex', gap: '0.75rem', flexWrap: 'wrap', alignItems: 'center' }}
                >
                    <input
                        type="search"
                        placeholder="Search shows or series..."
                        value={search}
                        onChange={(e) => {
                            setSearch(e.target.value);
                            loadDramas(e.target.value, selectedGenre);
                        }}
                        style={{
                            flex: 1,
                            minWidth: '220px',
                            padding: '0.55rem 0.9rem',
                            borderRadius: '9999px',
                            background: 'var(--bg-mid)',
                            color: 'var(--text)',
                            border: '1px solid var(--border)',
                        }}
                    />
                    {genres.map((g) => (
                        <button
                            key={g.id}
                            onClick={() => {
                                setSelectedGenre(g.slug);
                                loadDramas(search, g.slug);
                            }}
                            style={{
                                padding: '0.45rem 0.9rem',
                                borderRadius: '9999px',
                                border: '1px solid var(--border)',
                                cursor: 'pointer',
                                background: selectedGenre === g.slug ? 'var(--orange)' : 'var(--surface)',
                                color: selectedGenre === g.slug ? 'var(--bg-deep)' : 'var(--text)',
                                fontWeight: 600,
                            }}
                        >
                            {g.name}
                        </button>
                    ))}
                </section>

                <section
                    className="section-gap"
                    style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', alignItems: 'center' }}
                >
                    <select
                        aria-label="Filter by access"
                        value={accessFilter}
                        onChange={(e) => setAccessFilter(e.target.value as 'all' | 'free' | 'premium')}
                        style={{
                            padding: '0.45rem 0.8rem',
                            borderRadius: '9999px',
                            background: 'var(--bg-mid)',
                            color: 'var(--text)',
                            border: '1px solid var(--border)',
                        }}
                    >
                        <option value="all">Free &amp; Premium</option>
                        <option value="free">Free Only</option>
                        <option value="premium">Premium Only</option>
                    </select>
                    <button
                        onClick={() => {
                            setOnlyWishlisted((v) => !v);
                            setOnlyContinue(false);
                        }}
                        style={{
                            padding: '0.45rem 0.9rem',
                            borderRadius: '9999px',
                            border: '1px solid var(--border)',
                            cursor: 'pointer',
                            background: onlyWishlisted ? 'var(--blue)' : 'var(--surface)',
                            color: 'var(--text)',
                            fontWeight: 600,
                        }}
                    >
                        {onlyWishlisted ? '✓ Watchlist' : 'Watchlist'}
                    </button>
                    <button
                        onClick={() => {
                            setOnlyContinue((v) => !v);
                            setOnlyWishlisted(false);
                        }}
                        style={{
                            padding: '0.45rem 0.9rem',
                            borderRadius: '9999px',
                            border: '1px solid var(--border)',
                            cursor: 'pointer',
                            background: onlyContinue ? 'var(--blue)' : 'var(--surface)',
                            color: 'var(--text)',
                            fontWeight: 600,
                        }}
                    >
                        {onlyContinue ? '✓ Continue Watching' : 'Continue Watching'}
                    </button>
                </section>

                {onlyContinue && (
                    <section className="section-gap">
                        <h2>Continue Watching ({continueItems.length})</h2>
                        {continueItems.length === 0 ? (
                            <p className="muted">No shows in progress.</p>
                        ) : (
                            <div className="poster-grid">
                                {continueItems.map((c) => (
                                    <PosterCard
                                        key={c.drama_id}
                                        href={`/dramas/${c.slug}`}
                                        title={c.title}
                                        description={`${Math.round(c.percent_played)}% watched`}
                                        imageUrl={c.thumbnail_url}
                                    />
                                ))}
                            </div>
                        )}
                    </section>
                )}

                {error && (
                    <p className="notice notice-error" role="alert">
                        <strong>Error.</strong> {error}
                    </p>
                )}
                {!loaded && <p className="muted">Loading shows…</p>}
                {loaded && !error && filteredDramas.length === 0 && (
                    <p className="muted">No matching shows or series.</p>
                )}
                {filteredDramas.some((d) => d.content_type !== 'series') && (
                    <section className="section-gap">
                        <h2>Shows</h2>
                        <div className="poster-grid">
                            {filteredDramas
                                .filter((d) => d.content_type !== 'series')
                                .map((d) => (
                                    <PosterCard
                                        key={d.id}
                                        href={`/dramas/${d.slug}`}
                                        title={d.title}
                                        description={`${d.is_premium ? `PREMIUM (${d.unlock_cost_points ?? 60} pts)` : 'FREE'} · ${d.description ?? 'Single show'}`}
                                        imageUrl={d.thumbnail_url}
                                    />
                                ))}
                        </div>
                    </section>
                )}
                {filteredDramas.some((d) => d.content_type === 'series') && (
                    <section className="section-gap">
                        <h2>Series</h2>
                        <div className="poster-grid">
                            {filteredDramas
                                .filter((d) => d.content_type === 'series')
                                .map((d) => (
                                    <PosterCard
                                        key={d.id}
                                        href={`/dramas/${d.slug}`}
                                        title={d.title}
                                        description={`${d.is_premium ? `PREMIUM (${d.unlock_cost_points ?? 60} pts)` : 'FREE'} · ${d.description ?? 'CinePlus series'}`}
                                        imageUrl={d.thumbnail_url}
                                    />
                                ))}
                        </div>
                    </section>
                )}
            </div>
        </main>
    );
}
