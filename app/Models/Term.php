<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Str;

class Term extends Model
{
    public const INBOX = 'inbox';

    public const ACTIVE = 'active';

    public const SKIPPED = 'skipped';

    protected $guarded = [];

    protected $hidden = ['user_id', 'key'];

    protected function casts(): array
    {
        return [
            'level' => 'integer',
            'resume_level' => 'integer',
            'held_days' => 'integer',
            'common' => 'boolean',
            'situations' => 'array',
            'accept' => 'array',
            'also' => 'array',
            'due_at' => 'datetime',
            'introduced_at' => 'datetime',
            'reviewed_at' => 'datetime',
        ];
    }

    public static function keyFor(string $term): string
    {
        return Str::of($term)->squish()->lower()->limit(120, '')->toString();
    }

    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    public function uses(): HasMany
    {
        return $this->hasMany(TermUse::class);
    }

    public function reviews(): HasMany
    {
        return $this->hasMany(Review::class);
    }

    public function trials(): HasMany
    {
        return $this->hasMany(Trial::class);
    }

    public function suggestions(): HasMany
    {
        return $this->hasMany(Suggestion::class);
    }

    public function scopeActive(Builder $query): void
    {
        $query->where('status', self::ACTIVE);
    }

    /** Recalled unaided after a long enough gap, and not missed since. */
    public function scopeLearned(Builder $query): void
    {
        $query->where('held_days', '>=', config('vocab.learned_days'));
    }

    /** @return array<string, mixed> Everything to show once the word is out in the open. */
    public function reveal(): array
    {
        return [
            ...$this->only(['id', 'term', 'topic', 'category', 'definition', 'effect', 'picture', 'picture_note', 'weak_prompt', 'prompt', 'source_title', 'source_url', 'held_days']),
            'situation' => $this->situations[0] ?? null,
            'trial' => $this->trialSummary(),
        ];
    }

    /** @return array<string, mixed>|null All tests added up, so a rerun can't replace a result you didn't like. */
    public function trialSummary(): ?array
    {
        $trials = $this->trials->sortBy('id');
        if ($trials->isEmpty()) {
            return null;
        }
        $sums = collect(['tries', 'vague_hits', 'word_hits', 'plain_hits'])->mapWithKeys(fn ($field) => [$field => $trials->sum($field)]);

        return [...$sums, ...$trials->last()->only(['model', 'vague_reply', 'word_reply', 'plain_reply'])];
    }

    /** @return list<string> What to look for in real prompts. Loose one-word forms are left out: "seam" could mean anything. */
    public function phrases(): array
    {
        if ($this->common) {
            return [];
        }
        $stem = Str::of($this->term)->lower()->limit(6, '')->toString();

        return collect($this->accept)
            ->filter(fn (string $form) => preg_match('/[\s-]/', $form) || (! preg_match('/\s/', $this->term) && str_starts_with(Str::lower($form), $stem)))
            ->prepend($this->term)->values()->all();
    }
}
