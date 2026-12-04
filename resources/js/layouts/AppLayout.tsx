// =============================================================================
// AppLayout = 全ページ共通のレイアウト(ヘッダー・フラッシュメッセージ・フッター)
//
//   各ページは <AppLayout title="..."> で中身を包むだけ。ヘッダーを直すときはこの1枚。
//   サイト名は .env の APP_NAME がそのまま出る(全ページのタイトルにも入る)。
// =============================================================================
import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

export default function AppLayout({ title, description, children }: Props) {
    const { name, user, status } = usePage().props;
    const { toast } = usePage().flash;

    return (
        <>
            <Head>
                <title>{`${title} | ${name}`}</title>
                {description && <meta name="description" content={description} />}
            </Head>

            <div className="flex min-h-screen flex-col bg-stone-50 text-stone-800">
                <header className="border-b border-stone-200 bg-white">
                    <nav className="mx-auto flex max-w-4xl items-center justify-between gap-4 px-6 py-4">
                        <Link href="/" className="text-lg font-semibold text-stone-900">
                            {name}
                        </Link>

                        <div className="flex items-center gap-4 text-sm">
                            {user ? (
                                <>
                                    <Link href="/tasks" className="hover:text-laravel">
                                        タスク
                                    </Link>
                                    <Link href="/dashboard" className="hover:text-laravel">
                                        {user.name} さん
                                    </Link>
                                    <Link href="/logout" method="post" as="button" className="btn-ghost">
                                        ログアウト
                                    </Link>
                                </>
                            ) : (
                                <>
                                    <Link href="/login" className="hover:text-laravel">
                                        ログイン
                                    </Link>
                                    <Link href="/register" className="btn-primary">
                                        新規登録
                                    </Link>
                                </>
                            )}
                        </div>
                    </nav>
                </header>

                {(toast || status) && (
                    <p role="status" className="mx-auto mt-6 w-full max-w-4xl px-6">
                        <span className="block rounded-md bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                            {toast ?? status}
                        </span>
                    </p>
                )}

                <main className="mx-auto w-full max-w-4xl flex-1 px-6 py-10">{children}</main>

                <footer className="border-t border-stone-200 py-6 text-center text-xs text-stone-500">© {name}</footer>
            </div>
        </>
    );
}
