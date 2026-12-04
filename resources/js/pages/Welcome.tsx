// =============================================================================
// Welcome = 起動直後のデモページ「セットアップ完了」(開発中だけ。本番では 404)
//
//   アプリ・DB・マイグレーション・Vite が動いているかを1枚で見せる環境チェック。ハンドラは src/http/handlers/welcome.rs。
//   ★AppLayout を使わず1枚で完結させている。レイアウトを作り替えても、このページは壊れないように。
//   ページの書き方の見本は pages/Dashboard.tsx を見てください。
// =============================================================================
import { Head, Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Check {
    ok: boolean;
    detail: string;
}

interface Props {
    laravelVersion: string;
    database: Check;
    tables: Check;
}

export default function Welcome({ laravelVersion, database, tables }: Props) {
    const checks: [string, Check][] = [
        ['アプリ(Laravel for Rust)', { ok: true, detail: `v${laravelVersion} で動いています` }],
        ['データベース(MySQL)', database],
        ['表(マイグレーション)', tables],
        [
            '画面(React + Vite)',
            {
                ok: true,
                detail: import.meta.env.DEV
                    ? '開発サーバーから配信中。保存するとすぐ反映されます'
                    : '組み立て済みのファイルで表示中',
            },
        ],
    ];
    const allOk = checks.every(([, check]) => check.ok);

    return (
        <div className="relative flex min-h-screen items-center justify-center overflow-hidden bg-stone-50 px-6 py-16 text-stone-800">
            <Head title="セットアップ完了 | Laravel for Rust" />
            <Terrain />

            <main className="relative w-full max-w-xl rounded-2xl border border-white/60 bg-white/85 p-8 shadow-2xl shadow-stone-900/10 backdrop-blur-md sm:p-10">
                <p className="text-sm font-semibold tracking-widest text-laravel">LARAVEL FOR RUST TEMPLATE</p>
                <h1 className="mt-2 text-3xl font-bold sm:text-4xl">
                    {allOk ? 'セットアップ完了 🎉' : 'もう少しです 🔧'}
                </h1>

                <ul className="mt-8 flex flex-col gap-3">
                    {checks.map(([label, check]) => (
                        <li
                            key={label}
                            className={`flex gap-3 rounded-lg px-4 py-3 ${check.ok ? 'bg-emerald-50' : 'bg-red-50'}`}
                        >
                            <span aria-hidden className="text-lg">
                                {check.ok ? '✅' : '❌'}
                            </span>
                            <span className="flex flex-col">
                                <span className="font-semibold">{label}</span>
                                <span className={`text-sm break-all ${check.ok ? 'text-stone-600' : 'text-red-700'}`}>
                                    {check.detail}
                                </span>
                            </span>
                        </li>
                    ))}
                </ul>

                <h2 className="mt-10 text-lg font-semibold">次にやってみること</h2>
                <ol className="mt-3 list-decimal space-y-2 pl-5 text-stone-700">
                    <li>
                        <code className="rounded bg-stone-100 px-1.5">resources/js/pages/Welcome.tsx</code>{' '}
                        の見出しを書き換えて保存 → 再読み込みなしで変わります
                    </li>
                    <li>
                        <Link href="/register" className="link">
                            新規登録
                        </Link>
                        してみる → DBに保存され、マイページに入れます
                    </li>
                    <li>
                        <Link href="/hogehoge" className="link">
                            存在しないURL
                        </Link>
                        を開く → 日本語のエラーページが出ます
                    </li>
                </ol>

                <p className="mt-8 text-xs text-stone-500">
                    このページは開発中だけ出ます。消し方は README の「お手本機能を外すとき」。
                </p>
            </main>

            <footer className="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
                <img src={laravel} alt="Laravel" className="h-6 w-auto opacity-65" />
                <a
                    href="https://laravel.com/rust/docs"
                    target="_blank"
                    rel="noreferrer"
                    className="text-xs text-stone-500 underline underline-offset-4"
                >
                    公式ドキュメント(英語)
                </a>
            </footer>
        </div>
    );
}

/** 背景の地形(WebGPU)。使えないブラウザでは空の写真を薄く敷く。 */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}
