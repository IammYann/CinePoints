'use client';

import { useEffect, useState, type FormEvent } from 'react';
import { useRouter } from 'next/navigation';
import { apiFetch } from '../../lib/api';
import { Button, TextArea, TextInput } from '../../components/ui';

interface AdminUser {
    id: number;
    name: string;
    email: string;
    role: string;
    status: string;
    available_balance: number;
    pending_balance: number;
}

interface RewardRule {
    id: number;
    code: string;
    name: string;
    config_json: string;
    is_active: boolean;
}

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

type Section = 'reports' | 'accounts' | 'rules' | 'shows' | 'series';

export default function AdminPage() {
    const router = useRouter();
    const [section, setSection] = useState<Section>('reports');
    const [users, setUsers] = useState<AdminUser[]>([]);
    const [userPage, setUserPage] = useState(1);
    const [rules, setRules] = useState<RewardRule[]>([]);
    const [ruleEdits, setRuleEdits] = useState<Record<string, string>>({});
    const [dramas, setDramas] = useState<AdminDrama[]>([]);

    const [title, setTitle] = useState('');
    const [slug, setSlug] = useState('');
    const [bio, setBio] = useState('');
    const [poster, setPoster] = useState('');
    const [movieUrl, setMovieUrl] = useState('');
    const [isPremium, setIsPremium] = useState(false);
    const [unlockCost, setUnlockCost] = useState(60);
    const [seriesEpisodes, setSeriesEpisodes] = useState<{ title: string; video_url: string }[]>([
        { title: '', video_url: '' },
    ]);

    const [adminTab, setAdminTab] = useState<'liability' | 'ab' | 'fraud'>('liability');
    const [dailyReport, setDailyReport] = useState<{
        earned: number;
        spent: number;
        expired: number;
        outstanding_liability_points: number;
        outstanding_liability_usd: number;
        flagged_accounts: number;
    } | null>(null);
    const [weeklyReport, setWeeklyReport] = useState<{ ab_groups: { points: number; control: number } } | null>(null);
    const [fraudQueue, setFraudQueue] = useState<
        {
            id: number;
            user_id: number;
            signal_type: string;
            rule_code: string | null;
            status: string;
            held_points: number;
        }[]
    >([]);
    const [message, setMessage] = useState<string | null>(null);
    const [popupMessage, setPopupMessage] = useState<string | null>(null);

    const load = async () => {
        const [u, r, d, repDaily, repWeekly, fq] = await Promise.all([
            apiFetch<{ users: AdminUser[] }>('/admin/users'),
            apiFetch<{ rules: RewardRule[] }>('/admin/rules'),
            apiFetch<{ dramas: AdminDrama[] }>('/admin/dramas'),
            apiFetch<{
                earned: number;
                spent: number;
                expired: number;
                outstanding_liability_points: number;
                outstanding_liability_usd: number;
                flagged_accounts: number;
            }>('/admin/reports/daily'),
            apiFetch<{ ab_groups: { points: number; control: number } }>('/admin/reports/weekly'),
            apiFetch<{
                queue: {
                    id: number;
                    user_id: number;
                    signal_type: string;
                    rule_code: string | null;
                    status: string;
                    held_points: number;
                }[];
            }>('/admin/fraud/queue'),
        ]);
        setUsers(u.users);
        setRules(r.rules);
        setDramas(d.dramas);
        setDailyReport(repDaily);
        setWeeklyReport(repWeekly);
        setFraudQueue(fq.queue);
        const edits: Record<string, string> = {};
        for (const rule of r.rules) {
            edits[rule.code] = rule.config_json;
        }
        setRuleEdits(edits);
    };

    useEffect(() => {
        const params = new URLSearchParams(window.location.search);
        const tab = params.get('tab') as Section | null;
        if (tab && ['reports', 'accounts', 'rules', 'shows', 'series'].includes(tab)) {
            setSection(tab);
        }
        load().catch((e) => setMessage(e.message));
    }, []);

    const selectSection = (next: Section) => {
        setSection(next);
        window.history.replaceState(null, '', `/admin?tab=${next}`);
    };

    const saveRule = async (rule: RewardRule) => {
        try {
            const parsed = JSON.parse(ruleEdits[rule.code] ?? rule.config_json);
            await apiFetch(`/admin/rules/${rule.code}`, {
                method: 'PATCH',
                body: JSON.stringify({ config_json: parsed, is_active: rule.is_active }),
            });
            setMessage(`Updated rule ${rule.code}`);
            setPopupMessage(`Rule "${rule.name}" (${rule.code}) has been updated!`);
            await load();
        } catch (err: unknown) {
            setMessage(err instanceof Error ? err.message : 'Failed to save rule');
        }
    };

    const addContent = async (e: FormEvent, type: 'show' | 'series') => {
        e.preventDefault();
        try {
            await apiFetch('/admin/dramas', {
                method: 'POST',
                body: JSON.stringify({
                    title,
                    slug,
                    description: bio || null,
                    thumbnail_url: poster || null,
                    movie_url: type === 'show' ? movieUrl || null : null,
                    is_premium: isPremium,
                    unlock_cost_points: unlockCost,
                    episodes: type === 'series' ? seriesEpisodes.filter((ep) => ep.video_url.trim() !== '') : null,
                }),
            });
            setTitle('');
            setSlug('');
            setBio('');
            setPoster('');
            setMovieUrl('');
            setSeriesEpisodes([{ title: '', video_url: '' }]);
            setMessage(type === 'series' ? 'Series added!' : 'Show added!');
            await load();
        } catch (err: unknown) {
            setMessage(err instanceof Error ? err.message : 'Failed to add');
        }
    };

    const navItems: { key: Section; label: string }[] = [
        { key: 'reports', label: 'Reports & Fraud' },
        { key: 'accounts', label: 'Accounts' },
        { key: 'rules', label: 'Reward Rules' },
        { key: 'shows', label: 'Add & Manage Shows' },
        { key: 'series', label: 'Add & Manage Series' },
    ];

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
                    width: '230px',
                    flexShrink: 0,
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '0.5rem',
                    padding: '1.5rem 1rem',
                    position: 'fixed',
                    left: 0,
                    top: '3.75rem',
                    height: 'calc(100vh - 3.75rem)',
                    overflowY: 'auto',
                    background: 'rgba(18, 22, 74, 0.72)',
                    backdropFilter: 'blur(14px)',
                    borderRight: '1px solid var(--border)',
                    zIndex: 20,
                }}
            >
                <strong style={{ marginBottom: '0.25rem' }}>Admin Menu</strong>
                {navItems.map((item) => (
                    <button
                        key={item.key}
                        onClick={() => selectSection(item.key)}
                        style={{
                            textAlign: 'left',
                            padding: '0.55rem 0.75rem',
                            borderRadius: '8px',
                            border: '1px solid var(--border)',
                            cursor: 'pointer',
                            fontWeight: section === item.key ? 700 : 500,
                            background: section === item.key ? 'var(--orange)' : 'var(--bg-mid)',
                            color: section === item.key ? 'var(--bg-deep)' : 'var(--text)',
                        }}
                    >
                        {item.label}
                    </button>
                ))}
            </aside>

            <div style={{ flex: 1, minWidth: 0, marginLeft: '246px' }}>
                <h1>Admin Dashboard</h1>
                {message && (
                    <p className="notice notice-success" role="status">
                        {message}
                    </p>
                )}
                {popupMessage && (
                    <div
                        role="dialog"
                        aria-modal="true"
                        style={{
                            position: 'fixed',
                            inset: 0,
                            backgroundColor: 'rgba(0, 0, 0, 0.7)',
                            display: 'flex',
                            alignItems: 'center',
                            justifyContent: 'center',
                            zIndex: 1000,
                        }}
                    >
                        <div
                            className="card"
                            style={{ padding: '1.5rem', maxWidth: '420px', width: '90%', textAlign: 'center' }}
                        >
                            <h3 style={{ marginTop: 0 }}>Rule Updated</h3>
                            <p>{popupMessage}</p>
                            <Button variant="primary" onClick={() => setPopupMessage(null)}>
                                OK
                            </Button>
                        </div>
                    </div>
                )}

                {section === 'reports' && (
                    <section className="section-gap">
                        <h2>Reports &amp; Fraud Dashboard</h2>
                        <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1rem', flexWrap: 'wrap' }}>
                            <Button
                                variant={adminTab === 'liability' ? 'primary' : 'secondary'}
                                onClick={() => setAdminTab('liability')}
                            >
                                Daily Liability
                            </Button>
                            <Button
                                variant={adminTab === 'ab' ? 'primary' : 'secondary'}
                                onClick={() => setAdminTab('ab')}
                            >
                                A/B Test Results
                            </Button>
                            <Button
                                variant={adminTab === 'fraud' ? 'primary' : 'secondary'}
                                onClick={() => setAdminTab('fraud')}
                            >
                                Fraud Review Queue ({fraudQueue.length})
                            </Button>
                        </div>
                        {adminTab === 'liability' && dailyReport && (
                            <div className="card" style={{ padding: '1rem' }}>
                                <p>
                                    <strong>Earned:</strong> {dailyReport.earned} pts
                                </p>
                                <p>
                                    <strong>Spent:</strong> {dailyReport.spent} pts
                                </p>
                                <p>
                                    <strong>Expired:</strong> {dailyReport.expired} pts
                                </p>
                                <p>
                                    <strong>Outstanding Liability:</strong>{' '}
                                    <span className="accent">{dailyReport.outstanding_liability_points}</span> pts ($
                                    {dailyReport.outstanding_liability_usd.toFixed(4)})
                                </p>
                                <p>
                                    <strong>Flagged Accounts:</strong> {dailyReport.flagged_accounts}
                                </p>
                            </div>
                        )}
                        {adminTab === 'ab' && weeklyReport && (
                            <div className="card" style={{ padding: '1rem' }}>
                                <p>
                                    <strong>Points Group:</strong> {weeklyReport.ab_groups.points} users
                                </p>
                                <p>
                                    <strong>Control Group:</strong> {weeklyReport.ab_groups.control} users
                                </p>
                            </div>
                        )}
                        {adminTab === 'fraud' && (
                            <div className="card" style={{ padding: '1rem' }}>
                                {fraudQueue.length === 0 ? (
                                    <p className="muted">No pending fraud signals.</p>
                                ) : (
                                    <ul className="history-list">
                                        {fraudQueue.map((f) => (
                                            <li key={f.id}>
                                                User #{f.user_id} — <strong>{f.signal_type}</strong> (held:{' '}
                                                {f.held_points} pts){' '}
                                                <Button
                                                    variant="secondary"
                                                    onClick={async () => {
                                                        await apiFetch(`/admin/fraud/${f.id}/resolve`, {
                                                            method: 'POST',
                                                            body: JSON.stringify({ decision: 'approve' }),
                                                        });
                                                        await load();
                                                    }}
                                                >
                                                    Approve
                                                </Button>{' '}
                                                <Button
                                                    variant="danger"
                                                    onClick={async () => {
                                                        await apiFetch(`/admin/fraud/${f.id}/resolve`, {
                                                            method: 'POST',
                                                            body: JSON.stringify({ decision: 'reject' }),
                                                        });
                                                        await load();
                                                    }}
                                                >
                                                    Reject
                                                </Button>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </div>
                        )}
                    </section>
                )}

                {section === 'accounts' && (
                    <section className="section-gap">
                        <h2>Accounts</h2>
                        <div className="table-wrap card" style={{ padding: '0.5rem', overflowX: 'auto' }}>
                            <table style={{ width: '100%', borderCollapse: 'collapse' }}>
                                <thead>
                                    <tr style={{ borderBottom: '1px solid var(--border)', textAlign: 'left' }}>
                                        <th style={{ padding: '0.75rem 1rem' }}>ID</th>
                                        <th style={{ padding: '0.75rem 1rem' }}>Name</th>
                                        <th style={{ padding: '0.75rem 1rem' }}>Email</th>
                                        <th style={{ padding: '0.75rem 1rem' }}>Role</th>
                                        <th style={{ padding: '0.75rem 1rem' }}>Balance</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {users.slice((userPage - 1) * 15, userPage * 15).map((u) => (
                                        <tr
                                            key={u.id}
                                            onClick={() => router.push(`/admin/users/${u.id}`)}
                                            style={{ cursor: 'pointer', borderBottom: '1px solid var(--border)' }}
                                            title="Click to view account details"
                                        >
                                            <td style={{ padding: '0.75rem 1rem' }}>{u.id}</td>
                                            <td style={{ padding: '0.75rem 1rem', fontWeight: 600 }}>{u.name}</td>
                                            <td style={{ padding: '0.75rem 1rem', color: 'var(--text-muted)' }}>
                                                {u.email}
                                            </td>
                                            <td style={{ padding: '0.75rem 1rem' }}>{u.role}</td>
                                            <td style={{ padding: '0.75rem 1rem' }}>
                                                <span className="accent">{u.available_balance}</span> pts (pending:{' '}
                                                {u.pending_balance})
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                        {users.length > 15 && (
                            <div style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', marginTop: '0.75rem' }}>
                                <Button
                                    variant="secondary"
                                    disabled={userPage === 1}
                                    onClick={() => setUserPage((p) => p - 1)}
                                >
                                    Prev
                                </Button>
                                <span className="muted">
                                    Page {userPage} of {Math.ceil(users.length / 15)}
                                </span>
                                <Button
                                    variant="secondary"
                                    disabled={userPage * 15 >= users.length}
                                    onClick={() => setUserPage((p) => p + 1)}
                                >
                                    Next
                                </Button>
                            </div>
                        )}
                    </section>
                )}

                {section === 'rules' && (
                    <section className="section-gap">
                        <h2>Reward Rules</h2>
                        {rules.length === 0 ? (
                            <p className="muted">No rules configured yet.</p>
                        ) : (
                            rules.map((r) => (
                                <div
                                    key={r.code}
                                    className="card rule-card"
                                    style={{ marginBottom: '1rem', padding: '1rem' }}
                                >
                                    <strong>{r.name}</strong> (<code>{r.code}</code>)
                                    <TextArea
                                        rows={2}
                                        value={ruleEdits[r.code] ?? ''}
                                        onChange={(e) => setRuleEdits({ ...ruleEdits, [r.code]: e.target.value })}
                                    />
                                    <Button variant="primary" onClick={() => saveRule(r)}>
                                        Save Rule
                                    </Button>
                                </div>
                            ))
                        )}
                    </section>
                )}

                {section === 'shows' && (
                    <section className="section-gap" style={{ maxWidth: '760px', margin: '0 auto' }}>
                        <div
                            style={{
                                display: 'flex',
                                justifyContent: 'space-between',
                                alignItems: 'center',
                                marginBottom: '1rem',
                            }}
                        >
                            <h2 style={{ margin: 0 }}>Add Show</h2>
                            <a
                                href="/admin/existing?type=show"
                                style={{
                                    padding: '0.55rem 1.1rem',
                                    borderRadius: '9999px',
                                    border: '1px solid var(--border)',
                                    background: 'var(--surface)',
                                    color: 'var(--text)',
                                    textDecoration: 'none',
                                    fontWeight: 600,
                                }}
                            >
                                Existing Shows →
                            </a>
                        </div>
                        <form
                            onSubmit={(e) => addContent(e, 'show')}
                            className="form-stack card"
                            style={{ padding: '1.75rem', width: '100%' }}
                        >
                            <TextInput
                                type="text"
                                placeholder="Show Title"
                                value={title}
                                onChange={(e) => setTitle(e.target.value)}
                                required
                            />
                            <TextInput
                                type="text"
                                placeholder="Slug (e.g. my-short-drama)"
                                value={slug}
                                onChange={(e) => setSlug(e.target.value)}
                                required
                            />
                            <TextArea
                                placeholder="Show Bio / Description"
                                value={bio}
                                onChange={(e) => setBio(e.target.value)}
                                rows={3}
                            />
                            <TextInput
                                type="url"
                                placeholder="Poster URL (https://...)"
                                value={poster}
                                onChange={(e) => setPoster(e.target.value)}
                            />
                            {poster && (
                                <img
                                    src={poster}
                                    alt="Poster preview"
                                    style={{
                                        width: '140px',
                                        aspectRatio: '2 / 3',
                                        objectFit: 'cover',
                                        borderRadius: '8px',
                                        border: '1px solid var(--border)',
                                    }}
                                />
                            )}
                            <TextInput
                                type="url"
                                placeholder="Movie / Video URL (https://...)"
                                value={movieUrl}
                                onChange={(e) => setMovieUrl(e.target.value)}
                            />
                            <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                                <input
                                    type="checkbox"
                                    checked={isPremium}
                                    onChange={(e) => setIsPremium(e.target.checked)}
                                />{' '}
                                Premium
                            </label>
                            {isPremium && (
                                <TextInput
                                    type="number"
                                    min={1}
                                    value={unlockCost}
                                    onChange={(e) => setUnlockCost(Number(e.target.value))}
                                />
                            )}
                            <Button type="submit" variant="primary">
                                Add Show
                            </Button>
                        </form>
                    </section>
                )}

                {section === 'series' && (
                    <section className="section-gap" style={{ maxWidth: '760px', margin: '0 auto' }}>
                        <div
                            style={{
                                display: 'flex',
                                justifyContent: 'space-between',
                                alignItems: 'center',
                                marginBottom: '1rem',
                            }}
                        >
                            <h2 style={{ margin: 0 }}>Add Series</h2>
                            <a
                                href="/admin/existing?type=series"
                                style={{
                                    padding: '0.55rem 1.1rem',
                                    borderRadius: '9999px',
                                    border: '1px solid var(--border)',
                                    background: 'var(--surface)',
                                    color: 'var(--text)',
                                    textDecoration: 'none',
                                    fontWeight: 600,
                                }}
                            >
                                Existing Series →
                            </a>
                        </div>
                        <form
                            onSubmit={(e) => addContent(e, 'series')}
                            className="form-stack card"
                            style={{ padding: '1.75rem', width: '100%' }}
                        >
                            <TextInput
                                type="text"
                                placeholder="Series Title"
                                value={title}
                                onChange={(e) => setTitle(e.target.value)}
                                required
                            />
                            <TextInput
                                type="text"
                                placeholder="Slug (e.g. my-series)"
                                value={slug}
                                onChange={(e) => setSlug(e.target.value)}
                                required
                            />
                            <TextArea
                                placeholder="Series Bio / Description"
                                value={bio}
                                onChange={(e) => setBio(e.target.value)}
                                rows={3}
                            />
                            <TextInput
                                type="url"
                                placeholder="Poster URL (https://...)"
                                value={poster}
                                onChange={(e) => setPoster(e.target.value)}
                            />
                            {poster && (
                                <img
                                    src={poster}
                                    alt="Poster preview"
                                    style={{
                                        width: '140px',
                                        aspectRatio: '2 / 3',
                                        objectFit: 'cover',
                                        borderRadius: '8px',
                                        border: '1px solid var(--border)',
                                    }}
                                />
                            )}
                            <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                                <input
                                    type="checkbox"
                                    checked={isPremium}
                                    onChange={(e) => setIsPremium(e.target.checked)}
                                />{' '}
                                Premium
                            </label>
                            {isPremium && (
                                <TextInput
                                    type="number"
                                    min={1}
                                    value={unlockCost}
                                    onChange={(e) => setUnlockCost(Number(e.target.value))}
                                />
                            )}
                            <div className="card" style={{ padding: '1rem' }}>
                                <div
                                    style={{ display: 'flex', justifyContent: 'space-between', marginBottom: '0.5rem' }}
                                >
                                    <strong>Episodes ({seriesEpisodes.length})</strong>
                                    <div style={{ display: 'flex', gap: '0.5rem' }}>
                                        <Button
                                            type="button"
                                            variant="secondary"
                                            onClick={() =>
                                                setSeriesEpisodes([...seriesEpisodes, { title: '', video_url: '' }])
                                            }
                                        >
                                            + Add Episode
                                        </Button>
                                        {seriesEpisodes.length > 1 && (
                                            <Button
                                                type="button"
                                                variant="secondary"
                                                onClick={() => setSeriesEpisodes(seriesEpisodes.slice(0, -1))}
                                            >
                                                Remove Last
                                            </Button>
                                        )}
                                    </div>
                                </div>
                                {seriesEpisodes.map((ep, idx) => (
                                    <div key={idx} style={{ marginBottom: '0.5rem' }}>
                                        <TextInput
                                            type="text"
                                            placeholder={`Episode ${idx + 1} Title (optional)`}
                                            value={ep.title}
                                            onChange={(e) => {
                                                const n = [...seriesEpisodes];
                                                n[idx] = { ...n[idx], title: e.target.value };
                                                setSeriesEpisodes(n);
                                            }}
                                            style={{ marginBottom: '0.25rem' }}
                                        />
                                        <TextInput
                                            type="url"
                                            placeholder={`Episode ${idx + 1} Video URL`}
                                            value={ep.video_url}
                                            onChange={(e) => {
                                                const n = [...seriesEpisodes];
                                                n[idx] = { ...n[idx], video_url: e.target.value };
                                                setSeriesEpisodes(n);
                                            }}
                                            required
                                        />
                                    </div>
                                ))}
                            </div>
                            <Button type="submit" variant="primary">
                                Add Series
                            </Button>
                        </form>
                    </section>
                )}
            </div>
        </main>
    );
}
