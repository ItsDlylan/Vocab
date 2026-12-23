import { Button } from '@/components/ui/button';
import { useState } from 'react';

export function CopyButton({ text, label = 'Copy' }: { text: string; label?: string }) {
    const [state, setState] = useState('');

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(text);
            setState('Copied');
        } catch {
            setState("Couldn't copy");
        }
        setTimeout(() => setState(''), 1500);
    };

    return (
        <Button type="button" variant="secondary" size="sm" onClick={copy} aria-live="polite">
            {state || label}
        </Button>
    );
}
