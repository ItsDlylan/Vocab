<?php

use App\Http\Controllers\AnswerController;
use App\Http\Controllers\LibraryController;
use App\Http\Controllers\TodayController;
use Illuminate\Support\Facades\Route;

Route::redirect('/', '/today')->name('home');

Route::middleware('auth')->group(function () {
    Route::get('today', [TodayController::class, 'show'])->name('today');
    Route::get('progress', [TodayController::class, 'progress'])->name('progress');
    Route::post('terms/{term}/answer', [AnswerController::class, 'answer'])->name('terms.answer');
    Route::post('terms/{term}/practice', [AnswerController::class, 'practice'])->name('terms.practice');
    Route::post('terms/{term}/used', [TodayController::class, 'markUsed'])->name('terms.used');

    Route::get('library', [LibraryController::class, 'index'])->name('library');
    Route::patch('topics', [LibraryController::class, 'renameTopic'])->name('topics.rename');
    Route::get('inbox', [LibraryController::class, 'inbox'])->name('inbox');
    Route::post('inbox', [LibraryController::class, 'import'])->name('inbox.import');
    Route::post('inbox/ask', [LibraryController::class, 'ask'])->name('inbox.ask');
    Route::patch('terms', [LibraryController::class, 'setStatus'])->name('terms.status');
    Route::delete('terms/{term}', [LibraryController::class, 'destroy'])->name('terms.destroy');
});

require __DIR__.'/settings.php';
require __DIR__.'/auth.php';
