'use client';

import { useEffect, useState, type FormEvent } from 'react';
import { useRouter } from 'next/navigation';
import { apiFetch } from '../../lib/api';
import { Button, TextInput } from '../../components/ui';

export default function RegisterPage() {
    const router = useRouter();
    const [name, setName] = useState('');
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [referralCode, setReferralCode] = useState<string | null>(null);
    const [otpStep, setOtpStep] = useState(false);
    const [otp, setOtp] = useState('');
    const [submitting, setSubmitting] = useState(false);
    const [message, setMessage] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        const params = new URLSearchParams(window.location.search);
        const ref = params.get('ref');
        if (ref) setReferralCode(ref);
    }, []);

    const onSubmit = async (e: FormEvent) => {
        e.preventDefault();
        if (submitting) return;
        if (!email.trim().toLowerCase().endsWith('@gmail.com')) {
            setError('Email must end with @gmail.com');
            return;
        }
        if (password.length <= 8 || !/[A-Z]/.test(password) || !/[^A-Za-z0-9]/.test(password)) {
            setError('Password must be more than 8 characters, include an uppercase letter, and include a symbol');
            return;
        }
        setSubmitting(true);
        setError(null);
        setMessage(null);
        try {
            await apiFetch('/auth/register', {
                method: 'POST',
                body: JSON.stringify({ name, email, password, referral_code: referralCode }),
            });
            setOtpStep(true);
            setMessage(`OTP sent to ${email}. Enter the 6-digit code below to verify.`);
        } catch (err: unknown) {
            setError(err instanceof Error ? err.message : 'Registration failed');
        } finally {
            setSubmitting(false);
        }
    };

    const onVerifyOtp = async (e: FormEvent) => {
        e.preventDefault();
        setError(null);
        setMessage(null);
        try {
            const res = await apiFetch<{
                token?: string;
                user?: { id: number; name: string; email: string; role: string };
            }>('/auth/verify-email', {
                method: 'POST',
                body: JSON.stringify({ email, otp }),
            });
            if (res.token) localStorage.setItem('auth_token', res.token);
            if (res.user) {
                localStorage.setItem('user_id', String(res.user.id));
                localStorage.setItem('user_name', res.user.name);
                localStorage.setItem('user_email', res.user.email);
                localStorage.setItem('user_role', res.user.role);
            }
            window.dispatchEvent(new Event('auth-changed'));
            setMessage('Email verified! Logging you in...');
            router.push('/');
        } catch (err: unknown) {
            setError(err instanceof Error ? err.message : 'OTP verification failed');
        }
    };

    return (
        <main id="content" className="page">
            <section className="card auth-card">
                <h1 className="gradient-text">Create Account</h1>
                {error && (
                    <p className="notice notice-error" role="alert">
                        <strong>Error.</strong> {error}
                    </p>
                )}
                {message && (
                    <p className="notice notice-success" role="status">
                        {message}
                    </p>
                )}
                {!otpStep ? (
                    <form onSubmit={onSubmit} className="form-stack">
                        <label className="field-label">
                            Name
                            <TextInput
                                type="text"
                                autoComplete="name"
                                placeholder="Name"
                                value={name}
                                onChange={(e) => setName(e.target.value)}
                                required
                            />
                        </label>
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
                                autoComplete="new-password"
                                placeholder="Password"
                                value={password}
                                onChange={(e) => setPassword(e.target.value)}
                                required
                            />
                        </label>
                        <Button type="submit" variant="primary" disabled={submitting}>
                            {submitting ? 'Sending OTP...' : 'Register'}
                        </Button>
                    </form>
                ) : (
                    <form onSubmit={onVerifyOtp} className="form-stack">
                        <label className="field-label">
                            6-Digit OTP Code
                            <TextInput
                                type="text"
                                placeholder="123456"
                                value={otp}
                                onChange={(e) => setOtp(e.target.value)}
                                required
                            />
                        </label>
                        <Button type="submit" variant="primary">
                            Verify OTP
                        </Button>
                    </form>
                )}
                <p className="auth-footer">
                    Already have an account? <a href="/login">Login</a>
                </p>
            </section>
        </main>
    );
}
