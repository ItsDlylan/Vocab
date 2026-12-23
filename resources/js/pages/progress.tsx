import { Meter } from '@/components/points-bar';
import AppLayout from '@/layouts/app-layout';
import { Head, Link } from '@inertiajs/react';

interface Rate {
    right: number;
    total: number;
}

interface Props {
    recall: (Rate & { label: string })[];
    /** Answers to a problem that word had never been shown with. */
    unseen: Rate;
    topics: { topic: string; learned: number; started: number; total: number }[];
    weeks: { week: string; unprompted: number; prompted: number }[];
    hardest: { id: number; term: string; topic: string | null; misses: number }[];
}

const shown = ({ right, total }: Rate) => (total === 0 ? 'No answers yet' : `${right} of ${total}`);
const weekOf = (day: string) => new Date(`${day}T12:00`).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
const cell = 'border-t py-2 pr-4 text-left font-normal tabular-nums';
const head = 'text-muted-foreground pb-2 pr-4 text-left text-sm font-normal';

export default function Progress({ recall, unseen, topics, weeks, hardest }: Props) {
    return (
        <AppLayout>
            <Head title="Progress" />
            <main className="max-w-2xl space-y-14 pt-6">
                <h1 className="font-serif text-4xl font-semibold tracking-tight">Progress</h1>

                <section>
                    <h2 className="text-lg font-medium">Words you recalled without help</h2>
                    <p className="text-muted-foreground mt-1">Only the first try counts, by how long it had been since you last saw the word.</p>
                    <table className="mt-4 w-full">
                        <thead>
                            <tr>
                                <th className={head}>Time since last seen</th>
                                <th className={head}>Recalled</th>
                            </tr>
                        </thead>
                        <tbody>
                            {recall.map((row) => (
                                <tr key={row.label}>
                                    <th className={cell}>{row.label}</th>
                                    <td className={cell}>{shown(row)}</td>
                                </tr>
                            ))}
                            <tr>
                                <th className={cell}>From a problem you hadn't seen before</th>
                                <td className={cell}>{shown(unseen)}</td>
                            </tr>
                        </tbody>
                    </table>
                </section>

                <section>
                    <h2 className="text-lg font-medium">Words found in your Claude Code prompts</h2>
                    <p className="text-muted-foreground mt-1">
                        "On your own" means Vocab hadn't shown you the word in the day before. Connect Claude Code in the menu bar app's Settings.
                    </p>
                    <table className="mt-4 w-full">
                        <thead>
                            <tr>
                                <th className={head}>Week of</th>
                                <th className={head}>On your own</th>
                                <th className={head}>After a reminder</th>
                            </tr>
                        </thead>
                        <tbody>
                            {weeks.map((row) => (
                                <tr key={row.week}>
                                    <th className={cell}>{weekOf(row.week)}</th>
                                    <td className={cell}>{row.unprompted}</td>
                                    <td className={cell}>{row.prompted}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </section>

                <section>
                    <h2 className="text-lg font-medium">Words learned by topic</h2>
                    <p className="text-muted-foreground mt-1">
                        A word is learned once you recall it after 14 days or more. Missing it later undoes that.
                    </p>
                    <ul className="mt-4">
                        {topics.map(({ topic, learned, started, total }) => (
                            <li key={topic} className="border-t py-3">
                                <p className="flex justify-between gap-4">
                                    <Link href={`/library?topic=${encodeURIComponent(topic)}`} className="underline underline-offset-4">
                                        {topic}
                                    </Link>
                                    <span className="tabular-nums">
                                        {learned} of {total} learned, {started} started
                                    </span>
                                </p>
                                <Meter value={learned} max={total} label={`Learned in ${topic}`} className="mt-2" />
                            </li>
                        ))}
                    </ul>
                </section>

                {hardest.length > 0 && (
                    <section>
                        <h2 className="text-lg font-medium">Words you miss most</h2>
                        <ul className="mt-4">
                            {hardest.map(({ id, term, misses }) => (
                                <li key={id} className="flex justify-between gap-4 border-t py-2">
                                    <span>{term}</span>
                                    <span className="tabular-nums">
                                        {misses} {misses === 1 ? 'miss' : 'misses'}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </main>
        </AppLayout>
    );
}
