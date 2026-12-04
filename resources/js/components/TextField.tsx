// 入力欄1つ分の部品(見出し + 入力欄 + エラー文)。フォームではこれを並べるだけ。
// error には <Form> が渡す errors.xxx をそのまま入れる(サーバーの文言がそのまま出る)。
import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function TextField({ label, name, error, ...input }: Props) {
    return (
        <label className="flex flex-col gap-1.5 text-sm">
            <span className="font-medium text-stone-700">{label}</span>
            <input name={name} aria-invalid={error ? true : undefined} className="field" {...input} />
            {error && <span className="text-red-600">{error}</span>}
        </label>
    );
}
