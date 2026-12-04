// タスクの編集(GET /tasks/{id}/edit → PUT /tasks/{id})。ハンドラは src/http/handlers/tasks.rs の edit / update。
import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';
import type { Task } from '../../types/models';

export default function Edit({ task }: { task: Task }) {
    return (
        <AppLayout title="タスクを編集">
            <div className="card mx-auto max-w-2xl">
                <h1 className="mb-6 text-2xl font-semibold">タスクを編集</h1>
                <TaskForm action={`/tasks/${task.id}`} method="put" task={task} submitLabel="保存する" />
            </div>
        </AppLayout>
    );
}
