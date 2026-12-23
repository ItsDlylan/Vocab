<?php

use App\Services\Points;
use App\Services\TermInbox;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('terms', function (Blueprint $table) {
            $table->text('effect')->nullable(); // What the word gets a model to do differently.
            $table->json('trial')->nullable(); // The last head-to-head test on Claude.
        });
        Schema::table('users', fn (Blueprint $table) => $table->unsignedInteger('points')->default(0));

        foreach (TermInbox::deck('starter') as $item) {
            DB::table('terms')->where('origin', 'starter')->where('term', $item['term'])->update(['effect' => $item['effect']]);
        }

        // Credit what was done before points existed. Past misses weren't recorded, so this is the least it can be.
        foreach (DB::table('users')->pluck('id') as $id) {
            $terms = DB::table('terms')->where('user_id', $id);
            $uses = fn (string $kind) => DB::table('term_uses')->where('kind', $kind)->whereIn('term_id', (clone $terms)->select('id'))->count();
            $reviews = (clone $terms)->whereNotNull('reviewed_at')->pluck('level')->sum(fn ($level) => max(1, $level));
            DB::table('users')->where('id', $id)->update([
                'points' => $reviews * Points::REVIEW + $uses('practice') * Points::PRACTICE + $uses('real') * Points::REAL_USE,
            ]);
        }
    }

    public function down(): void
    {
        Schema::table('users', fn (Blueprint $table) => $table->dropColumn('points'));
        Schema::table('terms', fn (Blueprint $table) => $table->dropColumn(['effect', 'trial']));
    }
};
