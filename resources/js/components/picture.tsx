import { drawingUrl } from '@/lib/study';

/** What to see in your head when you think of the word. */
export function Picture({ term, picture, note }: { term: string; picture: string | null; note: string | null }) {
    if (!picture) return null;

    return (
        <figure className="max-w-lg">
            <img src={drawingUrl(picture)} alt={`Drawing of ${term}`} className="w-full rounded-lg" />
            {note && <figcaption className="mt-2">{note}</figcaption>}
        </figure>
    );
}
