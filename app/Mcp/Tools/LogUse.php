<?php

namespace App\Mcp\Tools;

use App\Models\Term;
use App\Services\Study;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Laravel\Mcp\Request;
use Laravel\Mcp\Response;
use Laravel\Mcp\Server\Attributes\Description;
use Laravel\Mcp\Server\Tool;

#[Description('Record that the owner used a term in a real prompt. Only call this when they tell you so.')]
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

        $study->reportUse($term, $data['prompt'] ?? null);

        return Response::json(['logged' => $term->term, 'days_used_in_last_30' => $study->usedDays($request->user())]);
    }

    public function schema(JsonSchema $schema): array
    {
        return [
            'term' => $schema->string()->required(),
            'prompt' => $schema->string()->description('The prompt they used it in, if they shared it.'),
        ];
    }
}
