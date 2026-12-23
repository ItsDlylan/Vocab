<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

/** The starter deck used to be one topic. Split it by the kind of work each word is for. */
return new class extends Migration
{
    private const TOPICS = [
        'Website UI' => ['Interface'],
        'Game design' => ['Game feel'],
        'Coding' => ['Architecture', 'Behavior', 'Change', 'Concurrency', 'Correctness', 'Debugging', 'Performance', 'Resilience', 'Risk'],
    ];

    public function up(): void
    {
        foreach (self::TOPICS as $topic => $categories) {
            DB::table('terms')->where(['origin' => 'starter', 'topic' => 'Directing agents'])->whereIn('category', $categories)->update(['topic' => $topic]);
        }
    }

    public function down(): void
    {
        DB::table('terms')->where('origin', 'starter')->whereIn('topic', array_keys(self::TOPICS))->update(['topic' => 'Directing agents']);
    }
};
