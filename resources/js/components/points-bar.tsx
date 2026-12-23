import { type Snapshot } from '@/lib/study';

/** Words that have stuck, then points and real use. */
export function Score({ learned, total, points, used_days }: Pick<Snapshot, 'learned' | 'total' | 'points' | 'used_days'>) {
    return (
        <section>
            <p className="font-serif text-3xl font-semibold">
                {learned} of {total}
            </p>
            <p className="text-muted-foreground mt-1">words recalled after 14 days or more</p>
            <Meter value={learned} max={total} label="Words learned" className="mt-3" />
            <p className="mt-4">{points} points</p>
            <p className="text-muted-foreground mt-1">
                {used_days === 0 ? 'No words used in real work in the last 30 days' : `Used words in real work on ${used_days} of the last 30 days`}
            </p>
        </section>
    );
}

export function Meter({ value, max, label, className = '' }: { value: number; max: number; label: string; className?: string }) {
    return (
        <span
            role="progressbar"
            aria-label={label}
            aria-valuenow={value}
            aria-valuemax={max}
            className={`bg-border block h-1.5 overflow-hidden rounded-full ${className}`}
        >
            <span className="bg-marker block h-full rounded-full" style={{ width: `${max ? (100 * value) / max : 0}%` }} />
        </span>
    );
}
