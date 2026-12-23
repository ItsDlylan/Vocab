<?php

namespace App\Mcp\Tools;

use App\Models\Term;
use App\Services\Study;
use Laravel\Mcp\Request;
use Laravel\Mcp\Response;
use Laravel\Mcp\Server\Attributes\Description;
use Laravel\Mcp\Server\Tool;
use Laravel\Mcp\Server\Tools\Annotations\IsReadOnly;

#[IsReadOnly]
#[Description('See which terms the owner has learned, is still learning, keeps missing, has not started or chose to skip, plus how often they use words for real and the topics their words are filed under.')]
class GetProgress extends Tool
{
    public function handle(Request $request, Study $study): Response
    {
        $terms = $request->user()->terms()->orderBy('key')->get();
        $active = $terms->where('status', Term::ACTIVE);
        $names = fn ($group) => $group->pluck('term')->values();
        $learned = config('vocab.learned_days');

        return Response::json([
            'days_used_in_last_30' => $study->usedDays($request->user()),
            'topics' => $terms->pluck('topic')->filter()->unique()->sort()->values(),
            'learned' => $names($active->filter(fn ($t) => $t->held_days >= $learned)),
            'learning' => $names($active->filter(fn ($t) => $t->level > 0 && $t->held_days < $learned)),
            'missed_last_time' => $names($active->filter(fn ($t) => $t->level === 0)),
            'not_started' => $names($active->whereNull('level')),
            'waiting_for_approval' => $names($terms->where('status', Term::INBOX)),
            'skipped' => $names($terms->where('status', Term::SKIPPED)),
        ]);
    }
}
