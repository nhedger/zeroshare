import { Button } from '@fluxui-dev/react';
import { CheckIcon, ClipboardDocumentIcon } from '@fluxui-dev/react/icons';
import { useEffect, useState } from 'react';

export function CopyButton({ text, label, variant }: { text: string; label: string; variant?: 'primary' }) {
    const [result, setResult] = useState<'copied' | 'failed' | null>(null);
    useEffect(() => {
        const timer = setTimeout(() => setResult(null), 2000);
        return () => clearTimeout(timer);
    }, [result]);

    const copy = () => {
        navigator.clipboard.writeText(text).then(
            () => setResult('copied'),
            () => setResult('failed'),
        );
    };

    return (
        <Button
            variant={variant}
            icon={result === 'copied' ? CheckIcon : ClipboardDocumentIcon}
            onClick={copy}
            aria-live="polite"
        >
            {result === 'copied' ? 'Copied' : result === 'failed' ? 'Couldn’t copy' : label}
        </Button>
    );
}
