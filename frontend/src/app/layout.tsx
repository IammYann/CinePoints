import type { ReactNode } from 'react';
import { AuthGuard } from '../components/AuthGuard';
import { Poppins } from 'next/font/google';
import { SiteNav } from '../components/site-nav';
import './globals.css';

const poppins = Poppins({
    subsets: ['latin'],
    weight: ['400', '500', '600', '700'],
    variable: '--font-sans',
    display: 'swap',
});

export const metadata = {
    title: 'CinePlus Streaming & Rewards',
    description: 'Watch short dramas and earn loyalty points',
};

export default function RootLayout({ children }: { children: ReactNode }) {
    return (
        <html lang="en" className={poppins.variable}>
            <body>
                <SiteNav />
                <AuthGuard>{children}</AuthGuard>
            </body>
        </html>
    );
}
