import { Opener } from '../wasm/zeroshare_wasm';
import { i18next } from '../i18n';
import { createReport, showShare } from '../lib/api';
import type { AbuseReportDraft, Report } from './messages';

/** Files a report, after checking that its link opens the share: admins only act on what they can see. */
export async function send(draft: AbuseReportDraft, report: (report: Report) => void, signal: AbortSignal) {
    const share = new Opener(draft.fragment, draft.passphrase ?? undefined);
    try {
        await showShare(draft.shareId, share.accessToken(), signal);
    } catch (error) {
        signal.throwIfAborted();
        throw new Error(i18next.t('report.doesntOpen'), { cause: error });
    }

    await createReport(
        {
            share: draft.shareId,
            category: draft.category,
            link: draft.link,
            passphrase: draft.passphrase,
            description: draft.description,
            email: draft.email,
            ...(draft.claim && {
                claimant_role: draft.claim.role,
                rights_holder: draft.claim.rightsHolder,
                work: draft.claim.work,
                declaration: true,
            }),
        },
        signal,
    );

    report({ type: 'abuse-report-sent' });
}
