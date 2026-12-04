// タスクの追加(GET /tasks/create → POST /tasks)。ハンドラは src/http/handlers/tasks.rs の create / store。
import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="タスクを追加">
            <div className="card mx-auto max-w-2xl">
                <h1 className="mb-6 text-2xl font-semibold">タスクを追加</h1>
                <TaskForm action="/tasks" method="post" submitLabel="追加する" />
            </div>
        </AppLayout>
    );
}
