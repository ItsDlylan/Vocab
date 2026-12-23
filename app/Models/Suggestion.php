<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** A place in one of the owner's projects where Claude found a use for a term. */
class Suggestion extends Model
{
    /** Found by the menu bar app's daily check. */
    public const DAILY = 'daily';

    /** Found because the owner asked. */
    public const ASKED = 'asked';

    protected $guarded = [];

    protected function casts(): array
    {
        return ['used_at' => 'datetime'];
    }

    public function term(): BelongsTo
    {
        return $this->belongsTo(Term::class);
    }
}
