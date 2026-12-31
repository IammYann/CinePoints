import { useEffect, useState } from 'react';

interface Calculation {
    id: number;
    operation: string;
    left_operand: number;
    right_operand: number;
    result: number;
    created_at: string;
}

interface ApiResponse<T> {
    success: boolean;
    message: string;
    data: T | null;
}

const OPERATIONS = [
    { value: 'add', label: '+' },
    { value: 'subtract', label: '−' },
    { value: 'multiply', label: '×' },
    { value: 'divide', label: '÷' },
] as const;

const SYMBOL_MAP: Record<string, string> = {
    add: '+',
    subtract: '−',
    multiply: '×',
    divide: '÷',
};

export default function Welcome() {
    const [left, setLeft] = useState('12');
    const [right, setRight] = useState('8');
    const [operation, setOperation] = useState<string>('add');
    const [result, setResult] = useState<number | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [loading, setLoading] = useState(false);
    const [history, setHistory] = useState<Calculation[]>([]);

    async function fetchHistory() {
        try {
            const res = await fetch('/api/calculations');
            const json: ApiResponse<Calculation[]> = await res.json();
            if (json.success && json.data) {
                setHistory(json.data);
            }
        } catch {
            // ignore initial load error
        }
    }

    useEffect(() => {
        fetchHistory();
    }, []);

    async function handleCalculate(e: React.FormEvent) {
        e.preventDefault();
        setError(null);
        setLoading(true);

        try {
            const res = await fetch('/api/calculations', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    operation,
                    left_operand: Number(left),
                    right_operand: Number(right),
                }),
            });

            const json: ApiResponse<Calculation> = await res.json();
            if (!res.ok || !json.success || !json.data) {
                setError(json.message || 'Calculation failed');
                return;
            }

            setResult(json.data.result);
            setHistory((prev) => [json.data!, ...prev]);
        } catch {
            setError('Could not reach the calculator API.');
        } finally {
            setLoading(false);
        }
    }

    async function handleDelete(id: number) {
        try {
            const res = await fetch(`/api/calculations/${id}`, {
                method: 'DELETE',
            });
            if (res.ok) {
                setHistory((prev) => prev.filter((item) => item.id !== id));
            }
        } catch {
            // ignore delete error
        }
    }

    return (
        <div className="min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center p-6">
            <div className="w-full max-w-md space-y-6">
                <div className="rounded-2xl bg-slate-900 border border-slate-800 p-6 shadow-xl space-y-5">
                    <div className="flex items-center justify-between">
                        <h1 className="text-xl font-semibold tracking-tight">Calculator</h1>
                        <span className="text-xs text-slate-400">Laravel Rust + MariaDB</span>
                    </div>

                    <form onSubmit={handleCalculate} className="space-y-4">
                        <div className="grid grid-cols-2 gap-3">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">
                                    Left Operand
                                </label>
                                <input
                                    type="number"
                                    step="any"
                                    required
                                    value={left}
                                    onChange={(e) => setLeft(e.target.value)}
                                    className="w-full rounded-lg bg-slate-800 border border-slate-700 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">
                                    Right Operand
                                </label>
                                <input
                                    type="number"
                                    step="any"
                                    required
                                    value={right}
                                    onChange={(e) => setRight(e.target.value)}
                                    className="w-full rounded-lg bg-slate-800 border border-slate-700 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500"
                                />
                            </div>
                        </div>

                        <div className="grid grid-cols-4 gap-2">
                            {OPERATIONS.map((op) => (
                                <button
                                    key={op.value}
                                    type="button"
                                    onClick={() => setOperation(op.value)}
                                    className={`py-2.5 rounded-lg text-lg font-medium transition ${
                                        operation === op.value
                                            ? 'bg-indigo-600 text-white'
                                            : 'bg-slate-800 text-slate-300 hover:bg-slate-700'
                                    }`}
                                >
                                    {op.label}
                                </button>
                            ))}
                        </div>

                        <button
                            type="submit"
                            disabled={loading}
                            className="w-full rounded-lg bg-indigo-600 hover:bg-indigo-500 disabled:opacity-50 py-2.5 text-sm font-medium transition"
                        >
                            {loading ? 'Calculating...' : 'Calculate'}
                        </button>
                    </form>

                    {error && (
                        <div className="rounded-lg bg-red-950/60 border border-red-800 px-3 py-2 text-sm text-red-300">
                            {error}
                        </div>
                    )}

                    {result !== null && !error && (
                        <div className="rounded-lg bg-slate-800/80 border border-slate-700 px-4 py-3 flex items-center justify-between">
                            <span className="text-xs uppercase tracking-wider text-slate-400">
                                Result
                            </span>
                            <span className="text-2xl font-bold text-indigo-400">{result}</span>
                        </div>
                    )}
                </div>

                <div className="rounded-2xl bg-slate-900 border border-slate-800 p-6 shadow-xl space-y-3">
                    <h2 className="text-sm font-medium text-slate-300">History</h2>
                    {history.length === 0 ? (
                        <p className="text-xs text-slate-500">No calculations yet.</p>
                    ) : (
                        <ul className="space-y-2 max-h-60 overflow-y-auto">
                            {history.map((item) => (
                                <li
                                    key={item.id}
                                    className="flex items-center justify-between rounded-lg bg-slate-800/60 px-3 py-2 text-sm"
                                >
                                    <span>
                                        {item.left_operand}{' '}
                                        {SYMBOL_MAP[item.operation] ?? item.operation}{' '}
                                        {item.right_operand} ={' '}
                                        <strong className="text-indigo-400">{item.result}</strong>
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() => handleDelete(item.id)}
                                        className="text-xs text-slate-500 hover:text-red-400 transition"
                                    >
                                        Delete
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            </div>
        </div>
    );
}
