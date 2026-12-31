import { n as e } from './rolldown-runtime-WkwZ5CU-.js';
import { t } from './app-Bd7kU_Yg.js';
import { t as n } from './jsx-runtime-BZi9cxqW.js';
var r = e(t(), 1),
    i = n(),
    a = [
        { value: `add`, label: `+` },
        { value: `subtract`, label: `−` },
        { value: `multiply`, label: `×` },
        { value: `divide`, label: `÷` },
    ],
    o = { add: `+`, subtract: `−`, multiply: `×`, divide: `÷` };
function s() {
    let [e, t] = (0, r.useState)(`12`),
        [n, s] = (0, r.useState)(`8`),
        [c, l] = (0, r.useState)(`add`),
        [u, d] = (0, r.useState)(null),
        [f, p] = (0, r.useState)(null),
        [m, h] = (0, r.useState)(!1),
        [g, _] = (0, r.useState)([]);
    async function v() {
        try {
            let e = await (await fetch(`/api/calculations`)).json();
            e.success && e.data && _(e.data);
        } catch {}
    }
    (0, r.useEffect)(() => {
        v();
    }, []);
    async function y(t) {
        (t.preventDefault(), p(null), h(!0));
        try {
            let t = await fetch(`/api/calculations`, {
                    method: `POST`,
                    headers: { 'Content-Type': `application/json` },
                    body: JSON.stringify({ operation: c, left_operand: Number(e), right_operand: Number(n) }),
                }),
                r = await t.json();
            if (!t.ok || !r.success || !r.data) {
                p(r.message || `Calculation failed`);
                return;
            }
            (d(r.data.result), _((e) => [r.data, ...e]));
        } catch {
            p(`Could not reach the calculator API.`);
        } finally {
            h(!1);
        }
    }
    async function b(e) {
        try {
            (await fetch(`/api/calculations/${e}`, { method: `DELETE` })).ok && _((t) => t.filter((t) => t.id !== e));
        } catch {}
    }
    return (0, i.jsx)(`div`, {
        className: `min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center p-6`,
        children: (0, i.jsxs)(`div`, {
            className: `w-full max-w-md space-y-6`,
            children: [
                (0, i.jsxs)(`div`, {
                    className: `rounded-2xl bg-slate-900 border border-slate-800 p-6 shadow-xl space-y-5`,
                    children: [
                        (0, i.jsxs)(`div`, {
                            className: `flex items-center justify-between`,
                            children: [
                                (0, i.jsx)(`h1`, {
                                    className: `text-xl font-semibold tracking-tight`,
                                    children: `Calculator`,
                                }),
                                (0, i.jsx)(`span`, {
                                    className: `text-xs text-slate-400`,
                                    children: `Laravel Rust + MariaDB`,
                                }),
                            ],
                        }),
                        (0, i.jsxs)(`form`, {
                            onSubmit: y,
                            className: `space-y-4`,
                            children: [
                                (0, i.jsxs)(`div`, {
                                    className: `grid grid-cols-2 gap-3`,
                                    children: [
                                        (0, i.jsxs)(`div`, {
                                            children: [
                                                (0, i.jsx)(`label`, {
                                                    className: `block text-xs text-slate-400 mb-1`,
                                                    children: `Left Operand`,
                                                }),
                                                (0, i.jsx)(`input`, {
                                                    type: `number`,
                                                    step: `any`,
                                                    required: !0,
                                                    value: e,
                                                    onChange: (e) => t(e.target.value),
                                                    className: `w-full rounded-lg bg-slate-800 border border-slate-700 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500`,
                                                }),
                                            ],
                                        }),
                                        (0, i.jsxs)(`div`, {
                                            children: [
                                                (0, i.jsx)(`label`, {
                                                    className: `block text-xs text-slate-400 mb-1`,
                                                    children: `Right Operand`,
                                                }),
                                                (0, i.jsx)(`input`, {
                                                    type: `number`,
                                                    step: `any`,
                                                    required: !0,
                                                    value: n,
                                                    onChange: (e) => s(e.target.value),
                                                    className: `w-full rounded-lg bg-slate-800 border border-slate-700 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500`,
                                                }),
                                            ],
                                        }),
                                    ],
                                }),
                                (0, i.jsx)(`div`, {
                                    className: `grid grid-cols-4 gap-2`,
                                    children: a.map((e) =>
                                        (0, i.jsx)(
                                            `button`,
                                            {
                                                type: `button`,
                                                onClick: () => l(e.value),
                                                className: `py-2.5 rounded-lg text-lg font-medium transition ${c === e.value ? `bg-indigo-600 text-white` : `bg-slate-800 text-slate-300 hover:bg-slate-700`}`,
                                                children: e.label,
                                            },
                                            e.value,
                                        ),
                                    ),
                                }),
                                (0, i.jsx)(`button`, {
                                    type: `submit`,
                                    disabled: m,
                                    className: `w-full rounded-lg bg-indigo-600 hover:bg-indigo-500 disabled:opacity-50 py-2.5 text-sm font-medium transition`,
                                    children: m ? `Calculating...` : `Calculate`,
                                }),
                            ],
                        }),
                        f &&
                            (0, i.jsx)(`div`, {
                                className: `rounded-lg bg-red-950/60 border border-red-800 px-3 py-2 text-sm text-red-300`,
                                children: f,
                            }),
                        u !== null &&
                            !f &&
                            (0, i.jsxs)(`div`, {
                                className: `rounded-lg bg-slate-800/80 border border-slate-700 px-4 py-3 flex items-center justify-between`,
                                children: [
                                    (0, i.jsx)(`span`, {
                                        className: `text-xs uppercase tracking-wider text-slate-400`,
                                        children: `Result`,
                                    }),
                                    (0, i.jsx)(`span`, {
                                        className: `text-2xl font-bold text-indigo-400`,
                                        children: u,
                                    }),
                                ],
                            }),
                    ],
                }),
                (0, i.jsxs)(`div`, {
                    className: `rounded-2xl bg-slate-900 border border-slate-800 p-6 shadow-xl space-y-3`,
                    children: [
                        (0, i.jsx)(`h2`, { className: `text-sm font-medium text-slate-300`, children: `History` }),
                        g.length === 0
                            ? (0, i.jsx)(`p`, { className: `text-xs text-slate-500`, children: `No calculations yet.` })
                            : (0, i.jsx)(`ul`, {
                                  className: `space-y-2 max-h-60 overflow-y-auto`,
                                  children: g.map((e) =>
                                      (0, i.jsxs)(
                                          `li`,
                                          {
                                              className: `flex items-center justify-between rounded-lg bg-slate-800/60 px-3 py-2 text-sm`,
                                              children: [
                                                  (0, i.jsxs)(`span`, {
                                                      children: [
                                                          e.left_operand,
                                                          ` `,
                                                          o[e.operation] ?? e.operation,
                                                          ` `,
                                                          e.right_operand,
                                                          ` =`,
                                                          ` `,
                                                          (0, i.jsx)(`strong`, {
                                                              className: `text-indigo-400`,
                                                              children: e.result,
                                                          }),
                                                      ],
                                                  }),
                                                  (0, i.jsx)(`button`, {
                                                      type: `button`,
                                                      onClick: () => b(e.id),
                                                      className: `text-xs text-slate-500 hover:text-red-400 transition`,
                                                      children: `Delete`,
                                                  }),
                                              ],
                                          },
                                          e.id,
                                      ),
                                  ),
                              }),
                    ],
                }),
            ],
        }),
    });
}
export { s as default };
