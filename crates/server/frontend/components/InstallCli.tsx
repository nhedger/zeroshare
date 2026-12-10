import { Button, Heading, Modal, Radio, Text } from '@fluxui-dev/react';
import { CheckIcon, ClipboardDocumentIcon, CommandLineIcon, SparklesIcon } from '@fluxui-dev/react/icons';
import { type ReactNode, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useShared } from '../lib/shared';
import { CopyButton } from './CopyButton';

type Platform = 'unix' | 'windows' | 'agent';

/** A button that explains how to install the command-line client and point it at this server. */
export function InstallCli() {
    const { t } = useTranslation();
    const { accounts } = useShared();
    const [platform, setPlatform] = useState<Platform>('agent');
    const origin = window.location.origin;

    return (
        <Modal
            className="w-full max-w-lg rounded-2xl! [corner-shape:squircle]"
            trigger={
                <Button
                    variant="primary"
                    color="zinc"
                    size="sm"
                    icon={CommandLineIcon}
                    className="rounded-xl! [corner-shape:squircle] max-sm:hidden"
                >
                    {t('cli.button')}
                </Button>
            }
        >
            <div className="space-y-6">
                <div>
                    <Heading size="lg">{t('cli.title')}</Heading>
                    <Text className="mt-2">{t('cli.intro')}</Text>
                </div>
                <div>
                    <Radio.Group
                        variant="segmented"
                        size="sm"
                        aria-label={t('cli.platform')}
                        value={platform}
                        onValueChange={(value) => setPlatform(value as Platform)}
                    >
                        <Radio value="agent" label={t('cli.agent')} icon={SparklesIcon} />
                        <Radio value="unix" label={t('cli.unix')} />
                        <Radio value="windows" label="Windows" />
                    </Radio.Group>
                </div>
                {platform === 'agent' ? (
                    <div>
                        <Text>{t('cli.agentIntro')}</Text>
                        <pre className="mt-3 max-h-56 overflow-y-auto rounded-xl [corner-shape:squircle] bg-zinc-900 p-3 font-mono text-[13px] whitespace-pre-wrap text-zinc-100 dark:bg-zinc-950">
                            {agentPrompt(origin, accounts)}
                        </pre>
                        <div className="mt-3">
                            <CopyButton
                                text={agentPrompt(origin, accounts)}
                                label={t('cli.copyPrompt')}
                                variant="primary"
                            />
                        </div>
                    </div>
                ) : (
                    <Steps>
                        <CommandStep
                            title={t('cli.install')}
                            command={
                                platform === 'windows'
                                    ? `irm ${origin}/install | iex`
                                    : `curl -fsSL ${origin}/install | sh`
                            }
                        />
                        {accounts ? (
                            <CommandStep
                                title={t('cli.login')}
                                command={`zs login --server ${origin}`}
                                note={t('cli.loginNote')}
                            />
                        ) : (
                            <CommandStep
                                title={t('cli.server')}
                                command={
                                    platform === 'windows'
                                        ? `$env:ZEROSHARE_SERVER = "${origin}"`
                                        : `export ZEROSHARE_SERVER=${origin}`
                                }
                            />
                        )}
                        <CommandStep title={t('cli.send')} command="zs send report.pdf" />
                        <CommandStep title={t('cli.get')} command="zs get <link>" />
                    </Steps>
                )}
            </div>
        </Modal>
    );
}

/** Instructions for a coding agent, in English, which agents follow best; they answer in the user's language. */
function agentPrompt(origin: string, accounts: boolean): string {
    const steps = [
        `Install it. On macOS or Linux, run \`curl -fsSL ${origin}/install | sh\`. On Windows, run \`irm ${origin}/install | iex\` in PowerShell.`,
        "Make sure `zs` is on my PATH. If the installer says its folder isn't, add it to my shell's profile.",
        accounts
            ? `Run \`zs login --server ${origin}\`. It prints a code and opens my browser. Tell me to check that the code matches and approve it there, then wait for it to finish: it saves the server and a token, so nothing else needs setting up. Never ask me for a token or password.`
            : `Set the environment variable ZEROSHARE_SERVER to ${origin} for good: in my shell's profile on macOS or Linux, or with \`setx ZEROSHARE_SERVER ${origin}\` on Windows.`,
        'Check that `zs --version` works in a new shell.',
    ];

    return [
        `Install the zeroshare command-line client, \`zs\`, on this computer and set it up to use ${origin}.`,
        '',
        ...steps.map((step, index) => `${index + 1}. ${step}`),
        '',
        'Then show me how to send a file with `zs send <path>` and download one with `zs get <link>`.',
    ].join('\n');
}

function CommandStep({ title, command, note }: { title: string; command: string; note?: string }) {
    return (
        <Step title={title}>
            <Command text={command} />
            {note && (
                <Text size="sm" className="mt-1.5">
                    {note}
                </Text>
            )}
        </Step>
    );
}

function Command({ text }: { text: string }) {
    const { t } = useTranslation();
    const [copied, setCopied] = useState(false);
    useEffect(() => {
        const timer = setTimeout(() => setCopied(false), 2000);
        return () => clearTimeout(timer);
    }, [copied]);

    return (
        <div className="mt-2 flex items-center gap-2 rounded-xl [corner-shape:squircle] bg-zinc-900 py-1 pr-1 pl-3 dark:bg-zinc-950">
            <code className="min-w-0 flex-1 overflow-x-auto py-1.5 font-mono text-[13px] whitespace-nowrap text-zinc-100 select-all">
                {text}
            </code>
            <Button
                size="sm"
                variant="ghost"
                square
                icon={copied ? CheckIcon : ClipboardDocumentIcon}
                aria-label={copied ? t('copy.copied') : t('cli.copy')}
                className="text-zinc-400 hover:bg-white/10 hover:text-white"
                onClick={() => navigator.clipboard.writeText(text).then(() => setCopied(true))}
            />
        </div>
    );
}

/** Numbered steps joined by a line, for instructions to follow in order. */
function Steps({ children }: { children: ReactNode }) {
    return <ol className="[counter-reset:step]">{children}</ol>;
}

function Step({ title, children }: { title: string; children?: ReactNode }) {
    return (
        <li className="group flex gap-3 [counter-increment:step]">
            <div aria-hidden className="flex flex-col items-center">
                <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-zinc-900 text-xs font-semibold text-white tabular-nums before:content-[counter(step)] dark:bg-white dark:text-zinc-900" />
                <span className="my-1.5 w-px flex-1 bg-zinc-200 group-last:hidden dark:bg-zinc-700" />
            </div>
            <div className="min-w-0 flex-1 pb-6 group-last:pb-0">
                <Text variant="strong" className="leading-6">
                    {title}
                </Text>
                {children}
            </div>
        </li>
    );
}
