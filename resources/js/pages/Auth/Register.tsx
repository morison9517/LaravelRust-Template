// 新規登録画面(GET /register)。送信先の処理は src/http/handlers/registrations.rs の store。
// ★確認用の欄の名前は password_confirmation。サーバー側の rule.Confirmed がこの名前を探す。
import { Form, Link } from '@inertiajs/react';

import TextField from '../../components/TextField';
import AppLayout from '../../layouts/AppLayout';

export default function Register() {
    return (
        <AppLayout title="新規登録">
            <div className="card mx-auto max-w-md">
                <h1 className="mb-6 text-2xl font-semibold">新規登録</h1>

                <Form
                    action="/register"
                    method="post"
                    resetOnError={['password', 'password_confirmation']}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField label="名前" name="name" autoComplete="name" error={errors.name} autoFocus />
                            <TextField
                                label="メールアドレス"
                                name="email"
                                type="email"
                                autoComplete="email"
                                error={errors.email}
                            />
                            <TextField
                                label="パスワード(8文字以上)"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <TextField
                                label="パスワード(確認)"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                            />

                            <button type="submit" className="btn-primary mt-2" disabled={processing}>
                                {processing ? '登録中…' : '登録する'}
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-center text-sm text-stone-600">
                    登録済みの方は{' '}
                    <Link href="/login" className="link">
                        ログイン
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
