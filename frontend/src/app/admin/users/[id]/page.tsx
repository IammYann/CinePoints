'use client';

import { useEffect, useState } from 'react';
import { useParams } from 'next/navigation';
import { apiFetch } from '../../../../lib/api';
import { Button } from '../../../../components/ui';

interface AdminUser {
    id: number;
    name: string;
    email: string;
    role: string;
    status: string;
    available_balance: number;
    pending_balance: number;
}

interface LedgerRow {
    id: number;
    entry_type: string;
    amount: number;
    balance_after: number;
    reason: string;
}

export default function AdminUserDetailPage() {
    const params = useParams<{ id: string }>();
    const userId = Number(params?.id ?? 0);
    const [user, setUser] = useState<AdminUser | null>(null);
    const [history, setHistory] = useState<LedgerRow[]>([]);
    const [historyPage, setHistoryPage] = useState(1);
    const [message, setMessage] = useState<string | null>(null);

    const load = async () => {
        const [uRes, hRes] = await Promise.all([
            apiFetch<{ users: AdminUser[] }>('/admin/users'),
            apiFetch<{ history: LedgerRow[] }>(`/admin/users/${userId}/history`),
        ]);
        setUser(uRes.users.find((u) => u.id === userId) ?? null);
        setHistory([...hRes.history].reverse());
    };

    useEffect(() => {
        if (!userId) return;
        load().catch((e) => setMessage(e.message));
    }, [userId]);

    const promote = async () => {
        try {
            await apiFetch(`/admin/users/${userId}/promote`, { method: 'POST' });
            setMessage('Promoted to admin.');
            await load();
        } catch (e: unknown) {
            setMessage(e instanceof Error ? e.message : 'Failed to promote');
        }
    };

    const demote = async () => {
        try {
            await apiFetch(`/admin/users/${userId}/demote`, { method: 'POST' });
            setMessage('Demoted from admin.');
            await load();
        } catch (e: unknown) {
            setMessage(e instanceof Error ? e.message : 'Failed to demote');
        }
    };

    return (
        <main id="content" className="page page-wide">
            <p>
                <a href="/admin">← Back to Admin</a>
            </p>
            {message && <p className="notice notice-success">{message}</p>}
            {!user ? (
                <p className="muted">Loading account...</p>
            ) : (
                <>
                    <section className="card section-gap" style={{ padding: '1.25rem' }}>
                        <h1>{user.name}</h1>
                        <p>
                            <strong>Email:</strong> {user.email}
                        </p>
                        <p>
                            <strong>Role:</strong> {user.role} · <strong>Status:</strong> {user.status}
                        </p>
                        <p>
                            <strong>Balance:</strong> <span className="accent">{user.available_balance}</span> pts
                            (Pending: {user.pending_balance} pts)
                        </p>
                        <div style={{ marginTop: '0.75rem' }}>
                            {user.role !== 'admin' ? (
                                <Button variant="secondary" onClick={promote}>
                                    Promote to Admin
                                </Button>
                            ) : (
                                <Button variant="danger" onClick={demote}>
                                    Demote
                                </Button>
                            )}
                        </div>
                    </section>

                    <section className="card" style={{ padding: '1.25rem' }}>
                        <h2>Point History (Newest First)</h2>
                        {history.length === 0 ? (
                            <p className="muted">No transactions yet.</p>
                        ) : (
                            <>
                                <ul className="history-list">
                                    {history.slice((historyPage - 1) * 10, historyPage * 10).map((h) => (
                                        <li key={h.id}>
                                            [{h.entry_type}]{' '}
                                            {h.amount > 0 ? <span className="accent">+{h.amount}</span> : h.amount} pts
                                            — {h.reason} (After: {h.balance_after})
                                        </li>
                                    ))}
                                </ul>
                                {history.length > 10 && (
                                    <div
                                        style={{
                                            display: 'flex',
                                            gap: '0.5rem',
                                            alignItems: 'center',
                                            marginTop: '0.75rem',
                                        }}
                                    >
                                        <Button
                                            variant="secondary"
                                            disabled={historyPage === 1}
                                            onClick={() => setHistoryPage((p) => p - 1)}
                                        >
                                            Prev
                                        </Button>
                                        <span className="muted">
                                            Page {historyPage} of {Math.ceil(history.length / 10)}
                                        </span>
                                        <Button
                                            variant="secondary"
                                            disabled={historyPage * 10 >= history.length}
                                            onClick={() => setHistoryPage((p) => p + 1)}
                                        >
                                            Next
                                        </Button>
                                    </div>
                                )}
                            </>
                        )}
                    </section>
                </>
            )}
        </main>
    );
}
