import { CopyButton } from '@/components/copy-button';
import HeadingSmall from '@/components/heading-small';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { Head, router } from '@inertiajs/react';

type Kind = 'grok' | 'menubar';

interface Props {
    keys: { id: number; name: string; created_at: string; last_used_at: string | null }[];
    newKey: { kind: Kind; value: string } | null;
    mcpUrl: string;
    appUrl: string;
}

const date = (iso: string) => new Date(iso).toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });

export default function Connections({ keys, newKey, mcpUrl, appUrl }: Props) {
    const create = (kind: Kind) => router.post('/settings/connections', { kind }, { preserveScroll: true });

    return (
        <AppLayout>
            <Head title="Connections" />
            <SettingsLayout>
                <section className="space-y-4">
                    <HeadingSmall
                        title="Grok bot"
                        description="Lets the bot send lists to your inbox, see your progress and log words you used. It can't delete anything."
                    />
                    {newKey?.kind === 'grok' ? (
                        <NewKey
                            steps="In Grok Bot, open Connect apps, choose Add a custom connector and pick Remote HTTPS. Then fill in:"
                            fields={[
                                ['Server URL', mcpUrl],
                                ['HTTP header', `Authorization: Bearer ${newKey.value}`],
                            ]}
                        />
                    ) : (
                        <Button onClick={() => create('grok')}>Create a Grok key</Button>
                    )}
                </section>

                <section className="space-y-4">
                    <HeadingSmall title="Menu bar app" description="Shows the word of the moment on your Mac and lets you answer it there." />
                    {newKey?.kind === 'menubar' ? (
                        <NewKey
                            steps="Click Vocab in the menu bar and enter:"
                            fields={[
                                ['Address', appUrl],
                                ['Key', newKey.value],
                            ]}
                        />
                    ) : (
                        <Button onClick={() => create('menubar')}>Create a menu bar key</Button>
                    )}
                </section>

                {keys.length > 0 && (
                    <section>
                        <HeadingSmall title="Active keys" />
                        <ul className="mt-3">
                            {keys.map((key) => (
                                <li key={key.id} className="flex items-center justify-between gap-4 border-t py-3">
                                    <div>
                                        <p>{key.name}</p>
                                        <p className="text-muted-foreground text-sm">
                                            Created {date(key.created_at)},{' '}
                                            {key.last_used_at ? `last used ${date(key.last_used_at)}` : 'not used yet'}
                                        </p>
                                    </div>
                                    <Button
                                        size="sm"
                                        variant="ghost"
                                        aria-label={`Remove ${key.name} key`}
                                        onClick={() =>
                                            confirm(`Remove this ${key.name} key? Whatever uses it stops working.`) &&
                                            router.delete(`/settings/connections/${key.id}`, { preserveScroll: true })
                                        }
                                    >
                                        Remove
                                    </Button>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </SettingsLayout>
        </AppLayout>
    );
}

function NewKey({ steps, fields }: { steps: string; fields: [string, string][] }) {
    return (
        <div className="bg-card space-y-3 rounded-md border p-4">
            <p>{steps}</p>
            {fields.map(([label, value]) => (
                <div key={label}>
                    <p className="text-muted-foreground text-sm">{label}</p>
                    <div className="mt-1 flex items-start justify-between gap-3">
                        <code className="min-w-0 text-sm break-all">{value}</code>
                        <CopyButton text={value} />
                    </div>
                </div>
            ))}
            <p className="text-sm font-medium">Copy the key now. It won't be shown again.</p>
        </div>
    );
}
