import { type Points } from '@/lib/study';
import { useEffect, useRef, useState } from 'react';

/** Progress to the next level. Shows what you just earned for a moment. */
export function PointsBar({ points }: { points: Points }) {
    const before = useRef(points);
    const [news, setNews] = useState('');

    useEffect(() => {
        const { total, level } = before.current;
        before.current = points;
        if (points.total <= total) return;
        setNews(points.level > level ? `Level ${points.level} reached` : `+${points.total - total} points`);
        const timer = setTimeout(() => setNews(''), 2500);
        return () => clearTimeout(timer);
    }, [points]);

    return (
        <section>
            <p className="flex items-baseline justify-between gap-3">
                <span className="font-serif text-3xl font-semibold">Level {points.level}</span>
                <span role="status">
                    {news && <b className="bg-marker text-marker-foreground animate-in fade-in zoom-in-75 rounded-sm px-1.5 py-0.5">{news}</b>}
                </span>
            </p>
            <Meter value={points.into} max={points.needed} label={`Progress to level ${points.level + 1}`} className="mt-2" />
            <p className="text-muted-foreground mt-1.5">
                {points.needed - points.into} points to level {points.level + 1}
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
            <span className="bg-marker block h-full rounded-full transition-[width] duration-500" style={{ width: `${(100 * value) / max}%` }} />
        </span>
    );
}
