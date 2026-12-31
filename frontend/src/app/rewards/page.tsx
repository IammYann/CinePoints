'use client';

import { useEffect, useState } from 'react';
import { apiFetch } from '../../lib/api';

const SAMPLE_AD_URL = 'https://www.w3schools.com/html/mov_bbb.mp4';

interface WalletSummary {
    wallet_id: number;
    available_balance: number;
    pending_balance: number;
    expiring_soon: number;
    is_frozen: boolean;
    current_streak?: number;
    earned_today?: number;
    daily_cap?: number;
    earned_week?: number;
    weekly_cap?: number;
}

interface LedgerItem {
    id: number;
    entry_type: string;
    amount: number;
    balance_after: number;
    reason: string;
    created_at: string;
}

interface ReferralSummary {
    referral_code: string;
    referral_link: string;
    monthly_count: number;
    monthly_limit: number;
}

export default function RewardsPage() {
    const [wallet, setWallet] = useState<WalletSummary | null>(null);
    const [history, setHistory] = useState<LedgerItem[]>([]);
    const [historyPage, setHistoryPage] = useState(1);
    const [referral, setReferral] = useState<ReferralSummary | null>(null);
    const [message, setMessage] = useState<string | null>(null);
    const [adOptIn, setAdOptIn] = useState(false);

    const [activeAd, setActiveAd] = useState<{ external_ad_id: string; reward_points: number } | null>(null);
    const [adProgress, setAdProgress] = useState(0);
    const [adCompleting, setAdCompleting] = useState(false);

    const load = async () => {
        const [w, h, r] = await Promise.all([
            apiFetch<WalletSummary>('/wallet'),
            apiFetch<{ history: LedgerItem[] }>('/wallet/history'),
            apiFetch<ReferralSummary>('/referrals'),
        ]);
        setWallet(w);
        setHistory(h.history);
        setReferral(r);
    };

    useEffect(() => {
        load().catch((e) => setMessage(e.message));
        const timer = setInterval(() => {
            load().catch(() => {});
        }, 5000);
        return () => clearInterval(timer);
    }, []);

    const claimCheckIn = async () => {
        try {
            const res = await apiFetch<{ streak_day: number; points_earned: number }>('/rewards/check-in', {
                method: 'POST',
            });
            setMessage(`Checked in (Day ${res.streak_day}): +${res.points_earned} points`);
            await load();
        } catch (e: unknown) {
            setMessage(e instanceof Error ? e.message : 'Check-in failed');
        }
    };

    const watchAd = async () => {
        if (!adOptIn) return;
        try {
            const start = await apiFetch<{ external_ad_id: string; reward_points: number }>('/rewards/ads/start', {
                method: 'POST',
            });
            setAdProgress(0);
            setActiveAd(start);
            setMessage(null);
        } catch (e: unknown) {
            setMessage(e instanceof Error ? e.message : 'Ad start failed');
        }
    };

    const handleAdEnded = async () => {
        if (!activeAd || adCompleting) return;
        setAdCompleting(true);
        try {
            const res = await apiFetch<{ status: string; points_earned?: number }>('/internal/ads/callback', {
                method: 'POST',
                body: JSON.stringify({
                    external_ad_id: activeAd.external_ad_id,
                    signature: (activeAd as { signature?: string }).signature ?? '',
                }),
            });
            setActiveAd(null);
            if (res.status === 'credited') {
                setMessage(`Ad completed! You earned +${res.points_earned ?? 10} points.`);
                await load();
            } else {
                setMessage(`Ad status: ${res.status}`);
            }
        } catch (e: unknown) {
            setActiveAd(null);
            setMessage(e instanceof Error ? e.message : 'Failed to credit ad reward');
        } finally {
            setAdCompleting(false);
        }
    };

    const closeAdEarly = () => {
        setActiveAd(null);
        setAdProgress(0);
        setMessage('Ad closed before completion. No points were awarded.');
    };

    return (
        <main style={{ padding: '2rem', fontFamily: 'system-ui, sans-serif', maxWidth: '800px', margin: '0 auto' }}>
            <h1>Rewards &amp; Points</h1>
            {message && <p role="status">{message}</p>}
            {wallet && (
                <section
                    style={{ border: '1px solid #444', padding: '1rem', borderRadius: '8px', marginBottom: '1.5rem' }}
                >
                    <p>
                        <strong>Available:</strong> {wallet.available_balance} pts
                    </p>
                    <p>
                        <strong>Pending:</strong> {wallet.pending_balance} pts
                    </p>
                    {wallet.expiring_soon > 0 && (
                        <p style={{ color: '#b45309' }}>
                            Warning: {wallet.expiring_soon} points expiring within 14 days!
                        </p>
                    )}
                    <div style={{ marginTop: '1rem' }}>
                        <div style={{ fontSize: '0.9rem', marginBottom: '0.35rem' }}>
                            Daily Cap:{' '}
                            <strong>
                                {wallet.earned_today ?? 0} / {wallet.daily_cap ?? 100} pts
                            </strong>
                        </div>
                        <div
                            style={{
                                height: '8px',
                                borderRadius: '9999px',
                                background: 'var(--bg-mid)',
                                overflow: 'hidden',
                            }}
                        >
                            <div
                                style={{
                                    height: '100%',
                                    width: `${Math.min(100, ((wallet.earned_today ?? 0) / (wallet.daily_cap ?? 100)) * 100)}%`,
                                    background: 'var(--brand-gradient)',
                                }}
                            />
                        </div>
                    </div>
                </section>
            )}
            <section style={{ marginBottom: '1rem' }}>
                <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
                    {[5, 7, 9, 12, 14, 17, 20].map((pts, idx) => {
                        const day = idx + 1;
                        const claimed = (wallet?.current_streak ?? 0) >= day;
                        return (
                            <div
                                key={day}
                                style={{
                                    padding: '0.4rem 0.75rem',
                                    borderRadius: '9999px',
                                    border: '1px solid var(--border)',
                                    fontSize: '0.85rem',
                                    fontWeight: claimed ? 700 : 500,
                                    background: claimed ? 'var(--brand-gradient)' : 'var(--bg-mid)',
                                    color: 'var(--text)',
                                }}
                            >
                                Day {day}: +{pts}
                            </div>
                        );
                    })}
                </div>
            </section>
            <section
                style={{ display: 'flex', gap: '1rem', marginBottom: '1.5rem', alignItems: 'center', flexWrap: 'wrap' }}
            >
                <button
                    onClick={claimCheckIn}
                    style={{
                        background: '#FF9A1F',
                        color: '#070B2A',
                        border: 'none',
                        borderRadius: '9999px',
                        padding: '0.65rem 1.4rem',
                        fontWeight: 700,
                        cursor: 'pointer',
                        boxShadow: '0 0 20px rgba(255,154,31,0.35)',
                    }}
                >
                    Daily Check-in (5-20 pts)
                </button>
                <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', cursor: 'pointer' }}>
                    <input type="checkbox" checked={adOptIn} onChange={(e) => setAdOptIn(e.target.checked)} />
                    Opt-in to watch an ad (+10 pts, max 5/day)
                </label>
                <button
                    onClick={watchAd}
                    disabled={!adOptIn}
                    style={{
                        background: 'transparent',
                        color: '#FFFFFF',
                        border: '1px solid rgba(120,140,255,0.4)',
                        borderRadius: '9999px',
                        padding: '0.65rem 1.4rem',
                        fontWeight: 600,
                        cursor: adOptIn ? 'pointer' : 'not-allowed',
                        opacity: adOptIn ? 1 : 0.5,
                    }}
                >
                    Watch Ad (+10 pts)
                </button>
            </section>

            {activeAd && (
                <div
                    role="dialog"
                    aria-modal="true"
                    aria-label="Sponsored Advertisement"
                    style={{
                        position: 'fixed',
                        inset: 0,
                        backgroundColor: 'rgba(0, 0, 0, 0.8)',
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        zIndex: 1000,
                    }}
                >
                    <div
                        style={{
                            background: '#111',
                            color: '#fff',
                            padding: '1.5rem',
                            borderRadius: '8px',
                            maxWidth: '640px',
                            width: '90%',
                        }}
                    >
                        <div
                            style={{
                                display: 'flex',
                                justifyContent: 'space-between',
                                alignItems: 'center',
                                marginBottom: '0.75rem',
                            }}
                        >
                            <strong>Watch full ad to earn +{activeAd.reward_points} pts</strong>
                            <button onClick={closeAdEarly} disabled={adCompleting}>
                                Close
                            </button>
                        </div>
                        <video
                            src={SAMPLE_AD_URL}
                            controls
                            autoPlay
                            style={{ width: '100%', borderRadius: '4px' }}
                            onTimeUpdate={(e) => {
                                const v = e.currentTarget;
                                if (v.duration > 0) {
                                    setAdProgress(Math.round((v.currentTime / v.duration) * 100));
                                }
                            }}
                            onEnded={handleAdEnded}
                        />
                        <p style={{ marginTop: '0.5rem', fontSize: '0.9rem' }}>Progress: {adProgress}%</p>
                    </div>
                </div>
            )}

            {referral && (
                <section className="card" style={{ padding: '1rem', marginBottom: '1.5rem' }}>
                    <h2 style={{ marginTop: 0 }}>Refer a Friend (+70 pts)</h2>
                    <p>
                        Successful referrals this month:{' '}
                        <strong>
                            {referral.monthly_count} / {referral.monthly_limit}
                        </strong>
                    </p>
                    <div style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', flexWrap: 'wrap' }}>
                        <input
                            type="text"
                            readOnly
                            value={referral.referral_link}
                            style={{
                                flex: 1,
                                minWidth: '240px',
                                padding: '0.5rem',
                                borderRadius: '8px',
                                background: 'var(--bg-mid)',
                                color: 'var(--text)',
                                border: '1px solid var(--border)',
                            }}
                        />
                        <button
                            onClick={() => {
                                navigator.clipboard?.writeText(referral.referral_link);
                                setMessage('Referral link copied!');
                            }}
                            style={{
                                background: 'var(--orange)',
                                color: 'var(--bg-deep)',
                                border: 'none',
                                borderRadius: '9999px',
                                padding: '0.55rem 1.2rem',
                                fontWeight: 700,
                                cursor: 'pointer',
                            }}
                        >
                            Copy Link
                        </button>
                    </div>
                </section>
            )}

            <h2>History</h2>
            <ul>
                {history.slice((historyPage - 1) * 5, historyPage * 5).map((item) => (
                    <li key={item.id}>
                        [{item.entry_type}] {item.amount > 0 ? `+${item.amount}` : item.amount} pts — {item.reason}{' '}
                        (Balance: {item.balance_after})
                    </li>
                ))}
            </ul>
            {history.length > 5 && (
                <div style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', marginTop: '0.75rem' }}>
                    <button
                        onClick={() => setHistoryPage((p) => Math.max(1, p - 1))}
                        disabled={historyPage === 1}
                        style={{
                            padding: '0.4rem 0.9rem',
                            borderRadius: '9999px',
                            border: '1px solid var(--border)',
                            background: 'var(--surface)',
                            color: 'var(--text)',
                            cursor: 'pointer',
                        }}
                    >
                        Prev
                    </button>
                    <span className="muted">
                        Page {historyPage} of {Math.ceil(history.length / 5)}
                    </span>
                    <button
                        onClick={() => setHistoryPage((p) => p + 1)}
                        disabled={historyPage * 5 >= history.length}
                        style={{
                            padding: '0.4rem 0.9rem',
                            borderRadius: '9999px',
                            border: '1px solid var(--border)',
                            background: 'var(--surface)',
                            color: 'var(--text)',
                            cursor: 'pointer',
                        }}
                    >
                        Next
                    </button>
                </div>
            )}
        </main>
    );
}
