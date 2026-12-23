<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

/** One answer to a card. Never changed afterwards, so it can show what is sticking. */
class Review extends Model
{
    public const CORRECT = 'correct';

    /** Right, but only after a hint. */
    public const HINTED = 'hinted';

    /** Another word that fits too. Followed by a second try. */
    public const ALTERNATIVE = 'alternative';

    public const MISS = 'miss';

    protected $guarded = [];
}
