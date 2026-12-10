import { Button, Heading, Modal, Text } from '@fluxui-dev/react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { type Asked, setAsker, splitQuestion } from '../lib/confirm';

/** The modal that `confirmAction` opens, which the layout puts on every page. */
export function ConfirmModal() {
    const { t } = useTranslation();
    const [question, setQuestion] = useState<Asked | null>(null);
    const [open, setOpen] = useState(false);
    const answered = useRef(true);

    useEffect(() => {
        setAsker((asked) => {
            answered.current = false;
            setQuestion(asked);
            setOpen(true);
        });
        return () => setAsker(null);
    }, []);

    const answer = (confirmed: boolean) => {
        // Closing by the backdrop or Escape also reports a change, after a button may have answered.
        if (!answered.current) {
            answered.current = true;
            question?.answer(confirmed);
        }
        setOpen(false);
    };

    // The question stays after closing, so the modal doesn't empty while it fades out.
    const { title, details } = splitQuestion(question?.message ?? '');

    return (
        <Modal open={open} onOpenChange={(isOpen) => !isOpen && answer(false)} className="w-full max-w-md">
            <div className="space-y-6">
                <div className="space-y-2 pr-6">
                    <Heading level={2} size="lg">
                        {title}
                    </Heading>
                    {details && <Text>{details}</Text>}
                </div>
                <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
                    <Button variant="ghost" onClick={() => answer(false)}>
                        {t('common.cancel')}
                    </Button>
                    <Button variant={question?.danger ? 'danger' : 'primary'} onClick={() => answer(true)}>
                        {question?.action}
                    </Button>
                </div>
            </div>
        </Modal>
    );
}
