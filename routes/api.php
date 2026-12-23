<?php

use App\Http\Controllers\Api\StudyController;
use Illuminate\Support\Facades\Route;

Route::middleware(['auth:sanctum', 'ability:menubar', 'throttle:api'])->group(function () {
    Route::get('study', [StudyController::class, 'show']);
    Route::post('ask', [StudyController::class, 'ask']);
    Route::post('terms/{term}/review', [StudyController::class, 'review']);
    Route::post('terms/{term}/used', [StudyController::class, 'markUsed']);
});
