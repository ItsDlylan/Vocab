<?php

namespace App\Services;

use App\Models\Term;
use App\Models\User;
use Illuminate\Support\Str;

/** Adds terms to someone's collection, skipping ones they already have. */
class TermInbox
{
    /**
     * Validation for one incoming term, shared by the web import and the MCP tool.
     *
     * @return array<string, list<string>>
     */
    public static function rules(string $prefix = 'terms.*.'): array
    {
        return [
            "{$prefix}term" => ['required', 'string', 'max:120'],
            "{$prefix}definition" => ['required', 'string', 'max:2000'],
            "{$prefix}effect" => ['nullable', 'string', 'max:1000'],
            "{$prefix}situations" => ['nullable', 'array', 'max:2'],
            "{$prefix}situations.*" => ['string', 'max:500'],
            "{$prefix}accept" => ['nullable', 'array', 'max:10'],
            "{$prefix}accept.*" => ['string', 'max:120'],
            "{$prefix}also" => ['nullable', 'array', 'max:10'],
            "{$prefix}also.*" => ['string', 'max:120'],
            "{$prefix}prompt" => ['required', 'string', 'max:2000'],
            "{$prefix}weak_prompt" => ['nullable', 'string', 'max:2000'],
            "{$prefix}category" => ['nullable', 'string', 'max:120'],
            "{$prefix}source_title" => ['nullable', 'string', 'max:255'],
            "{$prefix}source_url" => ['nullable', 'url:http,https', 'max:2048'],
        ];
    }

    /**
     * @param  array<int, array<string, mixed>>  $items
     * @return array{added: list<string>, duplicates: list<string>}
     */
    public function add(User $user, array $items, ?string $topic, string $origin, string $status = Term::INBOX): array
    {
        $added = $duplicates = [];
        // "website ui" joins "Website UI" instead of starting a second topic.
        $topics = $user->terms()->whereNotNull('topic')->distinct()->pluck('topic')->keyBy(fn ($t) => Str::lower($t));
        $file = fn (?string $name) => $name === null ? null : $topics[Str::lower(Str::squish($name))] ?? Str::squish($name);

        foreach ($items as $item) {
            $name = Str::squish($item['term']);
            $term = $user->terms()->firstOrCreate(['key' => Term::keyFor($name)], [
                'term' => $name,
                'topic' => $file($item['topic'] ?? $topic),
                'category' => $item['category'] ?? null,
                'definition' => $item['definition'],
                'effect' => $item['effect'] ?? null,
                'situations' => $item['situations'] ?? null,
                'accept' => $item['accept'] ?? null,
                'also' => $item['also'] ?? null,
                'common' => $item['common'] ?? false,
                'weak_prompt' => $item['weak_prompt'] ?? null,
                'prompt' => $item['prompt'],
                'source_title' => $item['source_title'] ?? null,
                'source_url' => $item['source_url'] ?? null,
                'origin' => $origin,
                'status' => $status,
            ]);
            $term->wasRecentlyCreated ? $added[] = $name : $duplicates[] = $name;
        }

        return compact('added', 'duplicates');
    }

    /** @return list<array<string, string>> */
    public static function deck(string $name): array
    {
        return json_decode(file_get_contents(database_path('data/'.basename($name).'.json')), true, flags: JSON_THROW_ON_ERROR);
    }

    public function addStarterDeck(User $user): void
    {
        $this->add($user, self::deck('starter'), null, 'starter', Term::ACTIVE);
    }
}
