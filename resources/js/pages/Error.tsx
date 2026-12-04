// エラー画面(404・500 など)。Laravel が自動でこのページを使う(src/http/middleware/handle_inertia_requests.rs の error_page)。
// ★文言を直すときは下の表だけ。番号が表に無いときは、Laravel が付けた英語の理由がそのまま出る。
// ★開発中(APP_DEBUG=true)の 500 は、原因を調べやすいよう Laravel の詳しい画面が代わりに出る。
import { Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const messages: Record<number, { title: string; detail: string }> = {
    400: { title: '正しく受け取れませんでした', detail: '送られてきた内容に誤りがあります。' },
    401: { title: 'ログインが必要です', detail: 'このページを見るにはログインしてください。' },
    403: { title: '見る権限がありません', detail: 'このページを開く許可がありません。' },
    404: { title: 'ページが見つかりません', detail: 'URLが間違っているか、ページが移動・削除されました。' },
    419: {
        title: '画面の有効期限が切れました',
        detail: 'お手数ですが、ページを再読み込みしてからやり直してください。',
    },
    429: {
        title: '少し時間をおいてください',
        detail: '短い時間に操作が集中しました。しばらく待ってからやり直してください。',
    },
    500: { title: 'サーバーで問題が起きました', detail: 'しばらく待ってからやり直してください。' },
    503: { title: 'ただいまメンテナンス中です', detail: 'しばらく待ってからアクセスしてください。' },
};

export default function Error({ error }: Props) {
    const text = messages[error.status] ?? { title: error.message, detail: '' };

    return (
        <AppLayout title={text.title}>
            <div className="card mx-auto max-w-md text-center">
                <p className="text-5xl font-bold text-laravel">{error.status}</p>
                <h1 className="mt-4 text-xl font-semibold">{text.title}</h1>
                {text.detail && <p className="mt-2 text-stone-600">{text.detail}</p>}
                {error.status === 403 && error.message !== 'Forbidden' && (
                    <p className="mt-2 text-sm text-stone-500">{error.message}</p>
                )}
                <Link href="/" className="btn-primary mt-8 inline-block">
                    トップへ戻る
                </Link>
            </div>
        </AppLayout>
    );
}
