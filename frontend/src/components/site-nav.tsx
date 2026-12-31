'use client';

import { useEffect, useState } from 'react';
import { usePathname } from 'next/navigation';
import { Button } from './ui';

type SessionUser = {
    id: string;
    name: string;
    email: string;
    role: string;
};

function readUser(): SessionUser | null {
    const id = localStorage.getItem('user_id');
    const name = localStorage.getItem('user_name');
    const email = localStorage.getItem('user_email');
    const role = localStorage.getItem('user_role') ?? 'user';
    if (!id || !name || !email) return null;
    return { id, name, email, role };
}

export function SiteNav() {
    const pathname = usePathname();
    const [scrolled, setScrolled] = useState(false);
    const [user, setUser] = useState<SessionUser | null>(null);

    useEffect(() => {
        const onScroll = () => setScrolled(window.scrollY > 8);
        onScroll();
        window.addEventListener('scroll', onScroll, { passive: true });
        return () => window.removeEventListener('scroll', onScroll);
    }, []);

    useEffect(() => {
        const sync = () => setUser(readUser());
        sync();
        window.addEventListener('auth-changed', sync);
        return () => window.removeEventListener('auth-changed', sync);
    }, []);

    const logout = () => {
        localStorage.removeItem('auth_token');
        localStorage.removeItem('user_id');
        localStorage.removeItem('user_name');
        localStorage.removeItem('user_email');
        localStorage.removeItem('user_role');
        setUser(null);
        window.dispatchEvent(new Event('auth-changed'));
    };

    const item = (href: string, label: string) => (
        <a className="nav-link" href={href} aria-current={pathname === href ? 'page' : undefined}>
            {label}
        </a>
    );

    return (
        <header className="site-nav" data-scrolled={scrolled ? 'true' : 'false'}>
            <a className="skip-link" href="#content">
                Skip to content
            </a>
            <a className="wordmark" href="/">
                CinePlus
            </a>
            <nav className="nav-links" aria-label="Primary">
                {item('/rewards', 'Rewards')}
                {user?.role === 'admin' && item('/admin', 'Admin')}
            </nav>
            <div className="nav-account">
                {user ? (
                    <>
                        <span>
                            <strong>{user.name}</strong>
                            <span className="nav-email"> ({user.email})</span>
                        </span>
                        <Button variant="secondary" onClick={logout}>
                            Logout
                        </Button>
                    </>
                ) : (
                    <>
                        {item('/login', 'Login')}
                        <a
                            className="btn btn-primary"
                            href="/register"
                            aria-current={pathname === '/register' ? 'page' : undefined}
                        >
                            Register
                        </a>
                    </>
                )}
            </div>
        </header>
    );
}
