'use client';

import { Suspense, useEffect, useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { apiFetch } from '../../../lib/api';
import { TextInput } from '../../../components/ui';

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

function ExistingContentInner() {
    const searchParams = useSearchParams();
    const typeParam = searchParams.get('type') === 'series' ? 'series' : 'show';
    const [dramas, setDramas] = useState<AdminDrama[]>([]);
    const [search, setSearch] = useState('');
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        apiFetch<{ dramas: AdminDrama[] }>('/admin/dramas')
            .then((res) => setDramas(res.dramas))
            .catch((e) => setError(e.message));
    }, []);

    const items = dramas
        .filter((d) => (typeParam === 'series' ? d.content_type === 'series' : d.content_type !== 'series'))
        .filter(
            (d) =>
                d.title.toLowerCase().includes(search.toLowerCase()) ||
                d.slug.toLowerCase().includes(search.toLowerCase()),
        );

    return (
        <main id="content" className="page page-wide">
            <div style={{ marginBottom: '1rem' }}>
                <a
                    href={`/admin?tab=${typeParam === 'series' ? 'series' : 'shows'}`}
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
            <h1>Existing {typeParam === 'series' ? 'Series' : 'Shows'}</h1>
            {error && <p className="notice notice-error">{error}</p>}
            <div style={{ maxWidth: '420px', marginBottom: '1.5rem' }}>
                <TextInput
                    type="search"
                    placeholder={`Search ${typeParam === 'series' ? 'series' : 'shows'}...`}
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                />
            </div>
            {items.length === 0 ? (
                <p className="muted">No matching {typeParam === 'series' ? 'series' : 'shows'} found.</p>
            ) : (
                <div
                    style={{
                        display: 'grid',
                        gridTemplateColumns: 'repeat(auto-fill, minmax(180px, 1fr))',
                        gap: '0.75rem',
                    }}
                >
                    {items.map((d) => (
                        <a
                            key={d.id}
                            href={`/admin/dramas/${d.id}`}
                            className="card"
                            style={{
                                padding: '0.75rem',
                                textDecoration: 'none',
                                color: 'inherit',
                                display: 'flex',
                                flexDirection: 'column',
                                gap: '0.4rem',
                            }}
                        >
                            {d.thumbnail_url && (
                                <img
                                    src={d.thumbnail_url}
                                    alt={d.title}
                                    style={{
                                        width: '100%',
                                        aspectRatio: '2 / 3',
                                        objectFit: 'cover',
                                        borderRadius: '6px',
                                    }}
                                />
                            )}
                            <strong>{d.title}</strong>
                            <span className="muted" style={{ fontSize: '0.8rem' }}>
                                {d.is_premium ? `PREMIUM (${d.unlock_cost_points ?? 60} pts)` : 'FREE'}
                            </span>
                        </a>
                    ))}
                </div>
            )}
        </main>
    );
}

export default function ExistingContentPage() {
    return (
        <Suspense
            fallback={
                <main className="page page-wide">
                    <p className="muted">Loading...</p>
                </main>
            }
        >
            <ExistingContentInner />
        </Suspense>
    );
}
