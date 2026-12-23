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
            'trial' => 'array',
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

    public function suggestions(): HasMany
    {
        return $this->hasMany(Suggestion::class);
    }

    public function scopeActive(Builder $query): void
    {
        $query->where('status', self::ACTIVE);
    }

    public function scopeLearned(Builder $query): void
    {
        $query->where('level', '>=', config('vocab.learned_level'));
    }
}
