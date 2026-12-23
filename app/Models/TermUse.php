<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class TermUse extends Model
{
    public const PRACTICE = 'practice';

    public const REAL = 'real';

    protected $guarded = [];

    public function term(): BelongsTo
    {
        return $this->belongsTo(Term::class);
    }
}
