<?php

namespace App\Mcp\Tools;

use App\Services\GrokBot;
use App\Services\TermInbox;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Laravel\Mcp\Request;
use Laravel\Mcp\Response;
use Laravel\Mcp\Server\Attributes\Description;
use Laravel\Mcp\Server\Tool;

#[Description('Send a vocabulary list to the inbox. Terms already in the collection are left as they are and reported as duplicates.')]
class AddTerms extends Tool
{
    public function handle(Request $request, TermInbox $inbox, GrokBot $grok): Response
    {
        $data = $request->validate([
            'topic' => ['required', 'string', 'max:120'],
            'terms' => ['required', 'array', 'min:1', 'max:50'],
            'request_id' => ['nullable', 'integer'],
            ...TermInbox::rules(),
            'terms.*.situations' => ['required', 'array', 'size:2'],
        ]);

        $result = $inbox->add($request->user(), $data['terms'], $data['topic'], 'grok');
        $grok->answered($request->user(), $data['request_id'] ?? null, count($result['added']));

        return Response::json($result);
    }

    public function schema(JsonSchema $schema): array
    {
        return [
            'topic' => $schema->string()->description('The kind of work the words are for, such as "3D texturing", "Website UI" or "Game UI". The owner browses by topic, so reuse a name from get-progress when one fits, and keep different kinds of work apart.')->required(),
            'request_id' => $schema->integer()->description('Required when this list answers a webhook request: the request_id it came with. Leave it out for your own daily lists.'),
            'terms' => $schema->array()->min(1)->max(50)->required()->items($schema->object([
                'term' => $schema->string()->description('The word or phrase, without formatting.')->required(),
                'definition' => $schema->string()->description('One or two plain sentences.')->required(),
                'effect' => $schema->string()->description('One sentence on what the term gets a model to do that the weak prompt does not. Name concrete behavior, such as "Existence checks and a second-run test, instead of a warning not to run it twice."'),
                'situations' => $schema->array()->min(2)->max(2)->items($schema->string())->description('Two different real problems that the term solves, one or two sentences each, for the owner to name the term from. Never use the term, or a form of it, in them.')->required(),
                'accept' => $schema->array()->max(10)->items($schema->string())->description('Other forms and true synonyms that should count as naming the term.'),
                'also' => $schema->array()->max(10)->items($schema->string())->description('Different terms that could also fit those problems, so naming one gets a second try.'),
                'picture' => $schema->string()->description('For a term you can see, such as one about UI, shaders, 3D, layout, motion or light: an SVG drawing of what it means, under 6,000 characters. Leave it out for abstract terms. Use <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 180">, a #22262a background, #eceeec and #8f989f for shapes, #ffe169 for the part that matters and #ff8a7a for what goes wrong. Two halves often work best: without the idea on the left, with it on the right, and a short label under each at font-size 10. No scripts, links or outside images. It is shown after the owner answers. Sending a term they already have adds the picture if it has none.'),
                'picture_note' => $schema->string()->description('One or two plain sentences to remember the picture by.'),
                'prompt' => $schema->string()->description('An example prompt that uses the term.')->required(),
                'weak_prompt' => $schema->string()->description('The vague way to ask for the same thing without knowing the term.'),
                'category' => $schema->string()->description('A group within the topic, such as "Color".'),
                'source_title' => $schema->string(),
                'source_url' => $schema->string()->description('An http or https link.'),
            ])),
        ];
    }
}
