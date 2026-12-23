<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** A list you asked the Grok bot for. */
class WordRequest extends Model
{
    /** After this long without an answer, stop waiting and let the owner ask again. */
    public const PATIENCE_MINUTES = 15;

    protected $guarded = [];

    protected function casts(): array
    {
        return ['answered_at' => 'datetime'];
    }

    public function scopeWaiting(Builder $query): void
    {
        $query->whereNull('answered_at')->where('created_at', '>', now()->subMinutes(self::PATIENCE_MINUTES));
    }

    public function state(): string
    {
        return match (true) {
            $this->answered_at !== null => 'answered',
            $this->created_at->lte(now()->subMinutes(self::PATIENCE_MINUTES)) => 'late',
            default => 'waiting',
        };
    }
}
