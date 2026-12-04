import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// ★Docker コンテナの中で動かすとき(compose.yml の vite)だけ、設定を3つ切り替える。
//   host: 外(自分のPC)から繋げるよう全ての窓口で待ち受ける
//   hmr.host: ブラウザには「localhost から取りに来て」と伝える
//   usePolling: Windowsのフォルダはファイル変更の通知がコンテナに届かないので、ポーリングにする
// ★番号は 5174(Laravel Go版の 5173 とぶつからないように)。
const inDocker = process.env.VITE_IN_DOCKER === 'true';
const port = Number(process.env.VITE_PORT ?? 5174);

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: [
            '**/*.md',
            '**/*.yml',
            '**/*.yaml',
            '**/*.toml',
            'resources/views/**',
            '.vscode/**',
            'docker/**',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // Rust のサーバーは HTTP で動く。
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: inDocker ? '0.0.0.0' : 'localhost',
        port,
        strictPort: true,
        hmr: inDocker ? { host: 'localhost', port } : undefined,
        // アプリは storage/ に、Cargo は target/ に書き込む。どちらも画面の変更ではない。
        watch: { ignored: ['**/storage/**', '**/target/**'], usePolling: inDocker, interval: 300 },
    },
});
