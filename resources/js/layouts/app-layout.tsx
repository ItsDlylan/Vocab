import { cn } from '@/lib/utils';
import { type BreadcrumbItem, type SharedData } from '@/types';
import { Link, usePage } from '@inertiajs/react';

interface AppLayoutProps {
    children: React.ReactNode;
    breadcrumbs?: BreadcrumbItem[];
}

export default function AppLayout({ children }: AppLayoutProps) {
    const page = usePage<SharedData>();
    const links = [
        { title: 'Today', url: '/today' },
        { title: 'Library', url: '/library' },
        { title: 'Progress', url: '/progress' },
        { title: 'Inbox', url: '/inbox', count: page.props.inboxCount },
        { title: 'Settings', url: '/settings/connections', match: '/settings' },
    ];

    return (
        <div className="mx-auto min-h-dvh max-w-5xl px-4 pb-16 sm:px-6">
            <nav aria-label="Main" className="flex h-16 items-center gap-5 text-sm sm:gap-7">
                {links.map(({ title, url, count, match }) => {
                    const current = page.url.startsWith(match ?? url);
                    return (
                        <Link
                            key={url}
                            href={url}
                            aria-current={current ? 'page' : undefined}
                            className={cn(
                                'rounded-sm py-1 underline-offset-8',
                                current ? 'decoration-marker font-medium underline decoration-2' : 'text-muted-foreground hover:text-foreground',
                            )}
                        >
                            {title}
                            {!!count && <span className="text-muted-foreground tabular-nums"> {count}</span>}
                        </Link>
                    );
                })}
                <Link href="/logout" method="post" as="button" className="text-muted-foreground hover:text-foreground ml-auto cursor-pointer">
                    Log out
                </Link>
            </nav>
            {children}
        </div>
    );
}
