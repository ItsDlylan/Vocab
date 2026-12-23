<?php

namespace App\Mcp\Servers;

use App\Mcp\Tools\AddTerms;
use App\Mcp\Tools\GetProgress;
use App\Mcp\Tools\LogUse;
use Laravel\Mcp\Server;
use Laravel\Mcp\Server\Attributes\Instructions;
use Laravel\Mcp\Server\Attributes\Name;
use Laravel\Mcp\Server\Attributes\Version;

#[Name('Vocab')]
#[Version('1.0.0')]
#[Instructions('Vocab teaches its owner precise words for prompting AI agents. Before writing a new list, call get-progress so you can avoid terms they have and build on ones they miss. Send lists with add-terms; the owner approves each term before studying it. Call log-use only when the owner tells you they used a term in a real prompt.')]
class VocabServer extends Server
{
    protected array $tools = [AddTerms::class, GetProgress::class, LogUse::class];
}
