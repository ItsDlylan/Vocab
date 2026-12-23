<?php

use App\Models\User;
use App\Services\TermInbox;
use Illuminate\Support\Facades\Artisan;

Artisan::command('vocab:add {deck}', function (TermInbox $inbox, string $deck) {
    $user = User::sole();
    $result = $inbox->add($user, TermInbox::deck($deck), null, 'deck');
    $this->info(count($result['added']).' added to the inbox, '.count($result['duplicates']).' already in the collection.');
})->purpose('Send a deck from database/data to the inbox, such as "creative"');
