<?php

use App\Http\Controllers\Api\StudyController;
use App\Http\Controllers\Api\SuggestionController;
use App\Http\Controllers\Api\TrialController;
use Illuminate\Support\Facades\Route;

Route::middleware(['auth:sanctum', 'ability:menubar', 'throttle:api'])->group(function () {
    Route::get('study', [StudyController::class, 'show']);
    Route::post('ask', [StudyController::class, 'ask']);
    Route::post('terms/{term}/review', [StudyController::class, 'review']);
    Route::post('terms/{term}/used', [StudyController::class, 'markUsed']);
    Route::get('candidates', [SuggestionController::class, 'candidates']);
    Route::post('terms/{term}/suggestions', [SuggestionController::class, 'store']);
    Route::post('terms/{term}/trial', TrialController::class);
});
