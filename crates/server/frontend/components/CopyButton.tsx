import { Button } from '@fluxui-dev/react';
import { CheckIcon, ClipboardDocumentIcon } from '@fluxui-dev/react/icons';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';

export function CopyButton({
    text,
    label,
    variant,
    size,
}: {
    text: string;
    label: string;
    variant?: 'primary' | 'ghost';
    size?: 'sm';
}) {
    const { t } = useTranslation();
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
            size={size}
            icon={result === 'copied' ? CheckIcon : ClipboardDocumentIcon}
            onClick={copy}
            aria-live="polite"
        >
            {result === 'copied' ? t('copy.copied') : result === 'failed' ? t('copy.failed') : label}
        </Button>
    );
}
