import { Link } from '@inertiajs/react';

import type { Paginator } from '../types/models';

// links の先頭と末尾は「前へ / 次へ」。サーバーのラベルは HTML 実体参照入りなので使わず、ここで日本語にする。
export default function Pagination({ paginator }: { paginator: Paginator<unknown> }) {
    if (paginator.last_page <= 1) return null;

    const last = paginator.links.length - 1;

    return (
        <nav aria-label="ページ" className="mt-6 flex flex-wrap items-center justify-center gap-1 text-sm">
            {paginator.links.map((link, index) => {
                const label = index === 0 ? '← 前へ' : index === last ? '次へ →' : link.label;

                if (!link.url) {
                    return (
                        <span key={index} className="px-3 py-1.5 text-stone-400">
                            {label}
                        </span>
                    );
                }

                return (
                    <Link
                        key={index}
                        href={link.url}
                        preserveScroll
                        aria-current={link.active ? 'page' : undefined}
                        className="rounded-md px-3 py-1.5 hover:bg-stone-100 aria-[current=page]:bg-stone-900 aria-[current=page]:text-white"
                    >
                        {label}
                    </Link>
                );
            })}
        </nav>
    );
}
