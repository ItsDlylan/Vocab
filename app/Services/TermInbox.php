<?php

namespace App\Services;

use App\Models\Term;
use App\Models\User;
use App\Rules\Drawing;
use Illuminate\Support\Str;

/** Adds terms to someone's collection, skipping ones they already have. */
class TermInbox
{
    /**
     * Validation for one incoming term, shared by the web import and the MCP tool.
     *
     * @return array<string, list<mixed>>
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
            "{$prefix}picture" => ['nullable', new Drawing],
            "{$prefix}picture_note" => ['nullable', 'string', 'max:300'],
            "{$prefix}prompt" => ['required', 'string', 'max:2000'],
            "{$prefix}weak_prompt" => ['nullable', 'string', 'max:2000'],
            "{$prefix}category" => ['nullable', 'string', 'max:120'],
            "{$prefix}source_title" => ['nullable', 'string', 'max:255'],
            "{$prefix}source_url" => ['nullable', 'url:http,https', 'max:2048'],
        ];
    }

    /**
     * @param  array<int, array<string, mixed>>  $items
     * @return array{added: list<string>, duplicates: list<string>, pictures_added: list<string>}
     */
    public function add(User $user, array $items, ?string $topic, string $origin, string $status = Term::INBOX): array
    {
        $added = $duplicates = $pictures_added = [];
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
                'picture' => $item['picture'] ?? null,
                'picture_note' => $item['picture_note'] ?? null,
                'weak_prompt' => $item['weak_prompt'] ?? null,
                'prompt' => $item['prompt'],
                'source_title' => $item['source_title'] ?? null,
                'source_url' => $item['source_url'] ?? null,
                'origin' => $origin,
                'status' => $status,
            ]);
            $term->wasRecentlyCreated ? $added[] = $name : $duplicates[] = $name;
            // Sending a known word again can add its missing picture, and changes nothing else.
            if ($term->picture === null && isset($item['picture'])) {
                $term->update(['picture' => $item['picture'], 'picture_note' => $item['picture_note'] ?? null]);
                $pictures_added[] = $name;
            }
        }

        return compact('added', 'duplicates', 'pictures_added');
    }

    /** @return list<array<string, string>> */
    public static function deck(string $name): array
    {
        $items = json_decode(file_get_contents(database_path('data/'.basename($name).'.json')), true, flags: JSON_THROW_ON_ERROR);

        return array_map(function (array $item) {
            $drawing = database_path('data/pictures/'.Str::slug($item['term']).'.svg');

            return is_file($drawing) ? [...$item, 'picture' => file_get_contents($drawing)] : $item;
        }, $items);
    }

    public function addStarterDeck(User $user): void
    {
        $this->add($user, self::deck('starter'), null, 'starter', Term::ACTIVE);
    }
}
