import 'react';

declare module 'react' {
    interface InputHTMLAttributes<T> {
        webkitdirectory?: '';
    }
}

declare global {
    /** Only workers have this, so TypeScript's DOM library leaves it out. */
    interface FileSystemSyncAccessHandle {
        write(bytes: AllowSharedBufferSource, options?: { at?: number }): number;
        flush(): void;
        close(): void;
    }

    interface FileSystemFileHandle {
        createSyncAccessHandle(): Promise<FileSystemSyncAccessHandle>;
    }
}
