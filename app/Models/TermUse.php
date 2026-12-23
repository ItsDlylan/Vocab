<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class TermUse extends Model
{
    /** A prompt written while studying. */
    public const PRACTICE = 'practice';

    /** A prompt written for a steering round, with how Claude's replies did. */
    public const STEER = 'steer';

    /** Used in real work. */
    public const REAL = 'real';

    /** Found by the Claude Code hook. */
    public const DETECTED = 'detected';

    /** The owner, or their Grok bot, said so. */
    public const REPORTED = 'reported';

    protected $guarded = [];

    protected function casts(): array
    {
        return ['unprompted' => 'boolean', 'outcome' => 'array'];
    }

    public function term(): BelongsTo
    {
        return $this->belongsTo(Term::class);
    }
}
