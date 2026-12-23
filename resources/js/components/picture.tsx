import { pictureUrl, type Word } from '@/lib/study';

/** What to see in your head when you think of the word. */
export function Picture({ word }: { word: Pick<Word, 'term' | 'image' | 'picture' | 'picture_note'> }) {
    const url = pictureUrl(word);
    if (!url) return null;

    return (
        <figure className="max-w-lg">
            <img src={url} alt={`Picture of ${word.term}`} className="w-full rounded-lg" />
            {word.picture_note && <figcaption className="mt-2">{word.picture_note}</figcaption>}
        </figure>
    );
}
