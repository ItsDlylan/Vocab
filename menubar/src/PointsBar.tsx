import type { Snapshot } from "../../resources/js/lib/study";

/** Words that have stuck, out of all of them, and points. */
export function PointsBar({ learned, total, points }: Pick<Snapshot, "learned" | "total" | "points">) {
  return (
    <div className="points" title="A word is learned once you recall it after 14 days or more">
      <span className="count">
        {learned} of {total} learned, {points} points
      </span>
      <progress aria-label="Words learned" max={total || 1} value={learned} />
    </div>
  );
}
