<?php

namespace App\Services;

/**
 * Reads the Markdown vocabulary lists that the Grok bot writes:
 *
 *   **Topic: 10 terms for something**
 *   **Category**
 *   - **Term**: Definition.
 *     `Prompt:` "Example prompt."
 *     `Source:` [Title](https://example.com)
 */
class ListParser
{
    /** @return array{topic: ?string, terms: list<array<string, ?string>>} */
    public function parse(string $markdown): array
    {
        $topic = $category = null;
        $terms = [];

        foreach (preg_split('/\R/u', $markdown) as $line) {
            $line = trim($line);
            $last = array_key_last($terms);

            if (preg_match('/^[-*•]\s+\*\*(.+?)\*\*\s*:?\s*(.*)$/u', $line, $m)) {
                $terms[] = [
                    'term' => rtrim(trim($m[1]), ':'),
                    'category' => $category,
                    'definition' => trim($m[2]),
                    'prompt' => null,
                    'weak_prompt' => null,
                    'source_title' => null,
                    'source_url' => null,
                ];
            } elseif (preg_match('/^(?:#+\s*)?\*\*(.+?)\*\*:?$/u', $line, $m) || preg_match('/^#+\s*(.+)$/u', $line, $m)) {
                // The first heading names the list; later ones name categories.
                if ($topic === null && $terms === []) {
                    $topic = trim(preg_replace('/:\s*\d+\s+(terms|words|phrases)\b.*$/iu', '', $m[1]));
                } else {
                    $category = trim($m[1]);
                }
            } elseif ($last !== null && preg_match('/^`?(Instead of|Prompt|Source):?`?:?\s*(.+)$/iu', $line, $m)) {
                $value = trim($m[2]);
                match (strtolower($m[1])) {
                    'prompt' => $terms[$last]['prompt'] = $this->unquote($value),
                    'instead of' => $terms[$last]['weak_prompt'] = $this->unquote($value),
                    'source' => $terms[$last] = [...$terms[$last], ...$this->source($value)],
                };
            }
        }

        return compact('topic', 'terms');
    }

    private function unquote(string $text): string
    {
        return preg_replace('/^["“](.*)["”]$/us', '$1', $text);
    }

    /** @return array{source_title: ?string, source_url: ?string} */
    private function source(string $text): array
    {
        if (preg_match('/^\[(.+)\]\((https?:\/\/\S+)\)$/u', $text, $m)) {
            return ['source_title' => $m[1], 'source_url' => $m[2]];
        }

        return ['source_title' => $text, 'source_url' => null];
    }
}
