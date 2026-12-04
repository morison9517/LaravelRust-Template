// マイページ(GET /dashboard)。ハンドラは src/http/handlers/dashboard.rs。
import { Link, usePage } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { Task } from '../types/models';

interface Props {
    joinedAt: string;
    stats: { open: number; completed: number };
    recentTasks: Task[];
}

export default function Dashboard({ joinedAt, stats, recentTasks }: Props) {
    const { user } = usePage().props;

    return (
        <AppLayout title="マイページ">
            <h1 className="text-2xl font-semibold">{user?.name} さん、こんにちは</h1>
            <p className="mt-1 text-sm text-stone-500">登録日 {joinedAt}</p>

            <div className="mt-8 grid gap-4 sm:grid-cols-2">
                <Stat label="未完了のタスク" value={stats.open} href="/tasks?status=open" accent />
                <Stat label="完了したタスク" value={stats.completed} href="/tasks?status=completed" />
            </div>

            <section className="card mt-8">
                <div className="flex items-center justify-between">
                    <h2 className="text-lg font-semibold">最近追加した未完了のタスク</h2>
                    <Link href="/tasks" className="link text-sm">
                        すべて見る
                    </Link>
                </div>

                {recentTasks.length === 0 ? (
                    <p className="mt-4 text-stone-500">
                        未完了のタスクはありません。{' '}
                        <Link href="/tasks/create" className="link">
                            追加する
                        </Link>
                    </p>
                ) : (
                    <ul className="mt-4 divide-y divide-stone-100">
                        {recentTasks.map((task) => (
                            <li key={task.id} className="py-2.5">
                                <Link href={`/tasks/${task.id}/edit`} className="hover:text-laravel">
                                    {task.title}
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}

function Stat({ label, value, href, accent }: { label: string; value: number; href: string; accent?: boolean }) {
    return (
        <Link
            href={href}
            className="card block transition-shadow hover:shadow-lg focus-visible:outline-2 focus-visible:outline-laravel"
        >
            <p className="text-sm text-stone-500">{label}</p>
            <p className={`mt-2 text-4xl font-bold tabular-nums ${accent ? 'text-laravel' : 'text-stone-900'}`}>
                {value}
                <span className="ml-1 text-base font-normal text-stone-500">件</span>
            </p>
        </Link>
    );
}
