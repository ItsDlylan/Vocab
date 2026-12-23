<?php

use App\Mcp\Servers\VocabServer;
use Laravel\Mcp\Facades\Mcp;

Mcp::web('/mcp', VocabServer::class)->middleware(['auth:sanctum', 'ability:grok', 'throttle:api']);
