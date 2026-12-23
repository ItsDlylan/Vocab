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
            $table->text('picture')->nullable(); // An SVG drawing, only ever shown through an <img> tag.
            $table->string('picture_note', 300)->nullable();
        });

        foreach ([...TermInbox::deck('starter'), ...TermInbox::deck('creative')] as $item) {
            if (isset($item['picture'])) {
                DB::table('terms')->whereIn('origin', ['starter', 'deck'])->where('term', $item['term'])
                    ->update(['picture' => $item['picture'], 'picture_note' => $item['picture_note']]);
            }
        }
    }

    public function down(): void
    {
        Schema::table('terms', fn (Blueprint $table) => $table->dropColumn(['picture', 'picture_note']));
    }
};
