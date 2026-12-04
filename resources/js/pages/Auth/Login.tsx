// ログイン画面(GET /login)。送信先の処理は src/http/handlers/sessions.rs の store。
// ★<Form> は Inertia の部品。成りすまし対策の合言葉(CSRF)とエラーの受け取りを自動でやってくれる。
import { Form, Link } from '@inertiajs/react';

import TextField from '../../components/TextField';
import AppLayout from '../../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout title="ログイン">
            <div className="card mx-auto max-w-md">
                <h1 className="mb-6 text-2xl font-semibold">ログイン</h1>

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="メールアドレス"
                                name="email"
                                type="email"
                                autoComplete="email"
                                error={errors.email}
                                autoFocus
                            />
                            <TextField
                                label="パスワード"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                error={errors.password}
                            />

                            <label className="flex items-center gap-2 text-sm text-stone-600">
                                <input type="checkbox" name="remember" value="1" />
                                ログインしたままにする
                            </label>

                            <button type="submit" className="btn-primary mt-2" disabled={processing}>
                                {processing ? '確認中…' : 'ログイン'}
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-center text-sm text-stone-600">
                    はじめての方は{' '}
                    <Link href="/register" className="link">
                        新規登録
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
