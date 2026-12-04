import { Form, Link } from '@inertiajs/react';

import type { Task } from '../types/models';
import TextField from './TextField';

interface Props {
    action: string;
    method: 'post' | 'put';
    task?: Task;
    submitLabel: string;
}

// 作成と編集で同じ部品を使う。違うのは送り先・メソッド・初期値だけ。
export default function TaskForm({ action, method, task, submitLabel }: Props) {
    return (
        <Form action={action} method={method} className="flex flex-col gap-5">
            {({ errors, processing }) => (
                <>
                    <TextField
                        label="タイトル"
                        name="title"
                        defaultValue={task?.title}
                        maxLength={255}
                        error={errors.title}
                        autoFocus
                        required
                    />

                    <label className="flex flex-col gap-1.5 text-sm">
                        <span className="font-medium text-stone-700">
                            メモ <span className="font-normal text-stone-500">(任意)</span>
                        </span>
                        <textarea
                            name="notes"
                            rows={5}
                            maxLength={2000}
                            defaultValue={task?.notes ?? ''}
                            aria-invalid={errors.notes ? true : undefined}
                            className="field"
                        />
                        {errors.notes && <span className="text-red-600">{errors.notes}</span>}
                    </label>

                    <div className="flex items-center gap-3">
                        <button type="submit" className="btn-primary" disabled={processing}>
                            {processing ? '保存中…' : submitLabel}
                        </button>
                        <Link href="/tasks" className="text-sm text-stone-600 hover:text-stone-900">
                            キャンセル
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}
