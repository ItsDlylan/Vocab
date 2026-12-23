import { useEffect, useRef, useState } from "react";
import { type Points, days } from "../../resources/js/lib/study";

/** Level, streak and progress to the next level. Shows what you just earned for a moment. */
export function PointsBar({ points, streak }: { points: Points; streak: number }) {
  const before = useRef(points);
  const [news, setNews] = useState("");

  useEffect(() => {
    const { total, level } = before.current;
    before.current = points;
    if (points.total <= total) return;
    setNews(points.level > level ? `Level ${points.level} reached` : `+${points.total - total} points`);
    const timer = setTimeout(() => setNews(""), 2500);
    return () => clearTimeout(timer);
  }, [points.total]);

  return (
    <div className="points" title={`${points.into} of ${points.needed} points to level ${points.level + 1}`}>
      <span className="count" role="status">
        {news ? <b className="earned">{news}</b> : `Level ${points.level}, ${days(streak)} in a row`}
      </span>
      <progress aria-label={`Progress to level ${points.level + 1}`} max={points.needed} value={points.into} />
    </div>
  );
}
