// サーバーから props で届くデータの形。Rust のモデル(src/models/*.rs)のフィールド名と合わせる。
export interface Task {
    id: number;
    user_id: number;
    title: string;
    notes: string | null;
    completed_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    page?: number;
    active: boolean;
}

// Laravel の paginate(...) が返す形(ページ番号つきのページ分け)。
export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    from: number | null;
    to: number | null;
    total: number;
    links: PaginationLink[];
    prev_page_url: string | null;
    next_page_url: string | null;
}
