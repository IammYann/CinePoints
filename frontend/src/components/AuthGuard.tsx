'use client';

import { useEffect, useState, type ReactNode } from 'react';
import { usePathname, useRouter } from 'next/navigation';

const PUBLIC_PATHS = ['/login', '/register'];

export function AuthGuard({ children }: { children: ReactNode }) {
    const pathname = usePathname();
    const router = useRouter();
    const [allowed, setAllowed] = useState(false);

    useEffect(() => {
        if (PUBLIC_PATHS.includes(pathname)) {
            setAllowed(true);
            return;
        }
        const userId = localStorage.getItem('user_id');
        if (!userId) {
            setAllowed(false);
            router.replace('/login');
        } else {
            setAllowed(true);
        }
    }, [pathname, router]);

    if (!allowed) {
        return null;
    }

    return <>{children}</>;
}
