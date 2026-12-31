'use client';

import { useState, type FormEvent } from 'react';
import { apiFetch } from '../../lib/api';
import { Button, TextInput } from '../../components/ui';
import { useRouter } from 'next/navigation';

export default function LoginPage() {
    const router = useRouter();
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [message, setMessage] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);

    const onSubmit = async (e: FormEvent) => {
        e.preventDefault();
        setError(null);
        setMessage(null);
        try {
            const res = await apiFetch<{
                token?: string;
                user: { id: number; name: string; email: string; role: string };
            }>('/auth/login', {
                method: 'POST',
                body: JSON.stringify({ email, password }),
            });
            if (res.token) localStorage.setItem('auth_token', res.token);
            localStorage.setItem('user_id', String(res.user.id));
            localStorage.setItem('user_name', res.user.name);
            localStorage.setItem('user_email', res.user.email);
            localStorage.setItem('user_role', res.user.role);
            window.dispatchEvent(new Event('auth-changed'));
            setMessage(`Logged in as ${res.user.name} (${res.user.email})`);
            router.push('/');
        } catch (err: unknown) {
            setError(err instanceof Error ? err.message : 'Login failed');
        }
    };

    return (
        <main id="content" className="page">
            <section className="card auth-card">
                <h1 className="gradient-text">Login</h1>
                {error && (
                    <p className="notice notice-error" role="alert">
                        <strong>Error.</strong> {error}
                    </p>
                )}
                {message && (
                    <p className="notice" role="status">
                        <strong>Signed in.</strong> {message}
                    </p>
                )}
                <form onSubmit={onSubmit} className="form-stack">
                    <label className="field-label">
                        Email
                        <TextInput
                            type="email"
                            autoComplete="email"
                            placeholder="Email"
                            value={email}
                            onChange={(e) => setEmail(e.target.value)}
                            required
                        />
                    </label>
                    <label className="field-label">
                        Password
                        <TextInput
                            type="password"
                            autoComplete="current-password"
                            placeholder="Password"
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                            required
                        />
                    </label>
                    <Button type="submit" variant="primary">
                        Login
                    </Button>
                </form>
                <p className="muted">
                    New here? <a href="/register">Create an account</a>
                </p>
            </section>
        </main>
    );
}
