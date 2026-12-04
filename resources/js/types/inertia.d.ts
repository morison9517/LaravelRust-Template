// 全ページに配られる情報(src/http/middleware/handle_inertia_requests.rs の share)の形。
// ★share に項目を足したら、ここにも同じ名前で足すこと(型が合わないと赤線が出る)。
import '@inertiajs/core';

export interface SharedUser {
    id: number;
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            user: SharedUser | null;
        };
        flashDataType: {
            toast?: string;
        };
    }
}
