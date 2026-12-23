<?php

namespace App\Mcp\Tools;

use App\Models\Term;
use App\Models\TermUse;
use App\Services\Study;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Laravel\Mcp\Request;
use Laravel\Mcp\Response;
use Laravel\Mcp\Server\Attributes\Description;
use Laravel\Mcp\Server\Tool;

#[Description('Record that the owner used a term in a real prompt. This counts toward their streak.')]
class LogUse extends Tool
{
    public function handle(Request $request, Study $study): Response
    {
        $data = $request->validate([
            'term' => ['required', 'string', 'max:120'],
            'prompt' => ['nullable', 'string', 'max:5000'],
        ]);
        $term = $request->user()->terms()->active()->where('key', Term::keyFor($data['term']))->first();

        if (! $term) {
            return Response::error("\"{$data['term']}\" is not in the active collection.");
        }

        $study->logUse($term, TermUse::REAL, $data['prompt'] ?? null);

        return Response::json(['logged' => $term->term, 'streak_days' => $study->streak($request->user())]);
    }

    public function schema(JsonSchema $schema): array
    {
        return [
            'term' => $schema->string()->required(),
            'prompt' => $schema->string()->description('The prompt they used it in, if they shared it.'),
        ];
    }
}
