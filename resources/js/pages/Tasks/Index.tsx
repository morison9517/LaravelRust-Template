// タスク一覧(GET /tasks)。ハンドラは src/http/handlers/tasks.rs の index。
// 完了の切り替えは別リソース(POST/DELETE /tasks/{id}/completion)。サーバーは Redirect::back() で
// 同じURLに戻すので、絞り込みとページ番号はそのまま保たれる。
import { Link, router } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Paginator, Task } from '../../types/models';

type Status = 'open' | 'completed' | 'all';

interface Props {
    tasks: Paginator<Task>;
    filters: { status: Status };
}

const tabs: { status: Status; label: string }[] = [
    { status: 'open', label: '未完了' },
    { status: 'completed', label: '完了' },
    { status: 'all', label: 'すべて' },
];

const emptyMessages: Record<Status, string> = {
    open: '未完了のタスクはありません。',
    completed: '完了したタスクはまだありません。',
    all: 'タスクはまだありません。最初の1件を追加しましょう。',
};

export default function Index({ tasks, filters }: Props) {
    return (
        <AppLayout title="タスク">
            <div className="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">タスク</h1>
                    <p className="mt-1 text-sm text-stone-500">{tasks.total} 件</p>
                </div>
                <Link href="/tasks/create" className="btn-primary">
                    + 新しいタスク
                </Link>
            </div>

            <nav aria-label="絞り込み" className="mt-6 flex gap-1 border-b border-stone-200 text-sm">
                {tabs.map((tab) => (
                    <Link
                        key={tab.status}
                        href={`/tasks?status=${tab.status}`}
                        aria-current={filters.status === tab.status ? 'page' : undefined}
                        className="-mb-px border-b-2 border-transparent px-4 py-2 text-stone-500 hover:text-stone-900 aria-[current=page]:border-laravel aria-[current=page]:font-semibold aria-[current=page]:text-stone-900"
                    >
                        {tab.label}
                    </Link>
                ))}
            </nav>

            {tasks.data.length === 0 ? (
                <p className="card mt-6 text-center text-stone-500">{emptyMessages[filters.status]}</p>
            ) : (
                <ul className="mt-6 divide-y divide-stone-200 overflow-hidden rounded-xl border border-stone-200 bg-white">
                    {tasks.data.map((task) => (
                        <TaskRow key={task.id} task={task} />
                    ))}
                </ul>
            )}

            {filters.status === 'completed' && tasks.total > 0 && (
                <p className="mt-3 text-xs text-stone-500">
                    完了から30日たったタスクは、毎日の定期処理で自動的に削除されます。
                </p>
            )}

            <Pagination paginator={tasks} />
        </AppLayout>
    );
}

function TaskRow({ task }: { task: Task }) {
    const done = task.completed_at !== null;
    const completionUrl = `/tasks/${task.id}/completion`;

    const toggle = () =>
        done
            ? router.delete(completionUrl, { preserveScroll: true })
            : router.post(completionUrl, {}, { preserveScroll: true });

    const destroy = () => {
        if (confirm(`「${task.title}」を削除します。元に戻せません。よろしいですか?`)) {
            router.delete(`/tasks/${task.id}`, { preserveScroll: true });
        }
    };

    return (
        <li className="group flex items-start gap-4 px-5 py-4 transition-colors hover:bg-stone-50">
            <input
                type="checkbox"
                checked={done}
                onChange={toggle}
                aria-label={done ? `「${task.title}」を未完了に戻す` : `「${task.title}」を完了にする`}
                className="mt-1 size-5 shrink-0 cursor-pointer accent-laravel"
            />

            <div className="min-w-0 flex-1">
                <p className={done ? 'text-stone-400 line-through' : 'font-medium text-stone-900'}>{task.title}</p>
                {task.notes && (
                    <p className="mt-1 line-clamp-2 text-sm whitespace-pre-line text-stone-500">{task.notes}</p>
                )}
            </div>

            <div className="flex shrink-0 gap-2 text-sm transition-opacity sm:opacity-0 sm:group-focus-within:opacity-100 sm:group-hover:opacity-100">
                <Link href={`/tasks/${task.id}/edit`} className="btn-ghost">
                    編集
                </Link>
                <button type="button" onClick={destroy} className="btn-ghost text-red-600">
                    削除
                </button>
            </div>
        </li>
    );
}
