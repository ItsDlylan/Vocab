<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('users', function (Blueprint $table) {
            // Text, because both are stored encrypted.
            $table->text('grok_webhook_url')->nullable();
            $table->text('grok_webhook_key')->nullable();
        });

        Schema::create('word_requests', function (Blueprint $table) {
            $table->id();
            $table->foreignId('user_id')->constrained()->cascadeOnDelete();
            $table->string('topic', 120)->nullable(); // Null lets Grok choose.
            $table->unsignedTinyInteger('count');
            $table->unsignedInteger('added')->nullable();
            $table->timestamp('answered_at')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('word_requests');
        Schema::table('users', fn (Blueprint $table) => $table->dropColumn(['grok_webhook_url', 'grok_webhook_key']));
    }
};
