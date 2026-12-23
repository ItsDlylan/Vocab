<?php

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
            $table->json('situations')->nullable(); // Problems the word solves. The second is held back for the 14-day test.
            $table->json('accept')->nullable(); // Other ways to say it that count as right.
            $table->json('also')->nullable(); // Different words that fit the same problems.
            $table->boolean('common')->default(false); // An everyday word, so finding it in a prompt proves nothing.
            $table->unsignedSmallInteger('held_days')->default(0); // Longest gap survived since the last miss.
            $table->unsignedTinyInteger('resume_level')->nullable(); // Where to pick up after relearning.
            $table->dropColumn('trial');
        });

        Schema::create('reviews', function (Blueprint $table) {
            $table->id();
            $table->foreignId('term_id')->constrained()->cascadeOnDelete();
            $table->string('cue', 20); // situation, vague, held or meaning
            $table->string('answer', 200)->nullable();
            $table->string('result', 20); // correct, hinted, alternative or miss
            $table->unsignedTinyInteger('level')->nullable(); // Before the answer; null on first sight.
            $table->unsignedInteger('gap_minutes')->nullable(); // Since the last review.
            $table->timestamps();
            $table->index(['term_id', 'created_at']);
        });

        Schema::table('term_uses', function (Blueprint $table) {
            $table->string('source', 20)->default('reported'); // detected or reported
            $table->boolean('unprompted')->default(false); // Detected, with no reminder from Vocab in the day before.
            $table->json('outcome')->nullable(); // For a steering round.
        });

        Schema::create('trials', function (Blueprint $table) {
            $table->id();
            $table->foreignId('term_id')->constrained()->cascadeOnDelete();
            $table->string('model', 60);
            $table->unsignedTinyInteger('tries');
            foreach (['vague', 'word', 'plain'] as $arm) {
                $table->unsignedTinyInteger("{$arm}_hits");
                $table->text("{$arm}_reply");
            }
            $table->timestamps();
        });

        foreach ([...TermInbox::deck('starter'), ...TermInbox::deck('creative')] as $item) {
            DB::table('terms')->whereIn('origin', ['starter', 'deck'])->where('term', $item['term'])->update([
                'situations' => json_encode($item['situations']),
                'accept' => json_encode($item['accept']),
                'also' => json_encode($item['also']),
                'common' => $item['common'] ?? false,
            ]);
        }
    }

    public function down(): void
    {
        Schema::dropIfExists('trials');
        Schema::dropIfExists('reviews');
        Schema::table('term_uses', fn (Blueprint $table) => $table->dropColumn(['source', 'unprompted', 'outcome']));
        Schema::table('terms', function (Blueprint $table) {
            $table->dropColumn(['situations', 'accept', 'also', 'common', 'held_days', 'resume_level']);
            $table->json('trial')->nullable();
        });
    }
};
