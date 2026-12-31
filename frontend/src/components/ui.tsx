import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from 'react';

type Variant = 'primary' | 'secondary' | 'danger';

export function Button({
    variant = 'primary',
    className = '',
    type = 'button',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
    return <button type={type} className={`btn btn-${variant} ${className}`.trim()} {...props} />;
}

export function TextInput({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input className={`field ${className}`.trim()} {...props} />;
}

export function TextArea({ className = '', ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea className={`field ${className}`.trim()} {...props} />;
}

export function Badge({ tone, children }: { tone: 'live' | 'premium'; children: ReactNode }) {
    return (
        <span className={`badge badge-${tone}`}>
            {tone === 'premium' && (
                <svg viewBox="0 0 16 16" aria-hidden="true">
                    <path d="M5 7V5a3 3 0 0 1 6 0v2h1.2A1.8 1.8 0 0 1 14 8.8v4.4A1.8 1.8 0 0 1 12.2 15H3.8A1.8 1.8 0 0 1 2 13.2V8.8A1.8 1.8 0 0 1 3.8 7H5zm1.2 0h3.6V5a1.8 1.8 0 0 0-3.6 0v2z" />
                </svg>
            )}
            {children}
        </span>
    );
}

export function PosterCard({
    href,
    title,
    description,
    imageUrl,
}: {
    href: string;
    title: string;
    description: string;
    imageUrl?: string;
}) {
    return (
        <a className="poster-card" href={href}>
            <div className="poster-art">
                {imageUrl ? (
                    <img src={imageUrl} alt="" />
                ) : (
                    <span className="poster-fallback" aria-hidden="true">
                        {title.slice(0, 1)}
                    </span>
                )}
            </div>
            <div className="poster-copy">
                <h3>{title}</h3>
                <p>{description}</p>
            </div>
        </a>
    );
}
