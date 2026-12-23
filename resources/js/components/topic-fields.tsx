import InputError from '@/components/input-error';
import { Input } from '@/components/ui/input';

interface Fields {
    name: string;
    goal: string;
    covers: string;
}

interface Props {
    values: Fields;
    errors: Partial<Record<keyof Fields, string>>;
    onChange: (field: keyof Fields, value: string) => void;
}

const area = 'border-input bg-card focus-visible:outline-ring mt-1 w-full rounded-md border px-3 py-2 font-normal focus-visible:outline-2';

/** The title and description that words are generated from. */
export function TopicFields({ values, errors, onChange }: Props) {
    return (
        <>
            <label className="block text-sm font-medium">
                Title
                <Input required maxLength={120} className="bg-card mt-1" value={values.name} onChange={(e) => onChange('name', e.target.value)} />
                <InputError message={errors.name} className="mt-1" />
            </label>
            <label className="block text-sm font-medium">
                What you want to be able to ask for <span className="text-muted-foreground font-normal">(optional)</span>
                <textarea rows={2} maxLength={500} className={area} value={values.goal} onChange={(e) => onChange('goal', e.target.value)} />
                <InputError message={errors.goal} className="mt-1" />
            </label>
            <label className="block text-sm font-medium">
                What belongs, and what to leave out <span className="text-muted-foreground font-normal">(optional)</span>
                <textarea rows={3} maxLength={1000} className={area} value={values.covers} onChange={(e) => onChange('covers', e.target.value)} />
                <InputError message={errors.covers} className="mt-1" />
            </label>
        </>
    );
}
