<?php

use App\Http\Controllers\AnswerController;
use App\Http\Controllers\Api\StudyController;
use App\Http\Controllers\Api\SuggestionController;
use App\Http\Controllers\Api\TrialController;
use Illuminate\Support\Facades\Route;

Route::middleware(['auth:sanctum', 'ability:menubar', 'throttle:api'])->group(function () {
    Route::get('study', [StudyController::class, 'show']);
    Route::post('ask', [StudyController::class, 'ask']);
    Route::get('words', [StudyController::class, 'words']);
    Route::post('uses', [StudyController::class, 'detected']);
    Route::post('terms/{term}/answer', [AnswerController::class, 'answer']);
    Route::post('terms/{term}/practice', [AnswerController::class, 'practice']);
    Route::post('terms/{term}/steer', [StudyController::class, 'steered']);
    Route::post('terms/{term}/used', [StudyController::class, 'markUsed']);
    Route::get('candidates', [SuggestionController::class, 'candidates']);
    Route::post('terms/{term}/suggestions', [SuggestionController::class, 'store']);
    Route::post('terms/{term}/trial', TrialController::class);
});
