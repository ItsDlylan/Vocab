<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('terms', function (Blueprint $table) {
            $table->id();
            $table->foreignId('user_id')->constrained()->cascadeOnDelete();
            $table->string('term', 120);
            $table->string('key', 120); // Lowercased term, to catch duplicates.
            $table->string('topic', 120)->nullable();
            $table->string('category', 120)->nullable();
            $table->text('definition');
            $table->text('weak_prompt')->nullable();
            $table->text('prompt');
            $table->string('source_title')->nullable();
            $table->string('source_url', 2048)->nullable();
            $table->string('origin', 20); // starter, grok or import
            $table->string('status', 20); // inbox, active or skipped
            $table->unsignedTinyInteger('level')->nullable(); // Null until first studied.
            $table->timestamp('due_at')->nullable();
            $table->timestamp('introduced_at')->nullable();
            $table->timestamp('reviewed_at')->nullable();
            $table->timestamps();

            $table->unique(['user_id', 'key']);
            $table->index(['user_id', 'status', 'due_at']);
        });

        Schema::create('term_uses', function (Blueprint $table) {
            $table->id();
            $table->foreignId('term_id')->constrained()->cascadeOnDelete();
            $table->string('kind', 20); // practice or real
            $table->text('body')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('term_uses');
        Schema::dropIfExists('terms');
    }
};
