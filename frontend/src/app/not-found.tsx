export default function NotFound() {
    return (
        <main id="content" className="page page-narrow">
            <h1 className="gradient-text">Page not found</h1>
            <p className="muted">That address is not available.</p>
            <p>
                <a className="btn btn-primary" href="/">
                    Back home
                </a>
            </p>
        </main>
    );
}
