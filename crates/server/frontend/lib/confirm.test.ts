import { describe, expect, test } from 'vite-plus/test';
import { splitQuestion } from './confirm';

describe('splitQuestion', () => {
    test('titles the question and explains with the rest', () => {
        expect(splitQuestion('Delete this share for good? Its files can’t be recovered.')).toEqual({
            title: 'Delete this share for good?',
            details: 'Its files can’t be recovered.',
        });
    });

    test('keeps French spacing before the question mark', () => {
        expect(splitQuestion('Supprimer ce partage ? Ses fichiers sont perdus.')).toEqual({
            title: 'Supprimer ce partage ?',
            details: 'Ses fichiers sont perdus.',
        });
    });

    test('titles a message without a question mark whole', () => {
        expect(splitQuestion('Delete it.')).toEqual({ title: 'Delete it.', details: null });
        expect(splitQuestion('Delete it?')).toEqual({ title: 'Delete it?', details: null });
    });
});
